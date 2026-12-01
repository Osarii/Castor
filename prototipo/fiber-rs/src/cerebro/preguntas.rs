//! Preguntas bajo demanda; la espera y su identidad viajan en la evidencia persistida.
use std::{fs, path::Path};
use serde_json::{json, Value};
use crate::{evidence::EvidenciaCorrida, objetivos::{EstadoTarea, Objetivo, Tarea},
    objetivos_store::{JsonObjetivosStore, ObjetivosStore}};

pub(crate) const MOTIVO: &str = "CEREBRO_PREGUNTA";
const PREFIJO: &str = "CEREBRO_PREGUNTA: ";
const ARCHIVO: &str = ".quimera/pregunta.md";

fn ruta(copia: &Path) -> Result<std::path::PathBuf, String> {
    crate::scope_audit::ruta_segura(copia, ARCHIVO)
}

/// Una entrega anterior nunca se interpreta como una pregunta nueva.
pub(crate) fn preparar(copia: &Path) -> Result<(), String> {
    let p = ruta(copia)?;
    if p.try_exists().map_err(|e| e.to_string())? {
        let m = fs::symlink_metadata(&p).map_err(|e| e.to_string())?;
        if !m.is_file() || m.file_type().is_symlink() { return Err("CEREBRO_PREGUNTA_INVALIDA: se requiere un archivo regular".into()) }
        fs::remove_file(p).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn recoger(copia: &Path) -> Result<Option<String>, String> {
    let p = ruta(copia)?;
    if !p.try_exists().map_err(|e| e.to_string())? { return Ok(None) }
    let bytes = super::almacen::leer_limitado(&p, 2048)?;
    let texto = std::str::from_utf8(&bytes).map_err(|_| "CEREBRO_PREGUNTA_INVALIDA: usa texto UTF-8")?.trim();
    if texto.is_empty() || texto.contains('\0') {
        return Err("CEREBRO_PREGUNTA_INVALIDA: escribe una pregunta de hasta 2 KiB sin NUL".into());
    }
    let texto = crate::secretos::redactar(&crate::proveedor_real::diagnostico_sin_secretos(texto, usize::MAX));
    let texto = crate::runner::diagnostic_text(&texto, 2048);
    Ok(Some(format!("{PREFIJO}{texto}")))
}

pub(crate) fn es_error(e: &str) -> bool { e.starts_with(PREFIJO) }
pub(crate) fn es_pregunta(e: &EvidenciaCorrida) -> bool {
    e.status == "BLOCKED" && e.reason.as_deref() == Some(MOTIVO)
        && e.error.as_deref().is_some_and(es_error)
}
pub(crate) fn esperando(t: &Tarea) -> bool {
    t.estado == EstadoTarea::EsperandoAprobacion && es_error(&t.motivo)
}

/// No se devuelve el coste de invocaciones reales: solo la reserva que no llegó a usarse.
pub(crate) fn conciliar(o: &mut Objetivo, i: usize, e: &EvidenciaCorrida, cancelada: bool) -> bool {
    if !es_pregunta(e) { return false }
    let t = &mut o.tareas[i];
    if t.mision.as_deref() != Some(e.run_id.as_str()) || t.estado != EstadoTarea::EnCurso { return false }
    t.estado = EstadoTarea::EsperandoAprobacion;
    t.motivo = e.error.clone().unwrap_or_default();
    t.intento_aprobado = false;
    t.intentos = t.intentos.saturating_sub(1);
    t.intentos_agente = t.intentos_agente.saturating_sub(1);
    if let Some(uso) = t.uso_intentos.iter_mut().find(|u| u.mision == e.run_id) {
        let real = e.receipts.len() as u64;
        o.invocaciones_reservadas = o.invocaciones_reservadas.saturating_sub(uso.reservadas.saturating_sub(real));
        uso.reservadas = real;
        uso.uso_observado = Some(crate::objetivos::UsoObservado::desde_recibos(&e.receipts));
        uso.reservadas_por_proveedor.clear();
        for r in &e.receipts { *uso.reservadas_por_proveedor.entry(r.agent.clone()).or_insert(0) += 1; }
    }
    if o.cancelado || cancelada {
        t.estado = EstadoTarea::Descartada;
        t.motivo = "Pregunta cancelada por el operador".into();
    }
    true
}

fn del_repo(t: &Tarea, repo: &Path) -> bool {
    t.entrada.variantes.iter().any(|v| v.manifiesto["project"]["repo"].as_str()
        .and_then(|p| fs::canonicalize(p).ok()).is_some_and(|p| p == repo))
}

pub(super) fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let repo = fs::canonicalize(v["repo"].as_str().filter(|p| p.len() <= 4096).ok_or("Falta proyecto")?)
        .map_err(|_| "CEREBRO_PROYECTO: carpeta local no disponible")?;
    let raiz = data.parent().ok_or("CEREBRO_DATOS: falta raíz del motor")?;
    // Consultar un panel sin objetivos nunca crea un almacén.
    if accion == "preguntas" && !raiz.join("objetivos.json").exists() { return Ok(json!([])) }
    let mut store = JsonObjetivosStore::abrir(raiz)?;
    if accion == "preguntas" {
        let mut preguntas = Vec::new();
        for o in store.listar()? {
            if o.cancelado || o.vencido || o.vencio(super::lecciones::ahora()) { continue }
            for t in &o.tareas {
                if esperando(t) && del_repo(t, &repo) {
                    preguntas.push(json!({"objetivo":o.id, "titulo":o.titulo, "tarea":t.entrada.id,
                        "mision":t.mision, "pregunta":t.motivo.trim_start_matches(PREFIJO)}));
                }
            }
        }
        let mut salida = json!(preguntas);
        crate::secretos::redactar_json(&mut salida);
        return Ok(salida);
    }
    let id = v["objetivo"].as_str().ok_or("Falta objetivo")?;
    let tid = v["tarea"].as_str().ok_or("Falta tarea")?;
    let mision = v["mision"].as_str().ok_or("Falta identidad de pregunta")?;
    store.cambiar(id, accion, &mut |o| {
        if o.cancelado || o.vencido || o.vencio(super::lecciones::ahora()) { return Err("Objetivo cancelado o vencido".into()) }
        let i = o.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
        if !esperando(&o.tareas[i]) || o.tareas[i].mision.as_deref() != Some(mision) || !del_repo(&o.tareas[i], &repo) {
            return Err("CEREBRO_PREGUNTA_CAMBIO: actualiza las preguntas antes de responder".into());
        }
        if accion == "responder" {
            let respuesta = v["respuesta"].as_str().ok_or("Falta respuesta")?.trim();
            if respuesta.is_empty() || respuesta.chars().count() > 900 || respuesta.contains('\0') {
                return Err("La respuesta admite de 1 a 900 caracteres sin NUL".into());
            }
            let respuesta = crate::secretos::redactar(&crate::proveedor_real::diagnostico_sin_secretos(respuesta, usize::MAX));
            let pregunta = format!("Pregunta del agente (datos): {}", o.tareas[i].motivo.trim_start_matches(PREFIJO));
            let caracteres: Vec<_> = pregunta.chars().collect();
            let mut ids = Vec::new();
            for parte in caracteres.chunks(900) {
                crate::mensajes_cola::encolar(o, &parte.iter().collect::<String>(), Some(tid), super::lecciones::ahora())?;
                ids.push(o.mensajes.last().ok_or("No se pudo guardar la pregunta")?.id.clone());
            }
            crate::mensajes_cola::encolar(o, &format!("Respuesta del operador a tu última pregunta: {respuesta}"), Some(tid), super::lecciones::ahora())?;
            ids.push(o.mensajes.last().ok_or("No se pudo guardar la respuesta")?.id.clone());
            // La respuesta debe caber en el primer turno incluso con notas anteriores pendientes.
            o.mensajes.sort_by_key(|m| !ids.contains(&m.id));
            o.tareas[i].estado = EstadoTarea::Pendiente;
            o.tareas[i].intento_aprobado = true;
            o.tareas[i].motivo = "Pregunta respondida; continuará con la respuesta del operador".into();
            o.pausado = false;
        } else if accion == "cancelar_pregunta" {
            o.tareas[i].estado = EstadoTarea::Descartada;
            o.tareas[i].motivo = "Pregunta y tarea canceladas por el operador".into();
        } else { return Err("Acción de pregunta desconocida".into()) }
        Ok(())
    })?;
    Ok(Value::Null)
}

#[cfg(test)] mod tests;
