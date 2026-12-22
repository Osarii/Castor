//! Almacén persistente de objetivos (ObjetivosStore).
//!
//! Implementación atómica basada en JSON con versión de esquema, protección
//! estricta contra sobreescritura de archivos corruptos y bloqueo de archivo exclusivo.

use std::fs::{self, File};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::objetivos::{tiempo_actual_rfc3339, NuevoObjetivo, Objetivo};

mod transaccional;
mod eventos;
mod historial;
mod lectura;
pub use lectura::{esperar_cambio, notificar_cambio, version_cambios};
pub use transaccional::StorePorOperacion;

pub const ESQUEMA_OBJETIVOS_JSON: &str = "castor.objetivos/v1";

/// Trait principal del almacén de objetivos persistentes.
pub trait ObjetivosStore: Send + Sync {
    fn listar(&self) -> Result<Vec<Objetivo>, String>;
    fn obtener(&self, id: &str) -> Result<Objetivo, String>;
    fn crear(&mut self, objetivo: &Objetivo) -> Result<(), String>;
    fn cambiar(
        &mut self,
        id: &str,
        evento_tipo: &str,
        f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>,
    ) -> Result<Objetivo, String>;
    fn cambiar_con_detalle(&mut self, id: &str, evento_tipo: &str, detalle: Value, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String>;
    fn eventos(&self, id: &str) -> Result<Value, String>;
    /// Quita el objetivo de la lista; su historial de eventos se conserva.
    fn eliminar(&mut self, id: &str) -> Result<(), String>;
    fn reporte(&self, id: &str) -> Result<Value, String>;
    fn guardar_plantilla(&mut self, nombre: &str, objetivo: &Objetivo) -> Result<Value, String>;
    fn listar_plantillas(&self) -> Result<Value, String>;
    fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String>;
}

/// Manejador de bloqueo exclusivo sobre un archivo de bloqueo mediante `create_new` y PID.
pub struct BloqueoArchivo {
    ruta: PathBuf,
    pid: u32,
    adquirido: bool,
}

struct GuardiaAdquisicion(File);

impl Drop for GuardiaAdquisicion {
    fn drop(&mut self) {
        // Cerrar no basta si un hijo heredó el descriptor entre fork y exec.
        let _ = self.0.unlock();
    }
}

impl BloqueoArchivo {
    pub fn adquirir(ruta: &Path) -> Result<Self, String> {
        let pid = std::process::id();
        if let Some(padre) = ruta.parent() {
            crate::datos_locales::crear_directorio(padre).map_err(|e| format!("LOCK_MKDIR: {e}"))?;
        }

        // Un archivo estable serializa la recuperación; nunca se borra mientras otro proceso lo abre.
        let mut ruta_guardia = ruta.as_os_str().to_os_string();
        ruta_guardia.push(".guard");
        let guardia = crate::datos_locales::opciones_archivo().read(true).write(true).create(true).truncate(false)
            .open(Path::new(&ruta_guardia)).map_err(|e| format!("LOCK_ERROR: {e}"))?;
        guardia.try_lock().map_err(|e| format!("STORE_LOCKED: otra instancia está adquiriendo el candado: {e}"))?;
        let _guardia = GuardiaAdquisicion(guardia);

        // Intento atómico con create_new(true)
        match crate::datos_locales::opciones_archivo()
            .write(true)
            .create_new(true)
            .open(ruta)
        {
            Ok(mut file) => {
                let _ = writeln!(file, "{pid}");
                Ok(Self {
                    ruta: ruta.to_path_buf(),
                    pid,
                    adquirido: true,
                })
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Comprobar si el archivo de bloqueo pertenece a un proceso muerto
                if let Ok(contenido) = fs::read_to_string(ruta) {
                    if let Ok(bloqueo_pid) = contenido.trim().parse::<u32>() {
                        if !crate::proceso::vivo(bloqueo_pid) {
                            // Proceso muerto anterior, podemos removerlo y reintentar una vez
                            let _ = fs::remove_file(ruta);
                            if let Ok(mut file) = crate::datos_locales::opciones_archivo()
                                .write(true)
                                .create_new(true)
                                .open(ruta)
                            {
                                let _ = writeln!(file, "{pid}");
                                return Ok(Self {
                                    ruta: ruta.to_path_buf(),
                                    pid,
                                    adquirido: true,
                                });
                            }
                        }
                    }
                }
                Err(format!(
                    "STORE_LOCKED: Ya hay un trabajador o proceso activo usando el almacén de objetivos ('{}')",
                    ruta.display()
                ))
            }
            Err(e) if candado_en_transito(&e) => Err(format!(
                "STORE_LOCKED: El candado del almacén de objetivos se está liberando ('{}'): {e}",
                ruta.display()
            )),
            Err(e) => Err(format!("LOCK_ERROR: No se pudo crear archivo de bloqueo: {e}")),
        }
    }
}

/// En Windows, un candado recién borrado que otro hilo aún tiene abierto queda «pendiente de
/// borrado» y crearlo da «Acceso denegado» en vez de «ya existe»: es transitorio y se reintenta.
fn candado_en_transito(e: &std::io::Error) -> bool {
    cfg!(windows) && e.kind() == std::io::ErrorKind::PermissionDenied
}

impl Drop for BloqueoArchivo {
    fn drop(&mut self) {
        if self.adquirido && self.ruta.exists() {
            if let Ok(contenido) = fs::read_to_string(&self.ruta) {
                if contenido.trim() == self.pid.to_string() {
                    let _ = fs::remove_file(&self.ruta);
                }
            }
        }
    }
}

#[derive(Serialize, Deserialize)]
struct DocumentoObjetivos {
    esquema: String,
    version: u32,
    objetivos: Vec<Objetivo>,
}

#[derive(Serialize, Deserialize, Clone)]
struct RegistroEvento {
    secuencia: u64,
    objetivo_id: String,
    fecha: String,
    tipo: String,
    documento: Value,
}

#[derive(Serialize, Deserialize, Clone)]
struct PlantillaGuardada {
    id: String,
    nombre: String,
    documento: NuevoObjetivo,
}

/// Implementación atómica de `ObjetivosStore` sobre archivos JSON locales.
pub struct JsonObjetivosStore {
    data_dir: PathBuf,
    ruta_objetivos: PathBuf,
    ruta_eventos: PathBuf,
    ruta_plantillas: PathBuf,
    _lock: BloqueoArchivo,
}

impl JsonObjetivosStore {
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }
    /// Abre o inicializa el almacén en `data_dir` con bloqueo exclusivo y validación inicial.
    pub fn abrir(data_dir: &Path) -> Result<Self, String> {
        let store = Self::abrir_escritura(data_dir)?;

        // Comprobar integridad previa sin sobreescribir si está corrupto
        if store.ruta_objetivos.exists() {
            let doc = store.leer_documento()?;
            lectura::actualizar_cache(&store.ruta_objetivos, &doc.objetivos);
        }
        if store.ruta_eventos.exists() {
            eventos::recorrer(&store.ruta_eventos, |_| {})?;
        }
        if store.ruta_plantillas.exists() {
            store.leer_plantillas()?;
        }

        Ok(store)
    }

