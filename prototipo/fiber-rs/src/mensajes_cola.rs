use serde::{Deserialize, Serialize};

use crate::objetivos::{EstadoTarea, Objetivo};
use crate::objetivos_store::ObjetivosStore;
use crate::turno_operador::TurnoOperador;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoMensaje { Pendiente, Entregado, Cancelado }

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EntregaMensaje {
    pub mision: String,
    pub tarea: String,
    pub hora: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MensajeCola {
    pub id: String,
    pub texto: String,
    pub tarea: Option<String>,
    pub estado: EstadoMensaje,
    pub creado: String,
    pub editado: Option<String>,
    pub entregado_en: Option<EntregaMensaje>,
}

fn validar_texto(texto: &str) -> Result<String, String> {
    let texto = texto.trim();
    if crate::secretos::contiene(texto) { return Err("La nota contiene una clave privada".into()); }
    if texto.is_empty() || texto.chars().count() > 1000 || texto.contains('\0') {
        return Err("La nota debe tener entre 1 y 1000 caracteres y no contener NUL".into());
    }
    Ok(texto.into())
}

fn disponible(o: &Objetivo, ahora: u64) -> Result<(), String> {
    if o.cancelado || o.vencido || o.vencio(ahora) || o.tareas.iter().all(|t| matches!(t.estado, EstadoTarea::Verificada | EstadoTarea::Descartada)) {
        return Err("El objetivo está cancelado, vencido o sin turnos pendientes".into());
    }
    Ok(())
}

pub fn encolar(o: &mut Objetivo, texto: &str, tarea: Option<&str>, ahora: u64) -> Result<(), String> {
    disponible(o, ahora)?;
    if let Some(tarea) = tarea {
        let destino = o.tareas.iter().find(|t| t.entrada.id == tarea).ok_or("La tarea indicada no existe")?;
        if matches!(destino.estado, EstadoTarea::Verificada | EstadoTarea::Descartada) {
            return Err("Esa tarea ya terminó y no tendrá más turnos".into());
        }
    }
    if o.mensajes.iter().filter(|m| m.estado == EstadoMensaje::Pendiente).count() >= 20 {
        return Err("La cola ya tiene 20 notas pendientes".into());
    }
    let texto = validar_texto(texto)?;
    o.mensajes.push(MensajeCola { id: uuid::Uuid::new_v4().to_string(), texto, tarea: tarea.map(str::to_owned), estado: EstadoMensaje::Pendiente, creado: crate::objetivos::tiempo_actual_rfc3339(), editado: None, entregado_en: None });
    podar(o);
    Ok(())
}

pub fn editar(o: &mut Objetivo, id: &str, texto: &str, ahora: u64) -> Result<(), String> {
    disponible(o, ahora)?;
    let texto = validar_texto(texto)?;
    let m = o.mensajes.iter_mut().find(|m| m.id == id).ok_or("La nota no existe")?;
    if m.estado != EstadoMensaje::Pendiente { return Err("La nota ya fue entregada o cancelada; no se puede editar".into()); }
    m.texto = texto;
    m.editado = Some(crate::objetivos::tiempo_actual_rfc3339());
    Ok(())
}

/// Retirar una nota pendiente siempre se permite, aunque ya no queden turnos.
pub fn cancelar(o: &mut Objetivo, id: &str) -> Result<(), String> {
    let m = o.mensajes.iter_mut().find(|m| m.id == id).ok_or("La nota no existe")?;
    if m.estado != EstadoMensaje::Pendiente { return Err("La nota ya fue entregada o cancelada; no se puede cancelar".into()); }
    m.estado = EstadoMensaje::Cancelado;
    Ok(())
}

pub fn tomar(o: &mut Objetivo, tarea: &str, mision: &str) -> TurnoOperador {
    let mut turno = TurnoOperador::default();
    let mut caracteres = 0;
    for m in &mut o.mensajes {
        let largo = m.texto.chars().count();
        if m.estado == EstadoMensaje::Pendiente && m.tarea.as_deref().is_none_or(|t| t == tarea) {
            if caracteres + largo > 4000 { break; }
            caracteres += largo;
            m.estado = EstadoMensaje::Entregado;
            m.entregado_en = Some(EntregaMensaje { mision: mision.into(), tarea: tarea.into(), hora: crate::objetivos::tiempo_actual_rfc3339() });
            turno.notas.push(m.texto.clone());
        }
    }
    turno
}

pub fn devolver_sin_recibos(o: &mut Objetivo, mision: &str) {
    for m in &mut o.mensajes {
        if m.estado == EstadoMensaje::Entregado && m.entregado_en.as_ref().is_some_and(|e| e.mision == mision) {
            m.estado = EstadoMensaje::Pendiente;
            m.entregado_en = None;
        }
    }
}

fn podar(o: &mut Objetivo) {
    while o.mensajes.len() > 100 {
        if let Some(i) = o.mensajes.iter().position(|m| m.estado != EstadoMensaje::Pendiente) { o.mensajes.remove(i); } else { break; }
    }
}

#[cfg(test)]
#[path = "mensajes_cola/tests.rs"]
mod tests;

pub fn comando(store: &mut dyn ObjetivosStore, accion: &str, id: &str, datos: &serde_json::Value, ahora: u64) -> Result<serde_json::Value, String> {
    let objetivo = store.cambiar(id, accion, &mut |o| match accion {
        "encolar_mensaje" => encolar(o, datos.get("texto").and_then(serde_json::Value::as_str).ok_or("Falta parámetro 'texto'")?, datos.get("tarea").and_then(serde_json::Value::as_str), ahora),
        "editar_mensaje" => editar(o, datos.get("mensaje").and_then(serde_json::Value::as_str).ok_or("Falta parámetro 'mensaje'")?, datos.get("texto").and_then(serde_json::Value::as_str).ok_or("Falta parámetro 'texto'")?, ahora),
        "cancelar_mensaje" => cancelar(o, datos.get("mensaje").and_then(serde_json::Value::as_str).ok_or("Falta parámetro 'mensaje'")?),
        _ => Err("Acción de nota desconocida".into()),
    })?;
    serde_json::to_value(objetivo).map_err(|e| e.to_string())
}
