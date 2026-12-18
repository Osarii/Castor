use super::{ActividadCorrida, AlcanceActividad, PasoActividad, ResumenHuella, UsoEnCurso};
use std::{
    collections::{BTreeMap, VecDeque},
    fs::{self, File, Metadata},
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{Arc, LazyLock, Mutex},
    time::SystemTime,
};

const RETENER_BYTES: u64 = 8 * 1024 * 1024;

#[derive(PartialEq, Eq)]
struct Firma {
    longitud: u64,
    modificada: Option<SystemTime>,
    #[cfg(unix)]
    archivo: (u64, u64),
}

impl Firma {
    fn nueva(meta: &Metadata) -> Self {
        #[cfg(unix)]
        use std::os::unix::fs::MetadataExt;
        Self {
            longitud: meta.len(),
            modificada: meta.modified().ok(),
            #[cfg(unix)]
            archivo: (meta.dev(), meta.ino()),
        }
    }

    fn crecio(&self, anterior: &Self) -> bool {
        self.mismo_archivo(anterior) && self.longitud > anterior.longitud
    }

    fn mismo_archivo(&self, _anterior: &Self) -> bool {
        #[cfg(unix)]
        if self.archivo != _anterior.archivo { return false; }
        true
    }
}

#[derive(Default)]
struct Lectura {
    firma: Option<Firma>,
    cursor: u64,
    posiciones: Vec<u64>,
    recientes: VecDeque<PasoActividad>,
    archivos: BTreeMap<String, bool>,
    huella_sistema: ResumenHuella,
    ultimo_evento_ms: Option<u64>,
    resumen: BTreeMap<String, (usize, Arc<PasoActividad>)>,
    uso: BTreeMap<String, UsoEnCurso>,
    fines: BTreeMap<String, u64>,
}

impl Lectura {
    fn actualizar(&mut self, ruta: &Path, firma: Firma) -> io::Result<()> {
        if self.firma.as_ref() == Some(&firma) { return Ok(()); }
        let mut archivo = File::open(ruta)?;
        let firma = Firma::nueva(&archivo.metadata()?);
        // El productor solo agrega líneas. Una sustitución o truncado obliga a reconstruir.
        if !self.firma.as_ref().is_some_and(|anterior| firma.crecio(anterior)) {
            *self = Self::default();
        }
        archivo.seek(SeekFrom::Start(self.cursor))?;
        let mut lector = BufReader::new(archivo.take(firma.longitud - self.cursor));
        let mut linea = String::new();
        loop {
            linea.clear();
            let bytes = lector.read_line(&mut linea)?;
            if bytes == 0 || !linea.ends_with('\n') { break; }
            if let Ok(paso) = serde_json::from_str::<PasoActividad>(&linea) {
                self.resumir_paso(&paso, &linea);
                self.ultimo_evento_ms = self.ultimo_evento_ms.max(paso.ts);
                if paso.tipo == "bloqueo_sistema" && paso.titulo.starts_with("Bloqueo del sistema · file-write") {
                    self.huella_sistema.escrituras_bloqueadas += 1;
                } else if paso.tipo == "huella_sistema_no_disponible" {
                    self.huella_sistema.no_disponible = true;
                }
                if paso.tipo == "archivo" {
                    if let Some(ruta) = &paso.ruta {
                        self.archivos.insert(ruta.clone(), paso.cuerpo.as_ref().is_some_and(|c| !c.is_empty()));
                    }
                }
                self.posiciones.push(self.cursor);
                self.recientes.push_back(paso);
            }
            self.cursor += bytes as u64;
            while !self.recientes.is_empty()
                && firma.longitud - self.posiciones[self.posiciones.len() - self.recientes.len()] > RETENER_BYTES
            {
                self.recientes.pop_front();
            }
        }
        self.firma = Some(firma);
        Ok(())
    }

