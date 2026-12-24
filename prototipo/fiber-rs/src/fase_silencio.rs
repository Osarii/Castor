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
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(ruta, &serde_json::to_vec(meta).map_err(|e| e.to_string())?)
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
    let meta = leer_meta(&ruta_meta(data, &fase.run_id))?;
    if let Some(parches) = meta.get("parches") {
        let diffs: Vec<crate::evidence::DiffArchivo> = serde_json::from_value(parches.clone()).map_err(|e| e.to_string())?;
        return Ok(Some(CheckpointTarea { run_id: fase.run_id.clone(), archivos_tocados: diffs.into_iter().map(|d| d.path).collect(),
            base_commit: fase.base_commit.clone(), base_rama: Some(format!("refs/heads/{}", fase.rama)) }));
    }
    Ok(candidato(&leer_meta(&ruta_meta(data, &fase.run_id))?)?.map(|c| CheckpointTarea {
        run_id: fase.run_id.clone(),
        archivos_tocados: c.archivos,
        base_commit: fase.base_commit.clone(),
        base_rama: Some(format!("refs/heads/{}", fase.rama)),
    }))
}

#[cfg(test)]
pub(crate) fn conservar(data: &Path, fase: &FaseWorktree, desde_pruebas: bool) -> Result<Option<CheckpointTarea>, String> {
    conservar_en_alcance(data, fase, desde_pruebas, &["**".into()])
}

/// Guarda el trabajo de la fase, sin lo que generó una herramienta fuera del `alcance`.
pub(crate) fn conservar_en_alcance(data: &Path, fase: &FaseWorktree, desde_pruebas: bool, alcance: &[String]) -> Result<Option<CheckpointTarea>, String> {
    let archivos = crate::generados::modificados(fase.ruta(), alcance)?;
    if !crate::objetivo_resultado::ruta_resultado(data, &fase.run_id).is_ok_and(|ruta| ruta.is_file()) {
        crate::relevo_fase::guardar_cierre(data, &fase.run_id, fase.ruta(), &archivos, Some("INTENTO_INTERRUMPIDO"));
    }
    crate::secretos::revisar_archivos(fase.ruta(), &archivos)?;
    let diffs = crate::evidence::diff_checkpoint(fase.ruta(), &fase.base_commit, &archivos)?;
    if diffs.is_empty() { return Ok(None); }
    if diffs.iter().any(|d| d.truncated || d.resumen || d.patch.is_empty()) {
        return Err("No se puede guardar el candidato completo; se conserva la copia de trabajo".into());
    }
    let ruta = ruta_meta(data, &fase.run_id);
    let mut meta = leer_meta(&ruta)?;
    if let Some(c) = candidato(&meta)? { meta["archivos_instalacion"] = serde_json::json!(c.pruebas.archivos_instalacion); }
    let candidato_vigente = candidato(&meta)?.is_some_and(|c| {
        let mut anterior = c.snapshot;
        anterior.rama.clone_from(&fase.rama);
        SnapshotAuditoria::capturar(fase.ruta(), &fase.base_commit, &archivos)
            .is_ok_and(|(actual, _)| actual == anterior)
    });
    if !desde_pruebas || !candidato_vigente { meta.as_object_mut().ok_or("Metadato de fase inválido")?.remove("candidato"); }
    meta["parches"] = serde_json::to_value(diffs).map_err(|e| e.to_string())?;
    escribir_meta(&ruta, &meta)?;
    checkpoint(data, fase)
}