    /// Abre el almacén con bloqueo exclusivo sin releer ni descartar los archivos de antemano.
    pub(crate) fn abrir_escritura(data_dir: &Path) -> Result<Self, String> {
        crate::datos_locales::crear_directorio(data_dir).map_err(|e| format!("STORE_MKDIR: {e}"))?;
        let lock_path = data_dir.join("objetivos.worker.lock");
        let lock = BloqueoArchivo::adquirir(&lock_path)?;

        Ok(Self {
            data_dir: data_dir.to_path_buf(),
            ruta_objetivos: data_dir.join("objetivos.json"),
            ruta_eventos: data_dir.join("objetivos_eventos.json"),
            ruta_plantillas: data_dir.join("plantillas_objetivos.json"),
            _lock: lock,
        })
    }

    /// Lectura de objetivos sin candado ni `fsync` (las escrituras son atómicas por `rename`),
    /// reutilizando una caché en memoria validada por metadatos del archivo.
    pub fn listar_solo_lectura(data_dir: &Path) -> Result<Vec<Objetivo>, String> {
        lectura::leer_objetivos_cacheados(&data_dir.join("objetivos.json"))
    }

    pub fn obtener_solo_lectura(data_dir: &Path, id: &str) -> Result<Objetivo, String> {
        lectura::obtener_objetivo(&data_dir.join("objetivos.json"), id)
    }

