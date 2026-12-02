//! Almacén persistente de objetivos (ObjetivosStore).
//!
//! Implementación atómica basada en JSON con versión de esquema, protección
//! estricta contra sobreescritura de archivos corruptos y bloqueo de archivo exclusivo.

use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::objetivos::{tiempo_actual_rfc3339, NuevoObjetivo, Objetivo};

mod transaccional;
mod eventos;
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
            fs::create_dir_all(padre).map_err(|e| format!("LOCK_MKDIR: {e}"))?;
        }

        // Un archivo estable serializa la recuperación; nunca se borra mientras otro proceso lo abre.
        let mut ruta_guardia = ruta.as_os_str().to_os_string();
        ruta_guardia.push(".guard");
        let guardia = OpenOptions::new().read(true).write(true).create(true).truncate(false)
            .open(Path::new(&ruta_guardia)).map_err(|e| format!("LOCK_ERROR: {e}"))?;
        guardia.try_lock().map_err(|e| format!("STORE_LOCKED: otra instancia está adquiriendo el candado: {e}"))?;
        let _guardia = GuardiaAdquisicion(guardia);

        // Intento atómico con create_new(true)
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(ruta)
        {
            Ok(mut file) => {
                let _ = writeln!(file, "{pid}");
                let _ = file.sync_all();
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
                            if let Ok(mut file) = OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(ruta)
                            {
                                let _ = writeln!(file, "{pid}");
                                let _ = file.sync_all();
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
    /// Abre o inicializa el almacén en `data_dir` con bloqueo exclusivo.
    pub fn abrir(data_dir: &Path) -> Result<Self, String> {
        fs::create_dir_all(data_dir).map_err(|e| format!("STORE_MKDIR: {e}"))?;
        let lock_path = data_dir.join("objetivos.worker.lock");
        let lock = BloqueoArchivo::adquirir(&lock_path)?;

        let store = Self {
            data_dir: data_dir.to_path_buf(),
            ruta_objetivos: data_dir.join("objetivos.json"),
            ruta_eventos: data_dir.join("objetivos_eventos.json"),
            ruta_plantillas: data_dir.join("plantillas_objetivos.json"),
            _lock: lock,
        };

        // Comprobar integridad previa sin sobreescribir si está corrupto
        if store.ruta_objetivos.exists() {
            store.leer_documento()?;
        }
        if store.ruta_eventos.exists() {
            eventos::recorrer(&store.ruta_eventos, |_| {})?;
        }
        if store.ruta_plantillas.exists() {
            store.leer_plantillas()?;
        }

        Ok(store)
    }

    fn leer_documento(&self) -> Result<DocumentoObjetivos, String> {
        if !self.ruta_objetivos.exists() {
            return Ok(DocumentoObjetivos {
                esquema: ESQUEMA_OBJETIVOS_JSON.to_string(),
                version: 1,
                objetivos: Vec::new(),
            });
        }
        let archivo = File::open(&self.ruta_objetivos)
            .map_err(|e| format!("STORE_READ_FAILED: no se pudo leer objetivos.json: {e}"))?;

        let doc: DocumentoObjetivos = serde_json::from_reader(BufReader::new(archivo)).map_err(|e| {
            format!(
                "STORE_CORRUPTED: el archivo '{}' contiene JSON inválido o corrupto ({e}). NO se sobrescribe para proteger datos.",
                self.ruta_objetivos.display()
            )
        })?;

        if doc.esquema != ESQUEMA_OBJETIVOS_JSON {
            return Err(format!(
                "STORE_SCHEMA_MISMATCH: versión de esquema incompatible '{}' (esperada: '{}'). Archivo conservado sin sobreescribir.",
                doc.esquema, ESQUEMA_OBJETIVOS_JSON
            ));
        }

        Ok(doc)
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
        let padre = destino
            .parent()
            .ok_or_else(|| "Ruta sin directorio padre".to_string())?;
        fs::create_dir_all(padre).map_err(|e| format!("STORE_MKDIR: {e}"))?;

        let tmp_ruta = padre.join(format!(".tmp.{}.{}", destino.file_name().unwrap().to_string_lossy(), Uuid::new_v4()));

        let mut tmp_file = OpenOptions::new()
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

        fs::rename(&tmp_ruta, destino).map_err(|e| {
            let _ = fs::remove_file(&tmp_ruta);
            format!("STORE_RENAME: no se pudo renombrar atómicamente a destino: {e}")
        })?;

        #[cfg(unix)]
        if let Ok(dir) = File::open(padre) {
            let _ = dir.sync_all();
        }

        Ok(())
    }

    fn guardar_documento(&self, doc: &DocumentoObjetivos) -> Result<(), String> {
        Self::guardar_json(&self.ruta_objetivos, doc)
    }

    fn registrar_evento(&self, objetivo_id: &str, tipo: &str, documento: Value) -> Result<(), String> {
        use serde::ser::{SerializeSeq, Serializer};
        Self::escribir_atomico_con(&self.ruta_eventos, |writer| {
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

    fn leer_plantillas(&self) -> Result<Vec<PlantillaGuardada>, String> {
        if !self.ruta_plantillas.exists() {
            return Ok(Vec::new());
        }
        let archivo = File::open(&self.ruta_plantillas)
            .map_err(|e| format!("STORE_READ_TEMPLATES: {e}"))?;
        serde_json::from_reader(BufReader::new(archivo)).map_err(|e| {
            format!("STORE_TEMPLATES_CORRUPTED: archivo de plantillas corrupto: {e}")
        })
    }

    fn guardar_plantillas(&self, plantillas: &[PlantillaGuardada]) -> Result<(), String> {
        Self::guardar_json(&self.ruta_plantillas, plantillas)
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
        self.guardar_documento(&doc)?;
        self.registrar_evento(id, "eliminado", Value::Null)
    }

    fn listar(&self) -> Result<Vec<Objetivo>, String> {
        let doc = self.leer_documento()?;
        Ok(doc.objetivos)
    }

    fn obtener(&self, id: &str) -> Result<Objetivo, String> {
        let doc = self.leer_documento()?;
        doc.objetivos
            .into_iter()
            .find(|o| o.id == id)
            .ok_or_else(|| format!("Objetivo con id '{id}' no encontrado"))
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
        self.guardar_documento(&doc)?;
        let doc_json = serde_json::to_value(objetivo).unwrap_or(Value::Null);
        self.registrar_evento(&objetivo.id, "creado", doc_json)?;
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
        eventos::recorrer(&self.ruta_eventos, |_| {})?;
        let mut doc = self.leer_documento()?;
        let pos = doc
            .objetivos
            .iter()
            .position(|o| o.id == id)
            .ok_or_else(|| format!("Objetivo desconocido: '{id}'"))?;

        f(&mut doc.objetivos[pos])?;
        let modificado = doc.objetivos[pos].clone();
        self.guardar_documento(&doc)?;

        let mut doc_json = serde_json::to_value(&modificado).unwrap_or(Value::Null);
        if let (Some(obj), Some(det)) = (doc_json.as_object_mut(), detalle.as_object()) {
            obj.extend(det.clone());
        }
        self.registrar_evento(id, evento_tipo, doc_json)?;
        Ok(modificado)
    }

    fn eventos(&self, id: &str) -> Result<Value, String> {
        let mut filtrados = Vec::new();
        eventos::recorrer(&self.ruta_eventos, |e| {
            if e.objetivo_id == id {
                filtrados.push(json!({
                    "secuencia": e.secuencia,
                    "objetivo": e.objetivo_id,
                    "fecha": e.fecha,
                    "tipo": e.tipo,
                    "documento": e.documento,
                }));
            }
        })?;
        Ok(Value::Array(filtrados))
    }

    fn reporte(&self, id: &str) -> Result<Value, String> {
        let o = self.obtener(id)?;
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

        Ok(json!({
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
        }))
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