/// Primero salva el disco; si la copia desapareció, usa metadatos o evidencia completa.
pub(crate) fn recuperar(data: &Path, m: &ManifiestoMision, run: &str) -> Result<Option<CheckpointTarea>, String> {
    if crate::objetivo_resultado::leer_evidencia(data, run).ok().flatten().is_some_and(|ev| ev.status == "VERIFIED") {
        return Ok(None);
    }
    if let Some(fase) = listar_fases(data).into_iter().find(|f| f.run_id == run) {
        if fase.ruta().is_dir() { return conservar_en_alcance(data, &fase, false, &m.authorized_files); }
        if let Some(c) = checkpoint(data, &fase)? { return Ok(Some(c)); }
    }
    let c = desde_resultado(data, m, run)?;
    if c.is_none() && crate::objetivo_resultado::leer_evidencia(data, run)?.is_some_and(|ev| ev.changed_files.iter().any(|p| !crate::generados::sin_autorizar(p, &m.authorized_files))) {
        return Err("No se pudo recuperar el trabajo guardado: faltan parches completos. Conserva el respaldo o elige «Empezar de cero».".into());
    }
    Ok(c)
}

pub(crate) fn desde_resultado(data: &Path, m: &ManifiestoMision, run: &str) -> Result<Option<CheckpointTarea>, String> {
    let Some(mut ev) = crate::objetivo_resultado::leer_evidencia(data, run)? else { return Ok(None) };
    let alcance = ev.alcance_con_instalacion(&m.authorized_files);
    ev.changed_files.retain(|p| !crate::generados::sin_autorizar(p, &alcance));
    ev.file_diffs.retain(|d| !crate::generados::sin_autorizar(&d.path, &alcance));
    if ev.project_id != m.project.id || ev.objective != m.objective {
        return Err("El resultado guardado pertenece a otro proyecto u objetivo".into());
    }
    if ev.extra.pointer("/audit_snapshot/base").and_then(Value::as_str).is_some_and(|base| base != m.project.base_commit) {
        return Err("La base del resultado guardado no coincide con la fase".into());
    }
    if ev.file_diffs.is_empty() || ev.file_diffs.iter().any(|d| d.truncated || d.resumen || d.patch.is_empty()) { return Ok(None); }
    if ev.changed_files.iter().filter(|p| !crate::evidence::es_basura_del_sistema(p))
        .any(|p| !ev.file_diffs.iter().any(|d| &d.path == p)) { return Ok(None); }
    Ok(Some(CheckpointTarea { run_id: run.into(), base_commit: m.project.base_commit.clone(), base_rama: None,
        archivos_tocados: ev.file_diffs.into_iter().map(|d| d.path).collect() }))
}

fn reconstruir(data: &Path, m: &ManifiestoMision, c: &CheckpointTarea, run: &str, meta: Option<&Value>) -> Result<FaseWorktree, String> {
    if c.base_commit != m.project.base_commit { return Err("La base del punto de control cambió".into()); }
    let mut m = m.clone();
    let mut diffs: Vec<crate::evidence::DiffArchivo> = if let Some(p) = meta.and_then(|v| v.get("parches")) {
        if let Some(rutas) = meta.and_then(|v| v.get("archivos_instalacion")) {
            m.authorized_files.extend(serde_json::from_value::<Vec<String>>(rutas.clone()).map_err(|e| e.to_string())?);
        }
        serde_json::from_value(p.clone()).map_err(|e| e.to_string())?
    } else {
        desde_resultado(data, &m, &c.run_id)?.ok_or("Falta un candidato completo para reconstruir")?;
        let ev = crate::objetivo_resultado::leer_evidencia(data, &c.run_id)?.ok_or("Falta el resultado")?;
        m.authorized_files = ev.alcance_con_instalacion(&m.authorized_files);
        ev.file_diffs
    };
    // Los puntos de control anteriores incluían lo que generan las herramientas.
    diffs.retain(|d| !crate::generados::sin_autorizar(&d.path, &m.authorized_files));
    let tocados: Vec<_> = c.archivos_tocados.iter()
        .filter(|a| !crate::generados::sin_autorizar(a, &m.authorized_files)).collect();
    if diffs.is_empty() || diffs.iter().any(|d| d.truncated || d.resumen || d.patch.is_empty()
        || !c.archivos_tocados.contains(&d.path) || crate::evidence::es_basura_del_sistema(&d.path)) {
        return Err("Los parches del candidato no están completos".into());
    }
    let fase = FaseWorktree::crear(data, Path::new(&m.project.repo), run, &c.base_commit)?;
    let restaurar = || -> Result<(), String> {
        let parche = data.join("fases-meta").join(format!("{run}.patch"));
        fs::write(&parche, diffs.iter().map(|d| d.patch.as_str()).collect::<String>()).map_err(|e| e.to_string())?;
        let aplicado = crate::safe_git::git_seguro(fase.ruta(), &["apply", "--index", "--", &parche.to_string_lossy()]);
        let _ = fs::remove_file(parche);
        aplicado?;
        let (_, archivos) = capturar(&fase, &m)?;
        if archivos.iter().any(|a| !c.archivos_tocados.contains(a)) || tocados.iter().any(|a| !archivos.contains(a)) {
            return Err("Los archivos reconstruidos no coinciden con el punto de control".into());
        }
        let ruta = ruta_meta(data, run);
        let mut nueva_meta = leer_meta(&ruta)?;
        nueva_meta["parches"] = serde_json::to_value(&diffs).map_err(|e| e.to_string())?;
        if let Some(anterior) = meta {
            for clave in ["candidato", "archivos_instalacion"] {
                if let Some(valor) = anterior.get(clave) { nueva_meta[clave] = valor.clone(); }
            }
        }
        escribir_meta(&ruta, &nueva_meta)?;
        Ok(())
    };
    if let Err(e) = restaurar() { fase.eliminar_todo(data); return Err(e); }
    Ok(fase)
}

