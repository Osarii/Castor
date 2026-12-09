use super::*;
use crate::evidencia_fase::{script_dev, usa_dependencias};

pub(super) const COMANDO: &str = "bun install --frozen-lockfile --ignore-scripts";

pub(super) fn plan(repo: &Path, commit: &str, automatico: bool) -> Result<Option<Plan>, String> {
    // Lee el árbol aprobado, no archivos locales que puedan diferir del worktree de la fase.
    let arbol = git(repo, &["ls-tree", "-z", commit, "--", "package.json", "bun.lock", "bun.lockb",
        "npm-shrinkwrap.json", "package-lock.json"])?;
    let arbol = String::from_utf8_lossy(&arbol);
    let archivos: HashMap<_, _> = arbol.split_terminator('\0').filter_map(|entrada| {
        let (meta, nombre) = entrada.split_once('\t')?;
        let oid = meta.strip_prefix("100644 blob ").or_else(|| meta.strip_prefix("100755 blob "))?;
        es_sha_git(oid).then_some((nombre, oid))
    }).collect();
    if !automatico && archivos.len() < 2 { return Ok(None); }
    let Some(paquete) = archivos.get("package.json") else { return Ok(None); };
    let bytes = git(repo, &["cat-file", "-s", paquete])?;
    if String::from_utf8_lossy(&bytes).trim().parse::<usize>().unwrap_or(usize::MAX) > 128 * 1024 {
        if automatico { return Err("package.json supera el tamaño permitido para verificar la instalación.".into()); }
        return Ok(None);
    }
    let Ok(paquete) = serde_json::from_slice(&git(repo, &["cat-file", "blob", paquete])?) else {
        if automatico { return Err("package.json no es válido.".into()); }
        return Ok(None);
    };
    if automatico && usa_dependencias(&paquete) && archivos.len() < 2 {
        return Err("Las dependencias requieren un archivo de bloqueo versionado para instalarlas sin scripts.".into());
    }
    let tiene_script = script_dev(&paquete).is_some()
        || paquete.pointer("/scripts/test").and_then(|v| v.as_str()).is_some_and(|s| !s.trim().is_empty());
    Ok(((automatico || tiene_script) && usa_dependencias(&paquete)).then(|| Plan {
        preparacion: vec![COMANDO.into()], limpieza: vec![], red: true, timeout_segundos: timeout_por_defecto(),
    }))
}

fn hash(commit: &str) -> String {
    format!("dependencias-v1:{commit}")
}

fn aprobado(repo: &Path, commit: &str, data: &Path) -> bool {
    ubicacion(repo, data).ok().is_some_and(|(key, path)| {
        aprobaciones(&path).is_ok_and(|map| map.get(key.to_string_lossy().as_ref()) == Some(&hash(commit)))
    })
}

pub fn estado_dependencias(repo: &Path, commit: &str, data: &Path) -> Result<Option<Estado>, String> {
    if leer(repo, commit)?.is_some() { return Ok(None); }
    Ok(plan(repo, commit, false)?.map(|plan| Estado {
        presente: true, aprobado: aprobado(repo, commit, data), hash: Some(hash(commit)),
        preparacion: plan.preparacion, limpieza: plan.limpieza, red: plan.red,
        timeout_segundos: plan.timeout_segundos, commit: commit.into(),
    }))
}

pub fn aprobar_dependencias(repo: &Path, commit: &str, data: &Path) -> Result<(), String> {
    let _guardia = bloquear_escritura();
    if crate::safe_git::head_sha(repo)? != commit || estado_dependencias(repo, commit, data)?.is_none() {
        return Err("La versión del proyecto cambió. Revisa el comando antes de aprobarlo.".into());
    }
    let (key, path) = ubicacion(repo, data)?;
    let mut map = aprobaciones(&path)?;
    map.insert(key.to_string_lossy().into_owned(), hash(commit));
    guardar(&path, &map)
}

pub(super) fn plan_si_aprobado(repo: &Path, commit: &str, data: Option<&Path>) -> Result<Option<Plan>, String> {
    if !data.is_some_and(|data| aprobado(repo, commit, data)) { return Ok(None); }
    plan(repo, commit, false)
}
