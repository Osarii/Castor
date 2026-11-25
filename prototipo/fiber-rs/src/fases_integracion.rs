//! Compuerta de integración de fases concurrentes (`confirmar_integracion`).
//!
//! Integra la rama `castor/fase/<run_id>` de una fase verificada en la rama actual del
//! repositorio. Es serial para todo el proceso: nunca hay dos integraciones a la vez. Como cada
//! integración mueve la base, un conflicto con una fase ya integrada se detecta aquí (el merge
//! falla y se aborta sin dejar rastro) y los manifiestos sin trabajo conservado (sin empezar,
//! cancelados o fallidos) se actualizan a la nueva base y se revalidan.

use std::path::Path;
use std::sync::Mutex;

use serde_json::Value;

use crate::mission::{validar_manifiesto, ManifiestoMision};
use crate::objetivos::{EstadoTarea, Objetivo};
use crate::objetivos_store::ObjetivosStore;
use crate::safe_git::{archivos_modificados, comprobar_bloqueo_host, git_seguro, head_sha};

static INTEGRACION: Mutex<()> = Mutex::new(());

fn pendiente_de_integrar(o: &Objetivo, tid: &str) -> bool {
    o.tareas.iter().any(|t| {
        t.entrada.id == tid && t.estado == EstadoTarea::Verificada && t.rama_fase.is_some() && t.integrada_en.is_none()
    })
}

/// `true` si `tarea` es una fase verificada con rama propia que espera su integración.
pub fn es_integracion_de_fase(store: &dyn ObjetivosStore, objetivo_id: &str, tid: &str) -> bool {
    store.obtener(objetivo_id).is_ok_and(|o| pendiente_de_integrar(&o, tid))
}

/// Integra la rama de la fase `tid`. Devuelve el objetivo actualizado.
pub fn integrar_fase(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str) -> Result<Objetivo, String> {
    let _turno = INTEGRACION.lock().unwrap_or_else(|e| e.into_inner());
    let o = store.obtener(objetivo_id)?;
    if o.cancelado || o.vencido {
        return Err("Objetivo cancelado o vencido".into());
    }
    if !pendiente_de_integrar(&o, tid) {
        return Err(format!("La tarea '{tid}' no es una fase verificada pendiente de integrar"));
    }
    let tarea = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
    let rama = tarea.rama_fase.clone().unwrap_or_default();
    let repo_txt = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| v.manifiesto.pointer("/project/repo")).and_then(Value::as_str)
        .ok_or("Falta repo en el manifiesto")?.to_string();
    let repo = Path::new(&repo_txt);

    comprobar_bloqueo_host(repo)?;
    git_seguro(repo, &["symbolic-ref", "--quiet", "HEAD"])
        .map_err(|_| "El repositorio está en HEAD desacoplado; cambie a una rama antes de integrar".to_string())?;
    let sucios = archivos_modificados(repo)?;
    if !sucios.is_empty() {
        return Err(format!("El repositorio tiene cambios sin confirmar ({}); guárdelos antes de integrar", sucios.join(", ")));
    }
    let tip = git_seguro(repo, &["rev-parse", "--verify", &format!("refs/heads/{rama}^{{commit}}")])
        .map_err(|_| format!("La rama {rama} de la fase ya no existe"))?;
    if tarea.commit_fase.as_deref().is_some_and(|c| c != tip) {
        return Err(format!("La rama {rama} cambió después de verificarse; no se integra"));
    }

    let mensaje = format!("Integra la fase {tid} ({rama})");
    let fusion = git_seguro(repo, &["-c", "user.name=Castor Fiber", "-c", "user.email=fiber@local.invalid",
        "merge", "--no-ff", "-m", &mensaje, &rama]);
    if let Err(e) = fusion {
        // Git escribe el conflicto en stdout: se anotan los archivos antes de abortar.
        let choques = git_seguro(repo, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
        let choques = choques.lines().collect::<Vec<_>>().join(", ");
        let detalle = if choques.is_empty() { e } else { format!("conflicto en {choques}") };
        let _ = git_seguro(repo, &["merge", "--abort"]);
        let motivo = format!("CONFLICTO_INTEGRACION: la base se movió y la rama {rama} no se integra limpiamente: {detalle}");
        let m = motivo.clone();
        let _ = store.cambiar(objetivo_id, "conflicto_integracion", &mut |obj| {
            if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) { t.motivo = m.clone(); }
            Ok(())
        });
        return Err(motivo);
    }
    let nueva_base = head_sha(repo)?;

    let actualizado = store.cambiar(objetivo_id, "integracion_fase", &mut |obj| {
        let i = obj.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
        obj.tareas[i].integrada_en = Some(nueva_base.clone());
        obj.tareas[i].rama_fase = None;
        obj.tareas[i].motivo = format!("Fase integrada; la base vigente es {nueva_base}");
        let integradas: Vec<String> = obj.tareas.iter().filter(|t| t.integrada_en.is_some()).map(|t| t.entrada.id.clone()).collect();
        // Todo lo que no conserva trabajo sobre la base vieja (sin empezar, cancelado o fallido) pasa a
        // la nueva: un reintento serial exige que la base sea el HEAD actual.
        for t in obj.tareas.iter_mut().filter(|t| t.checkpoint.is_none() && t.rama_fase.is_none()
            && matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida))
        {
            let mut invalido = None;
            for v in &mut t.entrada.variantes {
                v.manifiesto["project"]["base_commit"] = Value::String(nueva_base.clone());
                let valido = serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone())
                    .map_err(|e| e.to_string()).and_then(|m| validar_manifiesto(&m));
                if let Err(e) = valido { invalido = Some(e); }
            }
            if let Some(e) = invalido {
                t.estado = EstadoTarea::EsperandoAprobacion;
                t.motivo = format!("BLOQUEO: el manifiesto no es válido contra la nueva base {nueva_base}: {e}");
            } else if t.base_integrada.is_none() && !t.entrada.depende_de.is_empty()
                && t.entrada.depende_de.iter().all(|d| integradas.contains(d))
            {
                t.base_integrada = Some(nueva_base.clone());
                t.estado = EstadoTarea::Pendiente;
                t.motivo = format!("Base Git integrada por la compuerta: {nueva_base}");
                t.intento_aprobado = false;
            }
        }
        obj.revision_plan += 1;
        Ok(())
    })?;

    match crate::fases_git::listar_fases(data).into_iter().find(|f| f.rama == rama) {
        Some(fase) => fase.eliminar_todo(data),
        None => { let _ = git_seguro(repo, &["branch", "-D", &rama]); }
    }
    Ok(actualizado)
}