pub fn retomar(data: &Path, m: &ManifiestoMision, checkpoint: &CheckpointTarea, run: &str) -> Result<FaseWorktree, String> {
    uuid::Uuid::parse_str(&checkpoint.run_id).map_err(|e| e.to_string())?;
    uuid::Uuid::parse_str(run).map_err(|e| e.to_string())?;
    let atrasada = exigir_base_vigente(Path::new(&m.project.repo), &checkpoint.base_commit)?;
    let fase = retomar_sobre_su_base(data, m, checkpoint, run)?;
    if atrasada {
        let ruta = ruta_meta(data, run);
        let guardado = leer_meta(&ruta).and_then(|mut meta| {
            meta["retomada"] = true.into();
            escribir_meta(&ruta, &meta)
        });
        if let Err(e) = guardado {
            let devuelta = devolver(data, &fase, Some(checkpoint));
            return Err(format!("No se pudo guardar el checkpoint retomado: {e}; reversión: {devuelta:?}"));
        }
    }
    Ok(fase)
}

/// La fase sigue sobre su base original y la integración une lo que avanzó mientras tanto.
/// Devuelve si el proyecto ya va por delante de esa base.
pub(crate) fn exigir_base_vigente(repo: &Path, base: &str) -> Result<bool, String> {
    let actual = crate::safe_git::head_sha(repo)?;
    if actual == base { return Ok(false); }
    match crate::safe_git::es_ancestro(repo, base, &actual) {
        Ok(true) => Ok(true),
        Ok(false) => Err("La base cambió: la rama actual del proyecto ya no contiene el commit desde el que partió la fase (otra rama o historia reescrita). El trabajo sigue guardado; vuelve a la rama original para continuar o elige «Empezar de cero» para usar la base actual.".into()),
        Err(e) => Err(format!("La base cambió y no se pudo comprobar si el proyecto conserva el commit desde el que partió la fase: {e}. El trabajo sigue guardado; elige «Empezar de cero» para usar la base actual.")),
    }
}

/// `true` si la corrida continuó trabajo guardado con el proyecto ya por delante de su base.
pub(crate) fn retomada_con_base_atrasada(data: &Path, run: &str) -> bool {
    uuid::Uuid::parse_str(run).is_ok() && leer_meta(&ruta_meta(data, run)).is_ok_and(|meta| meta["retomada"] == true)
}

