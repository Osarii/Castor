//! El silencio requiere decisión humana, incluso si aún queda presupuesto.
use crate::{evidence::EvidenciaCorrida, mission::ManifiestoMision, objetivos::{CheckpointTarea, EstadoTarea, Objetivo}};

const REANUDAR: &str = "Reanudación solicitada por el operador; deteniendo el intento anterior";

pub fn reanudacion_solicitada(obj: &Objetivo, tarea: &str) -> bool {
    obj.tareas.iter().any(|t| t.entrada.id == tarea && t.motivo == REANUDAR)
}

pub fn solicitar_reanudacion(misiones: &crate::misiones_activas::MisionesActivas, data: &std::path::Path, id: &str, tarea: &str) -> Result<serde_json::Value, String> {
    use crate::objetivos_store::ObjetivosStore;
    let mut store = crate::objetivos_store::JsonObjetivosStore::abrir_escritura(data)?;
    let mut run = String::new();
    store.cambiar(id, "reanudacion_solicitada", &mut |obj| {
        let i = obj.tareas.iter().position(|t| t.entrada.id == tarea).ok_or("Tarea desconocida")?;
        if obj.cancelado || obj.vencido || !obj.permite_intento(i) || obj.tareas[i].intentos >= obj.politica.intentos_totales {
            return Err("No quedan intentos o presupuesto para reanudar esta corrida".into());
        }
        let t = &mut obj.tareas[i];
        if t.estado != EstadoTarea::EnCurso { return Err("La corrida ya no está en curso".into()); }
        run = t.mision.clone().ok_or("La tarea no tiene misión activa")?;
        t.motivo = REANUDAR.into();
        Ok(())
    })?;
    if !misiones.cancelar(&run) { return Err("La misión ya no está activa; actualiza su estado".into()); }
    Ok(serde_json::json!({"deteniendo": true}))
}

pub fn conciliar_reanudacion(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida, manifiesto: &ManifiestoMision, rama: Option<&str>) {
    // Conservar fallos de terminación y de HEAD: el checkpoint debe quedar bloqueado si no es seguro.
    let fallo_guardado = ev.reason.as_deref() == Some("RESULT_WRITE");
    let motivo = format!("SILENCIO: Reinicio solicitado por el operador; {}{}", ev.error.as_deref().unwrap_or_default(),
        if fallo_guardado { "; TERMINATION_UNCONFIRMED: no se pudo guardar el resultado" } else { "" });
    conservar(obj, i, ev, manifiesto, rama, &motivo);
}

pub fn motivo(ev: &EvidenciaCorrida) -> Option<&str> {
    [ev.error.as_deref(), ev.reason.as_deref()].into_iter().flatten()
        .find_map(|s| s.find("SILENCIO:").map(|i| &s[i..]))
}

pub fn conciliar(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida, manifiesto: &ManifiestoMision,
    rama: Option<&str>) -> bool {
    let Some(motivo) = motivo(ev) else { return false };
    conservar(obj, i, ev, manifiesto, rama, motivo);
    true
}

fn conservar(obj: &mut Objetivo, i: usize, ev: &EvidenciaCorrida, manifiesto: &ManifiestoMision, rama: Option<&str>, motivo: &str) {
    let t = &mut obj.tareas[i];
    let cambio_base = ev.reason.as_deref() == Some("HEAD_CAMBIO_DURANTE_FASE");
    t.estado = if motivo.contains("TERMINATION_UNCONFIRMED") || cambio_base { EstadoTarea::Bloqueada } else { EstadoTarea::Parcial };
    t.intento_aprobado = false;
    t.motivo = motivo.to_owned();
    if cambio_base { t.motivo.push_str("; El HEAD o la rama cambiaron: revise la base antes de reanudar"); }
    let mut archivos_tocados = ev.changed_files.clone();
    if let Some(previo) = &t.checkpoint { archivos_tocados.extend(previo.archivos_tocados.clone()); }
    let alcance = ev.alcance_con_instalacion(&manifiesto.authorized_files);
    archivos_tocados.retain(|r| crate::scope_audit::ruta_autorizada(r, &alcance));
    archivos_tocados.sort();
    archivos_tocados.dedup();
    t.checkpoint = Some(CheckpointTarea {
        run_id: ev.run_id.clone(), base_commit: manifiesto.project.base_commit.clone(),
        base_rama: rama.map(str::to_owned), archivos_tocados,
    });
    obj.pausado = true;
}