    pub fn version_solo_lectura(data_dir: &Path) -> Result<String, String> {
        lectura::version_archivo(&data_dir.join("objetivos.json"))
    }

    pub fn eventos_solo_lectura(data_dir: &Path, id: &str) -> Result<Value, String> {
        Self::leer_eventos_de(&data_dir.join("objetivos_eventos.json"), id)
    }

    /// Historial de cada fase sin planes ni instrucciones. Lee el archivo una vez y después solo lo agregado.
    pub fn historial_solo_lectura(data_dir: &Path, id: &str) -> Result<Value, String> {
        historial::leer(&data_dir.join("objetivos_eventos.json"), id)
    }

    pub fn reporte_solo_lectura(data_dir: &Path, id: &str) -> Result<Value, String> {
        let o = Self::obtener_solo_lectura(data_dir, id)?;
        Ok(Self::construir_reporte(&o))
    }

    pub fn listar_plantillas_solo_lectura(data_dir: &Path) -> Result<Value, String> {
        let plantillas = Self::leer_plantillas_desde(&data_dir.join("plantillas_objetivos.json"))?;
        let lista: Vec<Value> = plantillas
            .into_iter()
            .map(|p| json!({ "id": p.id, "nombre": p.nombre }))
            .collect();
        Ok(Value::Array(lista))
    }

    pub fn obtener_plantilla_solo_lectura(data_dir: &Path, id: &str) -> Result<NuevoObjetivo, String> {
        let plantillas = Self::leer_plantillas_desde(&data_dir.join("plantillas_objetivos.json"))?;
        plantillas
            .into_iter()
            .find(|p| p.id == id)
            .map(|p| p.documento)
            .ok_or_else(|| format!("Plantilla '{id}' no encontrada"))
    }

    fn leer_documento(&self) -> Result<DocumentoObjetivos, String> {
        lectura::leer_documento_desde(&self.ruta_objetivos)
    }

    pub(crate) fn escribir_atomico(destino: &Path, contenido_json: &[u8]) -> Result<(), String> {
        Self::escribir_atomico_con(destino, |writer| {
            writer.write_all(contenido_json).map_err(|e| format!("STORE_WRITE: {e}"))
        })
    }

    fn guardar_json(destino: &Path, documento: &(impl Serialize + ?Sized)) -> Result<(), String> {
        Self::escribir_atomico_con(destino, |writer| {
            serde_json::to_writer_pretty(writer, documento).map_err(|e| format!("STORE_SERIALIZE: {e}"))
        })
    }

    fn escribir_atomico_con(destino: &Path, escribir: impl FnOnce(&mut dyn Write) -> Result<(), String>) -> Result<(), String> {
        let tmp_ruta = Self::preparar_atomico_con(destino, escribir)?;
        Self::finalizar_atomico(&tmp_ruta, destino)
    }

    fn preparar_atomico_con(destino: &Path, escribir: impl FnOnce(&mut dyn Write) -> Result<(), String>) -> Result<PathBuf, String> {
        let padre = destino
            .parent()
            .ok_or_else(|| "Ruta sin directorio padre".to_string())?;
        crate::datos_locales::crear_directorio(padre).map_err(|e| format!("STORE_MKDIR: {e}"))?;

        let tmp_ruta = padre.join(format!(".tmp.{}.{}", destino.file_name().unwrap().to_string_lossy(), Uuid::new_v4()));

        let mut tmp_file = crate::datos_locales::opciones_archivo()
            .write(true)
            .create_new(true)
            .open(&tmp_ruta)
            .map_err(|e| format!("STORE_TMP_CREATE: no se pudo crear archivo temporal: {e}"))?;

        let resultado = (|| {
            let mut writer = BufWriter::new(&mut tmp_file);
            escribir(&mut writer)?;
            writer.flush().map_err(|e| format!("STORE_WRITE: {e}"))?;
            drop(writer);
            tmp_file.sync_all().map_err(|e| format!("STORE_FSYNC: no se pudo sincronizar a disco: {e}"))
        })();
        if let Err(error) = resultado {
            drop(tmp_file);
            let _ = fs::remove_file(&tmp_ruta);
            return Err(error);
        }
        drop(tmp_file);
        Ok(tmp_ruta)
    }