fn retomar_sobre_su_base(data: &Path, m: &ManifiestoMision, checkpoint: &CheckpointTarea, run: &str) -> Result<FaseWorktree, String> {
    let anterior = listar_fases(data).into_iter().find(|f| f.run_id == checkpoint.run_id);
    let Some(anterior) = anterior else { return reconstruir(data, m, checkpoint, run, None) };
    let repo = Path::new(&m.project.repo);
    let repo_real = repo.canonicalize().map_err(|e| e.to_string())?;
    if Path::new(&anterior.repo).canonicalize().map_err(|e| e.to_string())? != repo_real
        || anterior.base_commit != checkpoint.base_commit
        || anterior.base_commit != m.project.base_commit
        || anterior.rama != crate::fases_git::nombre_rama(&checkpoint.run_id) {
        return Err("El checkpoint pertenece a otro repositorio o base".into());
    }
    let vieja = crate::scope_audit::ruta_segura(data, &format!("fases-worktrees/{}", checkpoint.run_id))?;
    if anterior.ruta() == vieja && !vieja.exists() {
        return reconstruir(data, m, checkpoint, run, Some(&leer_meta(&ruta_meta(data, &checkpoint.run_id))?));
    }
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
    for clave in ["parches", "archivos_instalacion"] {
        if let Some(valor) = meta_anterior.get(clave) { meta[clave] = valor.clone(); }
    }
    let guardar = escribir_meta(&ruta_meta(data, run), &meta);
    if let Err(e) = guardar {
        let rama = crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &anterior.rama]);
        let revertir = crate::safe_git::git_seguro(repo, &["worktree", "move", &fase.ruta, &anterior.ruta]);
        return Err(format!("No se pudo guardar el checkpoint retomado: {e}; rama: {rama:?}; reversión: {revertir:?}"));
    }
    anterior.olvidar(data);
    Ok(fase)
}

/// Una ampliación no puede legitimar cambios que el intento anterior no tenía autorizados.
pub(crate) fn verificar_cambio_alcance(data: &Path, fase: &FaseWorktree, anterior: &ManifiestoMision, nueva: &ManifiestoMision) -> Result<(), String> {
    let meta = leer_meta(&ruta_meta(data, &fase.run_id))?;
    let instalacion = if let Some(c) = candidato(&meta)? {
        c.pruebas.archivos_instalacion
    } else {
        meta.get("archivos_instalacion").cloned().map(serde_json::from_value).transpose()
            .map_err(|e| e.to_string())?.unwrap_or_default()
    };
    for m in [anterior, nueva] {
        let mut alcance = m.authorized_files.clone();
        alcance.extend(instalacion.iter().cloned());
        let (snapshot, _) = SnapshotAuditoria::capturar(fase.ruta(), &fase.base_commit, &alcance)?;
        if snapshot.commit != fase.base_commit || snapshot.rama != fase.rama {
            return Err("La rama o la base del checkpoint cambió".into());
        }
    }
    Ok(())
}

