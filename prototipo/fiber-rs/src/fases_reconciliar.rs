//! Reconciliación al iniciar: worktrees de fase sobrantes y resultados sin commit.
//!
//! Se ejecuta DESPUÉS de `objetivo_reinicio::recuperar`, que ya convirtió los intentos huérfanos
//! en resultado válido o en «esperando aprobación». Aquí se decide qué pasa con el trabajo en disco.

use std::path::Path;

use crate::fases_git::{carpetas_sin_meta, listar_fases, FaseWorktree};
use crate::objetivos::{EstadoTarea, Objetivo};
use crate::objetivos_store::ObjetivosStore;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct InformeReconciliacion {
    /// Resultados verificados cuyo worktree se confirmó en su rama.
    pub confirmadas: Vec<String>,
    /// Fases descartadas (worktree y rama eliminados).
    pub eliminadas: Vec<String>,
    /// Carpetas de worktree sin metadato que se borraron.
    pub carpetas_sobrantes: usize,
}

fn dueno(objetivos: &[Objetivo], run_id: &str) -> Option<(usize, usize)> {
    objetivos.iter().enumerate().find_map(|(oi, o)| {
        o.tareas.iter().position(|t| t.mision.as_deref() == Some(run_id) || t.historial_misiones.iter().any(|m| m == run_id))
            .map(|ti| (oi, ti))
    })
}

pub fn reconciliar(store: &mut dyn ObjetivosStore, data: &Path) -> Result<InformeReconciliacion, String> {
    let mut informe = InformeReconciliacion::default();
    let fases = listar_fases(data);
    if !fases.is_empty() {
        let mut objetivos = store.listar()?;
        for fase in &fases {
            reconciliar_fase(store, data, fase, &mut objetivos, &mut informe)?;
        }
    }
    for carpeta in carpetas_sin_meta(data) {
        if std::fs::remove_dir_all(&carpeta).is_ok() {
            informe.carpetas_sobrantes += 1;
        }
    }
    Ok(informe)
}

/// Recupera y reconcilia solo las fases con PID ausente.
pub fn recuperar_fases_muertas(store: &mut dyn ObjetivosStore, data: &Path) -> Result<(), String> {
    for fase in listar_fases(data) {
        if fase.pid.is_none_or(crate::proceso::vivo) { continue; }
        crate::objetivo_reinicio::recuperar_mision(store, data, &fase.run_id)?;
        let mut objetivos = store.listar()?;
        reconciliar_fase(store, data, &fase, &mut objetivos, &mut InformeReconciliacion::default())?;
    }
    Ok(())
}

/// Reconcilia las fases de un objetivo sin trabajador vivo, sin esperar al próximo arranque.
/// Va siempre después de `recuperar_objetivo` o `recuperar_proyecto`.
pub fn reconciliar_objetivo(store: &mut dyn ObjetivosStore, data: &Path, id: &str) -> Result<(), String> {
    let mut objetivos = vec![store.obtener(id)?];
    for fase in listar_fases(data) {
        let de_otro_proceso = fase.pid.is_some_and(|pid| pid != std::process::id() && crate::proceso::vivo(pid));
        if de_otro_proceso || dueno(&objetivos, &fase.run_id).is_none() { continue; }
        reconciliar_fase(store, data, &fase, &mut objetivos, &mut InformeReconciliacion::default())?;
    }
    Ok(())
}

fn reconciliar_fase(
    store: &mut dyn ObjetivosStore,
    data: &Path,
    fase: &FaseWorktree,
    objetivos: &mut [Objetivo],
    informe: &mut InformeReconciliacion,
) -> Result<(), String> {
    let Some((oi, ti)) = dueno(objetivos, &fase.run_id) else {
        fase.eliminar_todo(data);
        informe.eliminadas.push(fase.run_id.clone());
        return Ok(());
    };
    let o_id = objetivos[oi].id.clone();
    let t = &objetivos[oi].tareas[ti];
    let tid = t.entrada.id.clone();
    let es_su_intento = t.mision.as_deref() == Some(fase.run_id.as_str());
    match t.estado {
        EstadoTarea::EnCurso => {}
        EstadoTarea::AuditoriaIncompleta if es_su_intento && !objetivos[oi].cancelado => {}
        // Antes que el checkpoint: la reserva del intento deja uno y la fase quedaría verificada sin integrarse.
        EstadoTarea::Verificada if es_su_intento && t.rama_fase.is_none() && t.integrada_en.is_none() => {
            confirmar_huerfana(store, data, &o_id, &tid, fase, &mut objetivos[oi].tareas[ti], informe)?;
        }
        _ if !objetivos[oi].cancelado && t.checkpoint.as_ref().is_some_and(|c| c.run_id == fase.run_id) => {}
        _ if t.integrada_en.is_some() || !es_su_intento => {
            fase.eliminar_todo(data);
            informe.eliminadas.push(fase.run_id.clone());
        }
        EstadoTarea::Verificada => fase.quitar_worktree(),
        _ => {
            let m = t.entrada.variantes.get(t.variante).ok_or("Falta el manifiesto de la fase interrumpida")?;
            let m = serde_json::from_value(m.manifiesto.clone()).map_err(|e| e.to_string())?;
            match crate::fase_silencio::recuperar(data, &m, &fase.run_id) {
                Ok(Some(c)) => {
                    store.cambiar(&o_id, "checkpoint_recuperado", &mut |o| {
                        o.tareas[ti].checkpoint = Some(c.clone());
                        Ok(())
                    })?;
                    objetivos[oi].tareas[ti].checkpoint = Some(c);
                }
                Ok(None) => {
                    fase.eliminar_todo(data);
                    informe.eliminadas.push(fase.run_id.clone());
                }
                Err(error) => {
                    store.cambiar(&o_id, "checkpoint_no_disponible", &mut |o| {
                        o.tareas[ti].estado = EstadoTarea::EsperandoAprobacion;
                        o.tareas[ti].motivo = format!("BLOQUEO: no se pudo guardar el punto de control: {error}. El trabajo sigue en la copia de la fase; puedes elegir «Empezar de cero».");
                        Ok(())
                    })?;
                }
            }
        }
    }
    Ok(())
}

