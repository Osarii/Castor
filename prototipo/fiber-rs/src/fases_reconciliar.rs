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

fn dueno<'a>(objetivos: &'a [Objetivo], run_id: &str) -> Option<(&'a Objetivo, usize)> {
    objetivos.iter().find_map(|o| {
        o.tareas.iter().position(|t| t.mision.as_deref() == Some(run_id) || t.historial_misiones.iter().any(|m| m == run_id))
            .map(|i| (o, i))
    })
}

pub fn reconciliar(store: &mut dyn ObjetivosStore, data: &Path) -> Result<InformeReconciliacion, String> {
    let mut informe = InformeReconciliacion::default();
    let objetivos = store.listar()?;
    for fase in listar_fases(data) {
        let Some((o, i)) = dueno(&objetivos, &fase.run_id) else {
            fase.eliminar_todo(data);
            informe.eliminadas.push(fase.run_id);
            continue;
        };
        let t = &o.tareas[i];
        let es_su_intento = t.mision.as_deref() == Some(fase.run_id.as_str());
        match t.estado {
            EstadoTarea::EnCurso => {}
            _ if t.integrada_en.is_some() || !es_su_intento => {
                fase.eliminar_todo(data);
                informe.eliminadas.push(fase.run_id);
            }
            EstadoTarea::Verificada if t.rama_fase.is_none() => confirmar_huerfana(store, data, &o.id, &t.entrada.id, &fase, &mut informe)?,
            EstadoTarea::Verificada => fase.quitar_worktree(),
            _ => {
                fase.eliminar_todo(data);
                informe.eliminadas.push(fase.run_id);
            }
        }
    }
    for carpeta in carpetas_sin_meta(data) {
        if std::fs::remove_dir_all(&carpeta).is_ok() {
            informe.carpetas_sobrantes += 1;
        }
    }
    Ok(informe)
}

/// El resultado se verificó pero el proceso murió antes del commit: se confirma ahora o se pide revisión.
fn confirmar_huerfana(
    store: &mut dyn ObjetivosStore, data: &Path, objetivo: &str, tid: &str, fase: &FaseWorktree, informe: &mut InformeReconciliacion,
) -> Result<(), String> {
    let commit = if fase.ruta().is_dir() { fase.confirmar(&format!("Fase {tid} ({}) recuperada", fase.run_id)).ok() } else { None };
    match commit {
        Some(sha) => {
            fase.quitar_worktree();
            let rama = fase.rama.clone();
            store.cambiar(objetivo, "fase_recuperada", &mut |obj| {
                if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                    t.rama_fase = Some(rama.clone());
                    t.commit_fase = Some(sha.clone());
                    t.motivo = format!("Resultado recuperado en la rama {rama} a la espera de integración");
                }
                Ok(())
            })?;
            informe.confirmadas.push(fase.run_id.clone());
        }
        None => {
            fase.eliminar_todo(data);
            store.cambiar(objetivo, "fase_perdida", &mut |obj| {
                if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                    t.estado = EstadoTarea::EsperandoAprobacion;
                    t.motivo = "El worktree de la fase se perdió; revise y vuelva a ejecutarla".into();
                }
                Ok(())
            })?;
            informe.eliminadas.push(fase.run_id.clone());
        }
    }
    Ok(())
}