    fn finalizar_atomico(tmp_ruta: &Path, destino: &Path) -> Result<(), String> {
        fs::rename(tmp_ruta, destino).map_err(|e| {
            let _ = fs::remove_file(tmp_ruta);
            format!("STORE_RENAME: no se pudo renombrar atómicamente a destino: {e}")
        })?;

        #[cfg(unix)]
        if let Some(padre) = destino.parent() {
            if let Ok(dir) = File::open(padre) {
                let _ = dir.sync_all();
            }
        }

        Ok(())
    }

    // shortcut: compensa errores de escritura; un corte entre ambos rename requiere un journal transaccional.
    fn guardar_cambio(&self, doc: &DocumentoObjetivos, tmp_eventos: &Path) -> Result<(), String> {
        let respaldo = self.data_dir.join(format!(".respaldo.{}", Uuid::new_v4()));
        let existia = self.ruta_objetivos.exists();
        let resultado = (|| {
            if existia {
                fs::hard_link(&self.ruta_objetivos, &respaldo).map_err(|e| format!("STORE_BACKUP: {e}"))?;
            }
            Self::guardar_json(&self.ruta_objetivos, doc)?;
            if let Err(error) = Self::finalizar_atomico(tmp_eventos, &self.ruta_eventos) {
                let restaurar = if existia { fs::rename(&respaldo, &self.ruta_objetivos) }
                    else { fs::remove_file(&self.ruta_objetivos) };
                if let Err(e) = restaurar {
                    return Err(format!("{error}; STORE_ROLLBACK: {e}; respaldo: {}", respaldo.display()));
                }
                return Err(error);
            }
            lectura::actualizar_cache(&self.ruta_objetivos, &doc.objetivos);
            Ok(())
        })();
        let _ = fs::remove_file(tmp_eventos);
        // Conservar el respaldo si una compensación falló.
        if !resultado.as_ref().is_err_and(|e| e.contains("STORE_ROLLBACK:")) {
            let _ = fs::remove_file(&respaldo);
        }
        resultado
    }

    fn preparar_evento(&self, objetivo_id: &str, tipo: &str, documento: Value) -> Result<PathBuf, String> {
        use serde::ser::{SerializeSeq, Serializer};
        Self::preparar_atomico_con(&self.ruta_eventos, |writer| {
            let error_json = |e| format!("STORE_SERIALIZE_EVENTS: {e}");
            let mut serializer = serde_json::Serializer::pretty(writer);
            let mut arreglo = serializer.serialize_seq(None).map_err(error_json)?;
            let mut ultima = None;
            let mut error = None;
            eventos::recorrer(&self.ruta_eventos, |evento| {
                ultima = Some(evento.secuencia);
                if error.is_none() { error = arreglo.serialize_element(&evento).err(); }
            })?;
            if let Some(error) = error { return Err(error_json(error)); }
            arreglo.serialize_element(&RegistroEvento {
                secuencia: ultima.map(|n| n + 1).unwrap_or(1),
                objetivo_id: objetivo_id.to_string(),
                fecha: tiempo_actual_rfc3339(),
                tipo: tipo.to_string(),
                documento,
            }).map_err(error_json)?;
            arreglo.end().map_err(error_json)
        })
    }

    #[cfg(test)]
    fn registrar_evento(&self, objetivo_id: &str, tipo: &str, documento: Value) -> Result<(), String> {
        let tmp = self.preparar_evento(objetivo_id, tipo, documento)?;
        Self::finalizar_atomico(&tmp, &self.ruta_eventos)
    }

    fn leer_eventos_de(ruta: &Path, id: &str) -> Result<Value, String> {
        let mut filtrados = Vec::new();
        eventos::recorrer(ruta, |e| {
            if e.objetivo_id == id {
                let mut evento = json!({
                    "secuencia": e.secuencia,
                    "objetivo": e.objetivo_id,
                    "fecha": e.fecha,
                    "tipo": e.tipo,
                    "documento": e.documento,
                });
                if let Some(ajuste) = e.documento.pointer("/detalle/ajuste_proximo_intento") {
                    if let (Some(fase), Some(texto)) = (ajuste["fase"].as_str(), ajuste["texto"].as_str()) {
                        let mut resumen = format!("El operador ajustó la fase {fase}: {texto}");
                        if let Some(rutas) = ajuste["alcance"].as_array() {
                            let rutas: Vec<_> = rutas.iter().filter_map(Value::as_str).collect();
                            resumen.push_str(&format!(" · Nuevo alcance: {}", rutas.join(", ")));
                        }
                        evento["detalle"] = Value::String(resumen);
                    }
                }
                filtrados.push(evento);
            }
        })?;
        Ok(Value::Array(filtrados))
    }

