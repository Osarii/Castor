//! Conserva el worktree parcial y lo entrega al siguiente intento autorizado.
use std::{fs, path::{Path, PathBuf}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::{
    evidence::SnapshotAuditoria,
    fases_git::{listar_fases, FaseWorktree},
    mission::ManifiestoMision,
    mission_orchestration::PlanSupervisor,
    objetivos::CheckpointTarea,
};

#[derive(Serialize, Deserialize)]
pub(crate) struct Candidato {
    pub pruebas: ContinuacionPruebas,
    snapshot: SnapshotAuditoria,
    archivos: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub(crate) struct ContinuacionPruebas {
    pub ciclo: u32,
    pub plan: PlanSupervisor,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archivos_instalacion: Vec<String>,
}

fn ruta_meta(data: &Path, run: &str) -> PathBuf {
    data.join("fases-meta").join(format!("{run}.json"))
}

fn leer_meta(ruta: &Path) -> Result<Value, String> {
    serde_json::from_slice(&fs::read(ruta).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn escribir_meta(ruta: &Path, meta: &Value) -> Result<(), String> {
    let tmp = ruta.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(meta).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(tmp, ruta).map_err(|e| e.to_string())
}

fn candidato(meta: &Value) -> Result<Option<Candidato>, String> {
    meta.get("candidato").map(|v| serde_json::from_value(v.clone()).map_err(|e| e.to_string())).transpose()
}

impl Candidato {
    fn verificar(&self, fase: &FaseWorktree, m: &ManifiestoMision) -> Result<(), String> {
        let mut m = m.clone();
        m.authorized_files.extend(self.pruebas.archivos_instalacion.clone());
        let (actual, archivos) = capturar(fase, &m)?;
        // Mover el worktree a un nuevo intento cambia su rama.
        let mut anterior = self.snapshot.clone();
        anterior.rama.clone_from(&fase.rama);
        if actual != anterior || archivos != self.archivos {
            return Err("El candidato del checkpoint cambió. Restablezca el contenido original para continuar.".into());
        }
        Ok(())
    }
}

fn capturar(fase: &FaseWorktree, m: &ManifiestoMision) -> Result<(SnapshotAuditoria, Vec<String>), String> {
    let repo = fase.ruta();
    if m.project.base_commit != fase.base_commit {
        return Err("La base del candidato cambió".into());
    }
    let archivos = crate::safe_git::archivos_modificados(repo)?;
    crate::secretos::revisar_archivos(repo, &archivos)?;
    let (snapshot, diffs) = SnapshotAuditoria::capturar(repo, &fase.base_commit, &m.authorized_files)?;
    if snapshot.commit != fase.base_commit || snapshot.rama != fase.rama || diffs.is_empty() {
        return Err("La rama, la base o el contenido del candidato de fase son inválidos".into());
    }
    Ok((snapshot, diffs.into_iter().map(|d| d.path).collect()))
}

// La etapa se guarda junto al metadato del worktree, fuera del alcance de escritura del agente.
pub(crate) fn metadato_mision(m: &ManifiestoMision) -> Result<Option<(PathBuf, FaseWorktree)>, String> {
    let repo = Path::new(&m.project.repo);
    let Some((run, carpeta)) = repo.file_name().and_then(|n| n.to_str()).zip(repo.parent()) else { return Ok(None) };
    if carpeta.file_name().and_then(|n| n.to_str()) != Some("fases-worktrees") || uuid::Uuid::parse_str(run).is_err() {
        return Ok(None);
    }
    let ruta = ruta_meta(carpeta.parent().ok_or("Falta el directorio de datos de la fase")?, run);
    let fase: FaseWorktree = serde_json::from_value(leer_meta(&ruta)?).map_err(|e| e.to_string())?;
    if fase.run_id != run || fase.ruta().canonicalize().ok() != repo.canonicalize().ok() || !repo.is_dir() {
        return Err("El metadato no corresponde al worktree de la fase".into());
    }
    Ok(Some((ruta, fase)))
}

pub(crate) fn cargar(ruta: &Path, fase: &FaseWorktree, m: &ManifiestoMision) -> Result<Option<(ContinuacionPruebas, Vec<String>)>, String> {
    let Some(c) = candidato(&leer_meta(ruta)?)? else { return Ok(None) };
    c.verificar(fase, m)?;
    Ok(Some((c.pruebas, c.archivos)))
}

#[cfg(test)]
pub(crate) fn guardar(ruta: &Path, fase: &FaseWorktree, m: &ManifiestoMision, ciclo: u32, plan: &PlanSupervisor) -> Result<(), String> {
    guardar_con_instalacion(ruta, fase, m, ciclo, plan, vec![])
}

pub(crate) fn guardar_con_instalacion(ruta: &Path, fase: &FaseWorktree, m: &ManifiestoMision, ciclo: u32, plan: &PlanSupervisor, archivos_instalacion: Vec<String>) -> Result<(), String> {
    let mut m = m.clone();
    m.authorized_files.extend(archivos_instalacion.clone());
    let (snapshot, archivos) = capturar(fase, &m)?;
    let mut plan = plan.clone();
    for instruccion in plan.instrucciones_por_agente.values_mut() {
        *instruccion = crate::secretos::redactar(instruccion);
    }
    let mut meta = leer_meta(ruta)?;
    meta["candidato"] = serde_json::to_value(Candidato { pruebas: ContinuacionPruebas { ciclo, plan, archivos_instalacion }, snapshot, archivos })
        .map_err(|e| e.to_string())?;
    escribir_meta(ruta, &meta)
}

pub(crate) fn checkpoint(data: &Path, fase: &FaseWorktree) -> Result<Option<CheckpointTarea>, String> {
    Ok(candidato(&leer_meta(&ruta_meta(data, &fase.run_id))?)?.map(|c| CheckpointTarea {
        run_id: fase.run_id.clone(),
        archivos_tocados: c.archivos,
        base_commit: fase.base_commit.clone(),
        base_rama: Some(format!("refs/heads/{}", fase.rama)),
    }))
}

pub fn retomar(data: &Path, m: &ManifiestoMision, checkpoint: &CheckpointTarea, run: &str) -> Result<FaseWorktree, String> {
    uuid::Uuid::parse_str(&checkpoint.run_id).map_err(|e| e.to_string())?;
    uuid::Uuid::parse_str(run).map_err(|e| e.to_string())?;
    let anterior = listar_fases(data).into_iter().find(|f| f.run_id == checkpoint.run_id)
        .ok_or("Falta el worktree registrado en el checkpoint")?;
    let repo = Path::new(&m.project.repo);
    let repo_real = repo.canonicalize().map_err(|e| e.to_string())?;
    if Path::new(&anterior.repo).canonicalize().map_err(|e| e.to_string())? != repo_real
        || anterior.base_commit != checkpoint.base_commit
        || anterior.base_commit != m.project.base_commit
        || anterior.rama != crate::fases_git::nombre_rama(&checkpoint.run_id) {
        return Err("El checkpoint pertenece a otro repositorio o base".into());
    }
    let vieja = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{}", checkpoint.run_id))?;
    if anterior.ruta() != vieja || !vieja.is_dir() {
        return Err("Falta el worktree registrado en el checkpoint o su ruta cambió".into());
    }
    let meta_anterior = leer_meta(&ruta_meta(data, &checkpoint.run_id))?;
    if let Some(c) = candidato(&meta_anterior)? { c.verificar(&anterior, m)?; }
    let nueva = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{run}"))?;
    crate::safe_git::git_seguro(repo, &["worktree", "move", &anterior.ruta, &nueva.to_string_lossy()])?;
    let rama = crate::fases_git::nombre_rama(run);
    if let Err(e) = crate::safe_git::git_seguro(&nueva, &["branch", "-m", &rama]) {
        let revertir = crate::safe_git::git_seguro(repo, &["worktree", "move", &nueva.to_string_lossy(), &anterior.ruta]);
        return Err(format!("No se pudo retomar la rama: {e}; reversión: {revertir:?}"));
    }
    let fase = FaseWorktree { run_id: run.into(), ruta: nueva.to_string_lossy().into_owned(),
        rama, pid: Some(std::process::id()), ..anterior.clone() };
    let mut meta = serde_json::to_value(&fase).map_err(|e| e.to_string())?;
    if let Some(c) = meta_anterior.get("candidato") { meta["candidato"] = c.clone(); }
    let guardar = escribir_meta(&ruta_meta(data, run), &meta);
    if let Err(e) = guardar {
        let rama = crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &anterior.rama]);
        let revertir = crate::safe_git::git_seguro(repo, &["worktree", "move", &fase.ruta, &anterior.ruta]);
        return Err(format!("No se pudo guardar el checkpoint retomado: {e}; rama: {rama:?}; reversión: {revertir:?}"));
    }
    anterior.olvidar(data);
    Ok(fase)
}

/// Si no se logró despachar, devuelve el parcial al checkpoint que aún guarda la tarea.
pub fn devolver(data: &Path, fase: &FaseWorktree, checkpoint: Option<&CheckpointTarea>) -> Result<(), String> {
    let Some(c) = checkpoint else { fase.eliminar_todo(data); return Ok(()) };
    let ruta = data.join("fases-worktrees").join(&c.run_id);
    let rama = crate::fases_git::nombre_rama(&c.run_id);
    crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &rama])?;
    let anterior = FaseWorktree { run_id: c.run_id.clone(), ruta: ruta.to_string_lossy().into_owned(), rama, ..fase.clone() };
    crate::safe_git::git_seguro(Path::new(&fase.repo), &["worktree", "move", &fase.ruta, &anterior.ruta])?;
    let mut meta = serde_json::to_value(&anterior).map_err(|e| e.to_string())?;
    if let Some(c) = leer_meta(&ruta_meta(data, &fase.run_id))?.get("candidato") {
        meta["candidato"] = c.clone();
    }
    escribir_meta(&ruta_meta(data, &anterior.run_id), &meta)?;
    fase.olvidar(data);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoint_con_instalacion_retoma_el_lock_y_rechaza_ediciones_y_archivos_ajenos() {
    if crate::dependencias_stack::probar_compatibilidad() { return; }
        let tmp = std::env::temp_dir().join(format!("checkpoint-lock-{}", uuid::Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&tmp.join("repo")).unwrap();
        let tmp = tmp.canonicalize().unwrap();
        let repo = tmp.join("repo");
        let data = tmp.join("data");
        let run = uuid::Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        let mut m: ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p","repo":fase.ruta,"base_commit":base},
            "objective":"app", "assignments":[], "authorized_files":["package.json"]
        })).unwrap();
        fs::write(fase.ruta().join("package.json"), "{}").unwrap();
        fs::write(fase.ruta().join("bun.lock"), "generado").unwrap();
        let meta = ruta_meta(&data, &run);
        let plan = PlanSupervisor { instrucciones_por_agente: Default::default() };
        assert!(guardar(&meta, &fase, &m, 0, &plan).is_err());
        guardar_con_instalacion(&meta, &fase, &m, 0, &plan, vec!["bun.lock".into()]).unwrap();
        let c = checkpoint(&data, &fase).unwrap().unwrap();
        m.project.repo = repo.to_string_lossy().into_owned();
        let nueva = retomar(&data, &m, &c, &uuid::Uuid::new_v4().to_string()).unwrap();
        let meta = ruta_meta(&data, &nueva.run_id);
        let (etapa, archivos) = cargar(&meta, &nueva, &m).unwrap().unwrap();
        assert_eq!(etapa.archivos_instalacion, ["bun.lock"]);
        assert!(archivos.contains(&"bun.lock".into()));
        fs::write(nueva.ruta().join("bun.lock"), "editado").unwrap();
        assert!(cargar(&meta, &nueva, &m).is_err());
        fs::write(nueva.ruta().join("bun.lock"), "generado").unwrap();
        fs::write(nueva.ruta().join("ajeno.txt"), "ajeno").unwrap();
        assert!(cargar(&meta, &nueva, &m).err().unwrap().contains("ajeno.txt"));
        nueva.eliminar_todo(&data);
        fs::remove_dir_all(tmp).unwrap();
    }
    #[test]
    fn despacho_fallido_devuelve_el_worktree_sin_perder_el_parcial() {
        let data = std::env::temp_dir().join(format!("fase-silencio-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let run = uuid::Uuid::new_v4().to_string();
        let anterior = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        std::fs::write(anterior.ruta().join("parcial.txt"), "sin perder").unwrap();
        let mut m: ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p","repo":repo,"base_commit":base},
            "objective":"prueba", "assignments":[], "authorized_files":["parcial.txt"]
        })).unwrap();
        let c = CheckpointTarea { run_id: run.clone(), base_commit: base, base_rama: None, archivos_tocados: vec!["parcial.txt".into()] };
        let nuevo = uuid::Uuid::new_v4().to_string();
        m.project.base_commit = "0".repeat(40);
        assert!(retomar(&data, &m, &c, &nuevo).unwrap_err().contains("otro repositorio o base"));
        assert!(anterior.ruta().join("parcial.txt").is_file());
        m.project.base_commit.clone_from(&c.base_commit);
        let fase = retomar(&data, &m, &c, &nuevo).unwrap();
        assert_eq!(crate::safe_git::git_seguro(fase.ruta(), &["branch", "--show-current"]).unwrap(), crate::fases_git::nombre_rama(&nuevo));
        devolver(&data, &fase, Some(&c)).unwrap();
        assert_eq!(std::fs::read_to_string(anterior.ruta().join("parcial.txt")).unwrap(), "sin perder");
        assert_eq!(listar_fases(&data)[0].run_id, run);
        assert!(!fase.ruta().exists());
        anterior.eliminar_todo(&data);
        std::fs::remove_dir_all(data).unwrap();
    }
}