/// Si no se logró despachar, devuelve el parcial al checkpoint que aún guarda la tarea.
pub fn devolver(data: &Path, fase: &FaseWorktree, checkpoint: Option<&CheckpointTarea>) -> Result<(), String> {
    let Some(c) = checkpoint else { fase.eliminar_todo(data); return Ok(()) };
    let ruta = data.join("fases-worktrees").join(&c.run_id);
    if !ruta.exists() && (leer_meta(&ruta_meta(data, &c.run_id)).ok().is_some_and(|m| m.get("parches").is_some())
        || crate::objetivo_resultado::leer_evidencia(data, &c.run_id)?.is_some_and(|e| !e.file_diffs.is_empty())) {
        fase.eliminar_todo(data);
        return Ok(());
    }
    let rama = crate::fases_git::nombre_rama(&c.run_id);
    crate::safe_git::git_seguro(fase.ruta(), &["branch", "-m", &rama])?;
    let anterior = FaseWorktree { run_id: c.run_id.clone(), ruta: ruta.to_string_lossy().into_owned(), rama, ..fase.clone() };
    crate::safe_git::git_seguro(Path::new(&fase.repo), &["worktree", "move", &fase.ruta, &anterior.ruta])?;
    let mut meta = serde_json::to_value(&anterior).map_err(|e| e.to_string())?;
    let actual = leer_meta(&ruta_meta(data, &fase.run_id))?;
    for clave in ["candidato", "parches", "archivos_instalacion"] {
        if let Some(valor) = actual.get(clave) { meta[clave] = valor.clone(); }
    }
    escribir_meta(&ruta_meta(data, &anterior.run_id), &meta)?;
    fase.olvidar(data);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancelacion_guarda_parches_y_reconstruye_tambien_desde_resultados() {
        let data = std::env::temp_dir().join(format!("cancelada-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        fs::write(repo.join("existente.txt"), "original\n").unwrap();
        crate::safe_git::git_seguro(&repo, &["add", "."]).unwrap();
        crate::safe_git::git_seguro(&repo, &["-c", "user.name=Test", "-c", "user.email=test@local", "commit", "-m", "base"]).unwrap();
        let base = crate::safe_git::head_sha(&repo).unwrap_or(base);
        let run = uuid::Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        fs::write(fase.ruta().join("existente.txt"), "editado\n").unwrap();
        fs::write(fase.ruta().join("nuevo.txt"), "sin perder\n").unwrap();
        let binario = [0, 255, 0, 128, 1, 2, 3];
        fs::write(fase.ruta().join("imagen.bin"), binario).unwrap();
        let m: ManifiestoMision = serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p","repo":repo,"base_commit":base},
            "objective":"recuperar", "assignments":[], "authorized_files":["existente.txt", "nuevo.txt", "imagen.bin"]
        })).unwrap();
        let c = conservar(&data, &fase, false).unwrap().unwrap();
        assert!(ruta_meta(&data, &run).is_file());
        let diffs = crate::evidence::diff_checkpoint(fase.ruta(), &base, &c.archivos_tocados).unwrap();
        fase.quitar_worktree();
        let nueva = retomar(&data, &m, &c, &uuid::Uuid::new_v4().to_string()).unwrap();
        assert_eq!(fs::read_to_string(nueva.ruta().join("nuevo.txt")).unwrap(), "sin perder\n");
        assert_eq!(fs::read_to_string(nueva.ruta().join("existente.txt")).unwrap(), "editado\n");
        assert_eq!(fs::read(nueva.ruta().join("imagen.bin")).unwrap(), binario);
        nueva.eliminar_todo(&data);
        fase.eliminar_todo(&data);
        let ev: crate::evidence::EvidenciaCorrida = serde_json::from_value(serde_json::json!({
            "run_id":run,"project_id":"p","objective":"recuperar","mode":"mission","status":"CANCELLED",
            "changed_files":["existente.txt","nuevo.txt","imagen.bin"],"provider_invocations":0,"receipts":[],"extra":{},"file_diffs":diffs
        })).unwrap();
        crate::objetivo_resultado::guardar_resultado(&data, &ev).unwrap();
        let c = desde_resultado(&data, &m, &run).unwrap().unwrap();
        let reconstruida = retomar(&data, &m, &c, &uuid::Uuid::new_v4().to_string()).unwrap();
        assert_eq!(fs::read_to_string(reconstruida.ruta().join("nuevo.txt")).unwrap(), "sin perder\n");
        assert_eq!(fs::read_to_string(reconstruida.ruta().join("existente.txt")).unwrap(), "editado\n");
        assert_eq!(fs::read(reconstruida.ruta().join("imagen.bin")).unwrap(), binario);
        reconstruida.eliminar_todo(&data);
        let mut incompleto = ev.clone();
        incompleto.file_diffs[0].truncated = true;
        crate::objetivo_resultado::guardar_resultado(&data, &incompleto).unwrap();
        assert!(desde_resultado(&data, &m, &run).unwrap().is_none());
        assert!(retomar(&data, &m, &c, &uuid::Uuid::new_v4().to_string()).is_err());
        assert_eq!(fs::read_to_string(repo.join("existente.txt")).unwrap(), "original\n");
        fs::remove_dir_all(data).unwrap();
    }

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
