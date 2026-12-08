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
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use crate::safe_git::{archivos_modificados, comprobar_bloqueo_host, git_seguro, head_sha};

static INTEGRACION: Mutex<()> = Mutex::new(());

#[cfg(test)]
std::thread_local! {
    pub(crate) static ESPERA_INTEGRACION_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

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
    integrar_fase_revisada(store, data, objetivo_id, tid, None)
}

/// La aprobación humana solo vale para el candidato, base y resultados vistos.
pub(crate) fn integrar_fase_revisada(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str, aprobacion: Option<&Value>) -> Result<Objetivo, String> {
    let _cerebro = crate::cerebro::ambito(Some(data));
    #[cfg(test)]
    let antes = std::time::Instant::now();
    let _turno = INTEGRACION.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(test)]
    ESPERA_INTEGRACION_US.set(antes.elapsed().as_micros() as u64);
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

    let variante = tarea.entrada.variantes.get(tarea.variante).ok_or_else(|| {
        format!(
            "MODULOS_MANIFIESTO: variante {} no disponible para la tarea '{tid}'",
            tarea.variante
        )
    })?;
    let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
        .map_err(|e| format!("MODULOS_MANIFIESTO: {e}"))?;
    let t = crate::contratos::motor::tarea(&manifiesto, repo, tid, vec![]);
    if let Some(aprobacion) = aprobacion {
        let informe = crate::cerebro::veredicto::evaluar(data, t, &tip, &o.id, o.revision_plan, &manifiesto.project.id)?;
        informe.validar(aprobacion)?;
        if head_sha(repo)? != informe.destino || crate::secretos::redactar(&git_seguro(repo, &["symbolic-ref", "--quiet", "HEAD"])?) != informe.rama_destino
            || git_seguro(repo, &["rev-parse", "--verify", &format!("refs/heads/{rama}^{{commit}}")])? != tip {
            return Err("CEREBRO_VEREDICTO_CAMBIO: la base o el candidato cambiaron durante la comprobación; vuelve a revisar.".into());
        }
        if !archivos_modificados(repo)?.is_empty() {
            return Err("CEREBRO_VEREDICTO_CAMBIO: aparecieron cambios locales durante la comprobación; guárdalos antes de integrar.".into());
        }
    } else {
        let contexto = crate::contratos::motor::ContextoModulo {
            proyecto_id: Some(manifiesto.project.id.clone()), datos_dir: Some(data.into()),
        };
        crate::contratos::motor::con_contexto(Some(contexto), || {
            crate::contratos::motor::comprobar_integracion(t, &tip)
        })?;
    }

    crate::live_projects::importacion::comprobar_rama(repo)?;
    let mensaje = format!("Integra la fase {tid} ({rama})");
    let fusion = git_seguro(repo, &["-c", "user.name=Quimera Fiber", "-c", "user.email=fiber@local.invalid",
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
        let integradas: Vec<String> = obj.tareas.iter().filter(|t| t.integrada_en.is_some() || (t.estado == EstadoTarea::Verificada && t.rama_fase.is_none())).map(|t| t.entrada.id.clone()).collect();
        // Todo lo que no conserva trabajo sobre la base vieja (sin empezar, cancelado o fallido) pasa a
        // la nueva: un reintento serial exige que la base sea el HEAD actual.
        for t in obj.tareas.iter_mut().filter(|t| t.checkpoint.is_none() && t.rama_fase.is_none()
            && matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida))
        {
            let mismo_proyecto = |v: &crate::objetivos::Variante| {
                v.manifiesto.pointer("/project/repo").and_then(Value::as_str) == Some(repo_txt.as_str())
                    && v.manifiesto.pointer("/project/id").and_then(Value::as_str) == Some(manifiesto.project.id.as_str())
            };
            if !t.entrada.variantes.get(t.variante).is_some_and(&mismo_proyecto) { continue; }
            let mut invalido = None;
            for v in t.entrada.variantes.iter_mut().filter(|v| mismo_proyecto(v)) {
                v.manifiesto["project"]["base_commit"] = Value::String(nueva_base.clone());
                let valido = serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone())
                    .map_err(|e| e.to_string()).and_then(|m| validar_manifiesto(&m));
                if let Err(e) = valido { invalido = Some(e); }
            }
            if t.base_integrada.is_some() { t.base_integrada = Some(nueva_base.clone()); }
            if let Some(e) = invalido {
                if t.estado == EstadoTarea::Pendiente { t.estado = EstadoTarea::EsperandoAprobacion; }
                t.motivo = format!("BLOQUEO: el manifiesto no es válido contra la nueva base {nueva_base}: {e}");
            } else if !t.entrada.depende_de.is_empty()
                && t.entrada.depende_de.iter().all(|d| integradas.contains(d))
            {
                t.base_integrada = Some(nueva_base.clone());
                if t.estado == EstadoTarea::Pendiente {
                    t.motivo = format!("Base Git integrada por la compuerta: {nueva_base}");
                }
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

/// Acciones de la compuerta que abren el almacén solo por operación: integrar tarda (merge y
/// limpieza) y las fases en curso deben poder guardar su resultado mientras tanto. Devuelve `None`
/// si la acción no es de una fase con rama (la atiende el flujo general).
pub fn comando_de_fase(data: &Path, accion: &str, datos: &Value) -> Option<Result<Value, String>> {
    if !matches!(accion, "confirmar_integracion" | "reejecutar_fase") {
        return None;
    }
    let mut store = StorePorOperacion::nuevo(data.to_path_buf());
    let (id, tid) = (datos.get("id").and_then(Value::as_str), datos.get("tarea").and_then(Value::as_str));
    let resultado = if accion == "reejecutar_fase" {
        match (id, tid) {
            _ if datos.get("confirmado") != Some(&Value::Bool(true)) =>
                Err("Reejecutar una fase consume cuota y descarta su rama; requiere \"confirmado\": true".into()),
            (Some(id), Some(tid)) => reejecutar_fase(&mut store, data, id, tid),
            _ => Err("Faltan los parámetros 'id' y 'tarea'".into()),
        }
    } else {
        let (id, tid) = (id?, tid?);
        if !es_integracion_de_fase(&store, id, tid) {
            return None;
        }
        integrar_fase(&mut store, data, id, tid)
    };
    Some(resultado.and_then(|o| serde_json::to_value(&o).map_err(|e| format!("Error serializando resultado: {e}"))))
}

/// Salida de un conflicto de integración: descarta la rama de la fase y la deja pendiente para
/// ejecutarse de nuevo sobre el HEAD actual del repositorio. Respeta los límites de intentos.
pub fn reejecutar_fase(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str) -> Result<Objetivo, String> {
    let _turno = INTEGRACION.lock().unwrap_or_else(|e| e.into_inner());
    let o = store.obtener(objetivo_id)?;
    if o.cancelado || o.vencido {
        return Err("Objetivo cancelado o vencido".into());
    }
    let i = o.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
    let tarea = &o.tareas[i];
    if !pendiente_de_integrar(&o, tid) || !tarea.motivo.starts_with("CONFLICTO_INTEGRACION") {
        return Err(format!("La tarea '{tid}' no tiene un conflicto de integración pendiente"));
    }
    if tarea.intentos >= o.politica.intentos_totales || tarea.intentos_agente >= o.politica.intentos_por_agente {
        return Err("No quedan intentos autorizados para esta fase".into());
    }
    if !o.permite_intento(i) {
        return Err("Presupuesto de invocaciones agotado".into());
    }
    let rama = tarea.rama_fase.clone().unwrap_or_default();
    let repo_txt = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| v.manifiesto.pointer("/project/repo")).and_then(Value::as_str)
        .ok_or("Falta repo en el manifiesto")?.to_string();
    let repo = Path::new(&repo_txt);
    let base = head_sha(repo)?;
    let mut variantes = tarea.entrada.variantes.clone();
    for v in &mut variantes {
        v.manifiesto["project"]["base_commit"] = Value::String(base.clone());
        let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
        validar_manifiesto(&m)?;
    }

    let actualizado = store.cambiar(objetivo_id, "reejecutar_fase", &mut |obj| {
        if !pendiente_de_integrar(obj, tid) {
            return Err("La fase cambió antes de reejecutarla".into());
        }
        let t = obj.tareas.iter_mut().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
        t.entrada.variantes = variantes.clone();
        t.estado = EstadoTarea::Pendiente;
        t.rama_fase = None;
        t.commit_fase = None;
        t.intento_aprobado = true;
        if !t.entrada.depende_de.is_empty() {
            t.base_integrada = Some(base.clone());
        }
        t.motivo = format!("Reejecución autorizada tras conflicto, sobre la base {base}");
        obj.pausado = false;
        obj.fases_verificadas_corrida = 0;
        obj.revision_plan += 1;
        Ok(())
    })?;

    // La rama vieja se borra solo cuando el almacén ya no la referencia.
    match crate::fases_git::listar_fases(data).into_iter().find(|f| f.rama == rama) {
        Some(fase) => fase.eliminar_todo(data),
        None => { let _ = git_seguro(repo, &["branch", "-D", &rama]); }
    }
    Ok(actualizado)
}
