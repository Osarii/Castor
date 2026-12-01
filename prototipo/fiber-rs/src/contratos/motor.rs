//! Adaptadores del motor; los módulos vacíos no añaden instrucciones ni acceso a disco.
use super::*;
use crate::{mission::ManifiestoMision, mission_orchestration::ResultadoMisionS0};
use std::cell::RefCell;

/// Contexto de ejecución por hilo (no altera el contrato fijo de `Tarea` ni `Modulo`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ContextoModulo {
    pub proyecto_id: Option<String>,
    pub datos_dir: Option<PathBuf>,
}

thread_local! {
    static CONTEXTO_ACTUAL: RefCell<Option<ContextoModulo>> = const { RefCell::new(None) };
}

pub fn contexto_actual() -> Option<ContextoModulo> {
    CONTEXTO_ACTUAL.with(|celda| celda.borrow().clone())
}

pub fn con_contexto<R>(ctx: Option<ContextoModulo>, f: impl FnOnce() -> R) -> R {
    struct Restaura(Option<ContextoModulo>);
    impl Drop for Restaura {
        fn drop(&mut self) {
            CONTEXTO_ACTUAL.with(|celda| {
                *celda.borrow_mut() = self.0.take();
            });
        }
    }
    let previo = CONTEXTO_ACTUAL.with(|celda| std::mem::replace(&mut *celda.borrow_mut(), ctx));
    let _guard = Restaura(previo);
    f()
}

pub fn tarea(m: &ManifiestoMision, copia: &std::path::Path, id: &str, archivos: Vec<String>) -> Tarea {
    Tarea { repo: PathBuf::from(&m.project.repo), copia: copia.into(), base_commit: m.project.base_commit.clone(),
        tarea_id: id.into(), objetivo: m.objective.clone(), archivos }
}

pub fn terminar(t: &Tarea, res: &mut ResultadoMisionS0) {
    let registro = modulos();
    let mut hallazgos = registro.comprobar(t);
    let r = ResultadoTarea { tarea_id: t.tarea_id.clone(), paso: res.status == "VERIFIED" && veredicto(&hallazgos) == Nivel::Bien,
        resumen: res.error.clone().unwrap_or_else(|| res.reason.clone()), hallazgos: hallazgos.clone() };
    hallazgos.extend(registro.al_terminar(t, &r));
    if let Err(e) = exigir_bien(&hallazgos) {
        res.status = "BLOCKED".into();
        res.reason = "MODULOS_REVISION".into();
        res.error = Some(match res.error.take() { Some(previo) => format!("{previo}; {e}"), None => e });
    }
}

/// Recomprueba el candidato exacto antes del merge, nunca el árbol de la persona.
pub fn comprobar_integracion(t: Tarea, commit: &str) -> Result<(), String> {
    exigir_bien(&hallazgos_integracion(t, commit)?)
}

/// La pantalla humana usa exactamente la misma comprobación que la compuerta.
pub fn hallazgos_integracion(mut t: Tarea, commit: &str) -> Result<Vec<Hallazgo>, String> {
    use crate::safe_git::{es_sha_git, git_seguro, git_seguro_crudo};
    if !es_sha_git(&t.base_commit) || !es_sha_git(commit) { return Err("MODULOS_BASE: SHA inválido".into()); }
    let rutas = git_seguro_crudo(&t.repo, &["diff", "--no-renames", "--name-only", "-z", &t.base_commit, commit, "--"])?;
    t.archivos = rutas.split_terminator('\0').map(str::to_owned).collect();
    if t.archivos.iter().any(|p| es_reservado(p)) { return Err("MODULOS_RESERVADO: .quimera/ nunca se integra".into()); }
    // Las áreas vacías no necesitan materializar otra copia del candidato.
    if !crate::cerebro::comprobaciones_activas(&t.repo) && !crate::apps::ACTIVO && !crate::biblioteca::comprobaciones_activas() { return Ok(vec![]); }
    let copia = std::env::temp_dir().join(format!("quimera-comprobar-{}", uuid::Uuid::new_v4()));
    git_seguro(&t.repo, &["worktree", "add", "--detach", copia.to_str().ok_or("MODULOS_RUTA: ruta inválida")?, commit])?;
    struct Copia { repo: PathBuf, ruta: PathBuf }
    impl Drop for Copia {
        fn drop(&mut self) {
            let _ = crate::safe_git::git_seguro(&self.repo, &["worktree", "remove", "--force", &self.ruta.to_string_lossy()]);
        }
    }
    let copia = Copia { repo: t.repo.clone(), ruta: copia };
    t.copia = copia.ruta.clone();
    Ok(modulos().comprobar(&t))
}

pub fn areas_sin_comprobacion() -> Vec<String> {
    let mut areas = vec![];
    if !crate::apps::ACTIVO { areas.push("Apps: no se ejecutó; módulo todavía sin comprobaciones.".into()); }
    if !crate::biblioteca::ACTIVO { areas.push("Biblioteca: no se ejecutó; módulo todavía sin comprobaciones.".into()); }
    areas
}