    fn leer_plantillas_desde(ruta: &Path) -> Result<Vec<PlantillaGuardada>, String> {
        if !ruta.exists() {
            return Ok(Vec::new());
        }
        let archivo = File::open(ruta)
            .map_err(|e| format!("STORE_READ_TEMPLATES: {e}"))?;
        serde_json::from_reader(BufReader::new(archivo)).map_err(|e| {
            format!("STORE_TEMPLATES_CORRUPTED: archivo de plantillas corrupto: {e}")
        })
    }

    fn leer_plantillas(&self) -> Result<Vec<PlantillaGuardada>, String> {
        Self::leer_plantillas_desde(&self.ruta_plantillas)
    }

    fn guardar_plantillas(&self, plantillas: &[PlantillaGuardada]) -> Result<(), String> {
        Self::guardar_json(&self.ruta_plantillas, plantillas)
    }

    fn construir_reporte(o: &Objetivo) -> Value {
        let total_tareas = o.tareas.len();
        let verificadas = o
            .tareas
            .iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::Verificada)
            .count();
        let fallidas = o
            .tareas
            .iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::Fallida)
            .count();
        let fallidas_auditoria = o.tareas.iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::FallidaAuditoria)
            .count();
        let auditorias_incompletas = o.tareas.iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::AuditoriaIncompleta)
            .count();
        let parciales = o
            .tareas
            .iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::Parcial)
            .count();
        let bloqueadas = o
            .tareas
            .iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::Bloqueada)
            .count();
        let en_curso = o
            .tareas
            .iter()
            .filter(|t| t.estado == crate::objetivos::EstadoTarea::EnCurso)
            .count();

        json!({
            "id": o.id,
            "titulo": o.titulo,
            "estado": o.estado(),
            "creado_en": o.creado_en,
            "pausado": o.pausado,
            "cancelado": o.cancelado,
            "vencido": o.vencido,
            "invocaciones_reservadas": o.invocaciones_reservadas,
            "revision_plan": o.revision_plan,
            "metricas": {
                "total_tareas": total_tareas,
                "verificadas": verificadas,
                "fallidas": fallidas,
                "fallidas_auditoria": fallidas_auditoria,
                "auditorias_incompletas": auditorias_incompletas,
                "parciales": parciales,
                "bloqueadas": bloqueadas,
                "en_curso": en_curso,
            },
            "tareas": o.tareas.iter().map(|t| json!({
                "id": t.entrada.id,
                "criterio": t.entrada.criterio,
                "estado": t.estado,
                "intentos": t.intentos,
                "intentos_agente": t.intentos_agente,
                "repetidos": t.repetidos,
                "firma_error": t.firma_error,
                "mision": t.mision,
                "motivo": t.motivo,
                "checkpoint": t.checkpoint,
                "historial_misiones": t.historial_misiones,
            })).collect::<Vec<_>>(),
            "avisos": o.avisos,
        })
    }
}

impl ObjetivosStore for JsonObjetivosStore {
    fn eliminar(&mut self, id: &str) -> Result<(), String> {
        let mut doc = self.leer_documento()?;
        let pos = doc.objetivos.iter().position(|o| o.id == id)
            .ok_or_else(|| format!("Objetivo con id '{id}' no encontrado"))?;
        if doc.objetivos[pos].tareas.iter().any(|t| t.estado == crate::objetivos::EstadoTarea::EnCurso) {
            return Err("No se puede eliminar una tarea con un agente trabajando: cancélala primero.".into());
        }
        doc.objetivos.remove(pos);
        let tmp_eventos = self.preparar_evento(id, "eliminado", Value::Null)?;
        self.guardar_cambio(&doc, &tmp_eventos)?;
        lectura::notificar_cambio();
        Ok(())
    }

    fn listar(&self) -> Result<Vec<Objetivo>, String> {
        lectura::leer_objetivos_cacheados(&self.ruta_objetivos)
    }