/// El resultado se verificó pero el proceso murió antes del commit: se confirma ahora o se pide revisión.
fn confirmar_huerfana(
    store: &mut dyn ObjetivosStore,
    data: &Path,
    objetivo: &str,
    tid: &str,
    fase: &FaseWorktree,
    tarea_cache: &mut crate::objetivos::Tarea,
    informe: &mut InformeReconciliacion,
) -> Result<(), String> {
    let commit = if fase.ruta().is_dir() { fase.confirmar(&format!("Fase {tid} ({}) recuperada", fase.run_id)).ok() } else { None };
    match commit {
        Some(sha) => {
            fase.quitar_worktree();
            let rama = fase.rama.clone();
            let motivo = format!("Resultado recuperado en la rama {rama} a la espera de integración");
            store.cambiar(objetivo, "fase_recuperada", &mut |obj| {
                if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                    t.rama_fase = Some(rama.clone());
                    t.commit_fase = Some(sha.clone());
                    t.checkpoint = None;
                    t.motivo = motivo.clone();
                }
                Ok(())
            })?;
            tarea_cache.rama_fase = Some(rama);
            tarea_cache.commit_fase = Some(sha);
            tarea_cache.checkpoint = None;
            tarea_cache.motivo = motivo;
            informe.confirmadas.push(fase.run_id.clone());
        }
        None => {
            fase.eliminar_todo(data);
            let motivo = "El worktree de la fase se perdió; revise y vuelva a ejecutarla".to_string();
            store.cambiar(objetivo, "fase_perdida", &mut |obj| {
                if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                    t.estado = EstadoTarea::EsperandoAprobacion;
                    t.motivo = motivo.clone();
                }
                Ok(())
            })?;
            tarea_cache.estado = EstadoTarea::EsperandoAprobacion;
            tarea_cache.motivo = motivo;
            informe.eliminadas.push(fase.run_id.clone());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct StoreContador {
        listar_llamadas: AtomicUsize,
    }
    impl ObjetivosStore for StoreContador {
        fn crear(&mut self, _: &Objetivo) -> Result<(), String> { Ok(()) }
        fn obtener(&self, _: &str) -> Result<Objetivo, String> { Err("no existe".into()) }
        fn listar(&self) -> Result<Vec<Objetivo>, String> {
            self.listar_llamadas.fetch_add(1, Ordering::SeqCst);
            Ok(vec![])
        }
        fn cambiar(&mut self, _: &str, _: &str, _: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> {
            Err("no implementado".into())
        }
        fn cambiar_con_detalle(&mut self, _: &str, _: &str, _: serde_json::Value, _: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> {
            Err("no implementado".into())
        }
        fn eventos(&self, _: &str) -> Result<serde_json::Value, String> { Ok(serde_json::json!([])) }
        fn eliminar(&mut self, _: &str) -> Result<(), String> { Ok(()) }
        fn reporte(&self, _: &str) -> Result<serde_json::Value, String> { Ok(serde_json::json!({})) }
        fn guardar_plantilla(&mut self, _: &str, _: &Objetivo) -> Result<serde_json::Value, String> { Ok(serde_json::json!({})) }
        fn listar_plantillas(&self) -> Result<serde_json::Value, String> { Ok(serde_json::json!([])) }
        fn obtener_plantilla(&self, _: &str) -> Result<crate::objetivos::NuevoObjetivo, String> { Err("no implementado".into()) }
    }

    #[test]
    fn reconciliar_lee_objetivos_una_sola_vez_fuera_del_bucle() {
        let dir = std::env::temp_dir().join(format!("fiber-reconciliar-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("fases-meta")).unwrap();
        let mut store = StoreContador { listar_llamadas: AtomicUsize::new(0) };

        // Sin fases: no debe leer el almacén en absoluto.
        reconciliar(&mut store, &dir).unwrap();
        assert_eq!(store.listar_llamadas.load(Ordering::SeqCst), 0);

        // Con múltiples fases huérfanas: debe llamar a listar() una sola vez.
        for _ in 0..3 {
            let id = uuid::Uuid::new_v4().to_string();
            let meta = FaseWorktree {
                run_id: id.clone(),
                repo: dir.to_string_lossy().into_owned(),
                ruta: dir.join("fases-worktrees").join(&id).to_string_lossy().into_owned(),
                rama: format!("castor/fase/{id}"),
                base_commit: "0000000000000000000000000000000000000000".into(),
                pid: None,
            };
            std::fs::write(
                dir.join("fases-meta").join(format!("{id}.json")),
                serde_json::to_vec(&meta).unwrap(),
            ).unwrap();
        }
        let informe = reconciliar(&mut store, &dir).unwrap();
        assert_eq!(store.listar_llamadas.load(Ordering::SeqCst), 1);
        assert_eq!(informe.eliminadas.len(), 3);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