    fn resumir_paso(&mut self, paso: &PasoActividad, linea: &str) {
        if let Some(agente) = &paso.agente {
            match paso.tipo.as_str() {
                "invocacion_inicio" => self.uso.entry(agente.clone()).or_default().llamadas += 1,
                "fin" => {
                    #[derive(serde::Deserialize)]
                    struct Medicion { uso: Option<crate::provider_usage::UsoProveedor> }
                    *self.fines.entry(agente.clone()).or_default() += 1;
                    if let Ok(Medicion { uso: Some(nuevo) }) = serde_json::from_str(linea) {
                        let total = &mut self.uso.entry(agente.clone()).or_default().tokens;
                        for (campo, n) in [(&mut total.entrada, nuevo.entrada), (&mut total.salida, nuevo.salida),
                            (&mut total.cache_lectura, nuevo.cache_lectura), (&mut total.cache_escritura, nuevo.cache_escritura)] {
                            if let Some(n) = n { *campo = Some(campo.unwrap_or(0).saturating_add(n)); }
                        }
                    }
                }
                _ => {}
            }
        }
        let primero = paso.ts.is_some() && !self.resumen.contains_key("primero");
        let fallo = paso.fallo || (paso.tipo == "fin" && (paso.cuerpo.is_some() || paso.codigo_salida.is_some_and(|n| n != 0)));
        let hito = fallo || matches!(paso.tipo.as_str(), "comando" | "edicion" | "lectura" | "archivo" | "texto" | "salida" | "fin");
        let ultimo = !paso.en_curso && paso.tipo != "pensamiento";
        let recorte = paso.tipo == "recorte_salida";
        let transicion = clave_transicion(paso);
        if !(primero || hito || ultimo || recorte || transicion.is_some()) { return; }
        let mut compacto = PasoActividad {
            cuerpo: (fallo && paso.cuerpo_tipo.as_deref() != Some("diff")).then(|| paso.cuerpo.clone()).flatten(),
            fallo, ..paso_sin_cuerpo(paso)
        };
        if !fallo && !recorte { compacto.comando = None; }
        let entrada = (self.posiciones.len(), Arc::new(compacto));
        for (guardar, clave) in [(primero, "primero"), (hito, "hito"), (ultimo, "ultimo"), (recorte, "recorte_salida")] {
            if guardar { self.resumen.insert(clave.into(), entrada.clone()); }
        }
        if let Some(clave) = transicion { self.resumen.insert(clave, entrada); }
    }

    fn resumen(&self) -> ActividadCorrida {
        let pasos = self.resumen.values().map(|(i, paso)| (*i, paso)).collect::<BTreeMap<_, _>>();
        let mut uso = self.uso.clone();
        for (agente, fines) in &self.fines {
            let dato = uso.entry(agente.clone()).or_default();
            dato.llamadas = dato.llamadas.max(*fines);
        }
        ActividadCorrida {
            pasos: pasos.into_values().map(|paso| (**paso).clone()).collect(),
            total: self.posiciones.len(), alcance: AlcanceActividad::default(),
            huella_sistema: self.huella_sistema.clone(), paso_vivo: None,
            ultimo_evento_ms: self.ultimo_evento_ms, uso_en_curso: uso,
        }
    }