    fn obtener(&self, id: &str) -> Result<Objetivo, String> {
        lectura::obtener_objetivo(&self.ruta_objetivos, id)
    }

    fn crear(&mut self, objetivo: &Objetivo) -> Result<(), String> {
        let mut doc = self.leer_documento()?;
        if let Some(existente) = doc.objetivos.iter().find(|o| o.id == objetivo.id) {
            if existente.firma_solicitud != objetivo.firma_solicitud {
                return Err("solicitud_id ya utilizado con otros parámetros".into());
            }
            return Ok(());
        }
        doc.objetivos.push(objetivo.clone());
        let doc_json = serde_json::to_value(objetivo).unwrap_or(Value::Null);
        let tmp_eventos = self.preparar_evento(&objetivo.id, "creado", doc_json)?;
        self.guardar_cambio(&doc, &tmp_eventos)?;
        lectura::notificar_cambio();
        Ok(())
    }

    fn cambiar(
        &mut self,
        id: &str,
        evento_tipo: &str,
        f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>,
    ) -> Result<Objetivo, String> {
        self.cambiar_con_detalle(id, evento_tipo, Value::Null, f)
    }

    fn cambiar_con_detalle(&mut self, id: &str, evento_tipo: &str, detalle: Value, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> {
        let mut doc = self.leer_documento()?;
        let pos = doc
            .objetivos
            .iter()
            .position(|o| o.id == id)
            .ok_or_else(|| format!("Objetivo desconocido: '{id}'"))?;

        let anterior = doc.objetivos[pos].clone();
        f(&mut doc.objetivos[pos])?;
        let modificado = doc.objetivos[pos].clone();

        let mut doc_json = serde_json::to_value(&modificado).unwrap_or(Value::Null);
        if !detalle.is_null() {
            if let Some(obj) = doc_json.as_object_mut() {
                obj.insert("detalle".into(), detalle);
            }
        }
        // Prepara el temporal de eventos antes de guardar objetivos.json para detectar corrupción sin tocar objetivos.json
        // y evitar recorrer objetivos_eventos.json dos veces.
        let tmp_eventos = self.preparar_evento(id, evento_tipo, doc_json)?;
        self.guardar_cambio(&doc, &tmp_eventos)?;
        crate::registro_fallos::registrar_cambios(&self.data_dir, &anterior, &modificado);
        lectura::notificar_cambio();
        Ok(modificado)
    }

    fn eventos(&self, id: &str) -> Result<Value, String> {
        Self::leer_eventos_de(&self.ruta_eventos, id)
    }

    fn reporte(&self, id: &str) -> Result<Value, String> {
        let o = self.obtener(id)?;
        Ok(Self::construir_reporte(&o))
    }

    fn guardar_plantilla(&mut self, nombre: &str, objetivo: &Objetivo) -> Result<Value, String> {
        let nombre = nombre.trim();
        if nombre.is_empty() || nombre.chars().count() > 100 {
            return Err("Indique un nombre de plantilla de 1 a 100 caracteres".into());
        }
        let mut plantillas = self.leer_plantillas()?;
        let id = Uuid::new_v4().to_string();
        let mut politica = objetivo.politica.clone();
        politica.vence_en = None;

        let entrada = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: id.clone(),
            titulo: objetivo.titulo.clone(),
            politica,
            tareas: objetivo.tareas.iter().map(|t| t.entrada.clone()).collect(),
        };

        plantillas.push(PlantillaGuardada {
            id: id.clone(),
            nombre: nombre.to_string(),
            documento: entrada,
        });
        self.guardar_plantillas(&plantillas)?;
        Ok(json!({ "id": id, "nombre": nombre }))
    }

    fn listar_plantillas(&self) -> Result<Value, String> {
        let plantillas = self.leer_plantillas()?;
        let lista: Vec<Value> = plantillas
            .into_iter()
            .map(|p| json!({ "id": p.id, "nombre": p.nombre }))
            .collect();
        Ok(Value::Array(lista))
    }

    fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String> {
        let plantillas = self.leer_plantillas()?;
        plantillas
            .into_iter()
            .find(|p| p.id == id)
            .map(|p| p.documento)
            .ok_or_else(|| format!("Plantilla '{id}' no encontrada"))
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod bloqueo_tests;
