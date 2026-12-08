use super::{ActividadCorrida, AlcanceActividad, PasoActividad, ResumenHuella};
use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fs::{self, File, Metadata},
    io::{self, BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::{LazyLock, Mutex},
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
        })
    }
}

pub(super) fn leer(ruta: &Path, desde: usize, patrones: &[String]) -> io::Result<ActividadCorrida> {
    static CACHE: LazyLock<Mutex<HashMap<PathBuf, Lectura>>> = LazyLock::new(Mutex::default);
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let meta = match fs::metadata(ruta) {
        Ok(meta) => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            cache.remove(ruta);
            return Lectura::default().desde(ruta, desde, &[]);
        }
        Err(e) => return Err(e),
    };
    if !cache.contains_key(ruta) && cache.len() >= 16 { cache.clear(); }
    let lectura = cache.entry(ruta.to_path_buf()).or_default();
    if let Err(e) = lectura.actualizar(ruta, Firma::nueva(&meta)) {
        cache.remove(ruta);
        return Err(e);
    }
    lectura.desde(ruta, desde, patrones)
}