    fn desde(&self, ruta: &Path, indice: usize, patrones: &[String]) -> io::Result<ActividadCorrida> {
        let definido = !patrones.is_empty();
        let fuera = if definido {
            self.archivos.iter().filter(|(ruta, con_cuerpo)| **con_cuerpo && !crate::scope_audit::ruta_autorizada(ruta, patrones))
                .map(|(ruta, _)| ruta.clone()).collect()
        } else { Vec::new() };
        let inicio_recientes = self.posiciones.len() - self.recientes.len();
        let mut pasos = Vec::new();
        if indice < inicio_recientes {
            let inicio = self.posiciones[indice];
            let fin = self.posiciones.get(inicio_recientes).copied().unwrap_or(self.cursor);
            let mut archivo = File::open(ruta)?;
            let actual = Firma::nueva(&archivo.metadata()?);
            if !self.firma.as_ref().is_some_and(|f| *f == actual || actual.crecio(f)) {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "El registro cambió durante la lectura"));
            }
            archivo.seek(SeekFrom::Start(inicio))?;
            let mut lector = BufReader::new(archivo.take(fin - inicio));
            let mut linea = String::new();
            while lector.read_line(&mut linea)? != 0 {
                if let Ok(paso) = serde_json::from_str(&linea) { pasos.push(paso); }
                linea.clear();
            }
        }
        pasos.extend(self.recientes.iter().skip(indice.saturating_sub(inicio_recientes)).cloned());
        Ok(ActividadCorrida {
            pasos,
            total: self.posiciones.len(),
            alcance: AlcanceActividad { definido, fuera },
            huella_sistema: self.huella_sistema.clone(),
            paso_vivo: None,
            ultimo_evento_ms: self.ultimo_evento_ms,
            uso_en_curso: BTreeMap::new(),
        })
    }
}

// Conserva la última transición de cada rol. Las trazas antiguas también
// podían anunciar el comienzo como una salida sin la marca en_curso.
fn clave_transicion(paso: &PasoActividad) -> Option<String> {
    if !(paso.en_curso || matches!(paso.tipo.as_str(), "fin" | "salida")) { return None; }
    let (id, rol) = paso.titulo.split_once(" · ")?;
    let agente = crate::registro_agentes::agente(id)?;
    let rol = match rol {
        "implementer" | "implementador" => "implementador",
        "supervisor" | "planificador" | "auditor" | "redactor" | "ejecutor" | "verificador" => rol,
        _ => return None,
    };
    Some(format!("traza:{}:{rol}", agente.id))
}

fn paso_sin_cuerpo(paso: &PasoActividad) -> PasoActividad {
    let PasoActividad { id, tipo, titulo, subtitulo, ruta, duracion_ms, fallo, en_curso, cuerpo_tipo: _,
        cuerpo: _, comando, codigo_salida, rol, agente, ts, truncado } = paso;
    PasoActividad { id: id.clone(), tipo: tipo.clone(), titulo: titulo.clone(), subtitulo: subtitulo.clone(),
        ruta: ruta.clone(), duracion_ms: *duracion_ms, fallo: *fallo, en_curso: *en_curso, cuerpo_tipo: None,
        cuerpo: None, comando: comando.clone(), codigo_salida: *codigo_salida, rol: rol.clone(), agente: agente.clone(),
        ts: *ts, truncado: *truncado }
}

pub(super) fn leer(ruta: &Path, desde: usize, patrones: &[String], resumen: bool) -> io::Result<ActividadCorrida> {
    type Entrada = Arc<Mutex<Lectura>>;
    static CACHE: LazyLock<Mutex<VecDeque<(PathBuf, Entrada)>>> = LazyLock::new(Mutex::default);
    let entrada = {
        let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        let entrada = cache.iter().position(|(p, _)| p == ruta).and_then(|i| cache.remove(i))
            .unwrap_or_else(|| (ruta.to_path_buf(), Entrada::default()));
        let lectura = Arc::clone(&entrada.1);
        cache.push_back(entrada);
        if cache.len() > 16 {
            if let Some(i) = cache.iter().position(|(_, e)| Arc::strong_count(e) == 1) { cache.remove(i); }
        }
        lectura
    };
    let mut lectura = entrada.lock().unwrap_or_else(|e| e.into_inner());
    let meta = match fs::metadata(ruta) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            *lectura = Lectura::default();
            return lectura.desde(ruta, desde, &[]);
        }
        Err(e) => return Err(e),
    };
    if let Err(e) = lectura.actualizar(ruta, Firma::nueva(&meta)) {
        *lectura = Lectura::default();
        return Err(e);
    }
    if resumen { Ok(lectura.resumen()) } else { lectura.desde(ruta, desde, patrones) }
}
