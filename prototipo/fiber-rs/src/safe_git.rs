//! Operaciones Git seguras con entorno limpio (port de `src/safe-git.mjs`).

use std::path::Path;
use std::process::Command;

/// Comando local: la configuración del repositorio no puede ejecutar monitores, hooks ni transportes.
pub fn comando_git_local(cwd: &Path) -> Command {
    let mut cmd = Command::new("git");
    crate::proceso::ocultar_ventana(&mut cmd);
    cmd.current_dir(cwd).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("HOME", std::env::var_os("HOME").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" })
        .env("GIT_TERMINAL_PROMPT", "0")
        .args(["-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null",
            "-c", "core.sshCommand=false", "-c", "protocol.ext.allow=never"]);
    #[cfg(windows)]
    for clave in ["SystemRoot", "WINDIR", "TEMP", "TMP"] {
        if let Some(valor) = std::env::var_os(clave) { cmd.env(clave, valor); }
    }
    cmd
}

/// Texto de una ruta que Git entiende. En Windows quita el prefijo `\\?\` que agrega `canonicalize`.
pub fn ruta_para_git(ruta: &str) -> &str {
    if !cfg!(windows) { return ruta; }
    ruta.strip_prefix(r"\\?\").filter(|r| r.as_bytes().get(1) == Some(&b':')).unwrap_or(ruta)
}

/// Compara una ruta con la que Git imprimió: en Windows Git usa `/` y nunca el prefijo largo.
pub(crate) fn es_ruta_de_git(ruta: &Path, impresa: &str) -> bool {
    let ruta = ruta.to_string_lossy();
    if cfg!(windows) { ruta_para_git(&ruta).replace('\\', "/").eq_ignore_ascii_case(impresa) } else { ruta == impresa }
}

/// Ejecuta una operación de red con entorno controlado y límite de tiempo.
pub fn git_red(cwd: &Path, args: &[&str], permitir_file: bool, helper: Option<&str>) -> Result<String, String> {
    use std::process::Stdio;
    let mut cmd = Command::new("git");
    crate::proceso::ocultar_ventana(&mut cmd);
    cmd.current_dir(cwd).env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("USER", std::env::var("USER").unwrap_or_default())
        .env("LOGNAME", std::env::var("LOGNAME").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_SSH_COMMAND", "ssh -o BatchMode=yes")
        .env("GIT_ALLOW_PROTOCOL", if permitir_file { "https:ssh:file" } else { "https:ssh" })
        .args(["-c", "core.hooksPath=/dev/null", "-c", "core.fsmonitor=false", "-c", "push.gpgSign=false", "-c", "push.followTags=false", "-c", "push.recurseSubmodules=no", "-c", "push.pushOption="]);
    // Agente SSH y, para el credential helper, la carpeta de configuración de `gh` del usuario.
    for clave in ["SSH_AUTH_SOCK", "GH_CONFIG_DIR", "XDG_CONFIG_HOME"] {
        if let Some(valor) = std::env::var_os(clave) { cmd.env(clave, valor); }
    }
    if let Some(helper) = helper {
        cmd.args(["-c", "credential.helper=", "-c", helper]);
    }
    cmd.args(args).stdin(Stdio::null());
    let (ok, stdout, stderr) = ejecutar_limitado(&mut cmd, "Git")?;
    if !ok { return Err(format!("Git falló: {}", crate::entrega_pr::sanear_error(&stderr))); }
    Ok(stdout)
}

/// Lee la salida en memoria, sin bloquear por buffers llenos ni guardar posibles credenciales en disco.
pub fn ejecutar_limitado(cmd: &mut Command, nombre: &str) -> Result<(bool, String, String), String> {
    let salida = crate::proceso::ejecutar(cmd, 1024 * 1024, Some(std::time::Duration::from_secs(120)))
        .map_err(|e| format!("No se pudo ejecutar {nombre}: {e}"))?;
    Ok((salida.status.success(), String::from_utf8_lossy(&salida.stdout).into_owned(),
        String::from_utf8_lossy(&salida.stderr).into_owned()))
}

/// Ejecuta `git` en `cwd` con un entorno mínimo controlado, sin heredar variables peligrosas.
pub fn git_seguro(cwd: &Path, args: &[&str]) -> Result<String, String> {
    git_seguro_crudo(cwd, args).map(|salida| salida.trim().to_string())
}

/// El resumen cuenta todas las líneas de porcelain, incluso en repositorios grandes.
pub fn estado_corto(cwd: &Path) -> Result<String, String> {
    let salida = crate::proceso::ejecutar(comando_git_local(cwd)
        .args(["--no-optional-locks", "status", "--porcelain=v1", "--branch", "--untracked-files=normal"]),
        usize::MAX, Some(std::time::Duration::from_secs(15)))
        .map_err(|e| format!("No se pudo leer Git: {e}"))?;
    if !salida.status.success() { return Err(String::from_utf8_lossy(&salida.stderr).trim().to_string()); }
    String::from_utf8(salida.stdout).map_err(|_| "Git devolvió texto no UTF-8.".into())
}

/// Ejecuta Git conservando los espacios y terminadores de stdout.
pub fn git_seguro_crudo(cwd: &Path, args: &[&str]) -> Result<String, String> {
    git_seguro_crudo_con_indice(cwd, args, None)
}

/// Ejecuta Git con un índice alternativo para aislar operaciones de staging.
pub fn git_seguro_crudo_con_indice(cwd: &Path, args: &[&str], indice: Option<&Path>) -> Result<String, String> {
    git_seguro_bytes_con_indice(cwd, args, indice)
        .map(|stdout| String::from_utf8_lossy(&stdout).into_owned())
}

pub(crate) fn git_seguro_bytes_con_indice(cwd: &Path, args: &[&str], indice: Option<&Path>) -> Result<Vec<u8>, String> {
    let mut cmd = comando_git_local(cwd);
    cmd.args(args.iter().map(|a| ruta_para_git(a)));
    if let Some(indice) = indice {
        cmd.env("GIT_INDEX_FILE", indice);
    }

    let salida = crate::proceso::ejecutar(&mut cmd, usize::MAX, Some(std::time::Duration::from_secs(120)))
        .map_err(|e| format!("ORCH_GIT_EXEC: no se pudo ejecutar git: {e}"))?;

    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_string();
        return Err(format!("ORCH_GIT_FAILED ({}): {stderr}", salida.status));
    }
    Ok(salida.stdout)
}

/// Valida que un texto sea un SHA hexadecimal de Git de 40 caracteres.
pub fn es_sha_git(texto: &str) -> bool {
    texto.len() == 40 && texto.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Devuelve el SHA actual de `HEAD` en el repositorio indicado.
pub fn head_sha(repo: &Path) -> Result<String, String> {
    let sha = git_seguro(repo, &["rev-parse", "HEAD"])?;
    if !es_sha_git(&sha) {
        return Err(format!("ORCH_GIT_SHA: salida inválida '{sha}'"));
    }
    Ok(sha)
}

/// Lista los archivos modificados o sin seguimiento respecto a `HEAD`.
pub fn archivos_modificados(repo: &Path) -> Result<Vec<String>, String> {
    let salida = git_seguro_crudo(repo, &["--no-optional-locks", "status", "--porcelain", "-z", "-uall"])?;
    Ok(rutas_porcelain(&salida)?.into_iter()
        .filter(|ruta| !crate::evidence::es_basura_del_sistema(ruta)).collect())
}

/// Como `archivos_modificados`, pero un renombrado aparece como borrado y alta.
pub(crate) fn archivos_modificados_sin_renombrados(repo: &Path) -> Result<Vec<String>, String> {
    let salida = git_seguro_crudo(repo, &["--no-optional-locks", "status", "--porcelain", "-z", "-uall", "--no-renames"])?;
    Ok(rutas_porcelain(&salida)?.into_iter()
        .filter(|ruta| !crate::evidence::es_basura_del_sistema(ruta)).collect())
}

pub(crate) fn archivos_seguidos_modificados(repo: &Path) -> Result<Vec<String>, String> {
    let salida = git_seguro_crudo(repo, &["--no-optional-locks", "status", "--porcelain", "-z", "-uno"])?;
    rutas_porcelain(&salida)
}

fn rutas_porcelain(salida: &str) -> Result<Vec<String>, String> {
    let mut lista = Vec::new();
    let mut registros = salida.split_terminator('\0');
    while let Some(registro) = registros.next() {
        let bytes = registro.as_bytes();
        if bytes.len() < 4 || bytes[2] != b' ' {
            return Err("ORCH_GIT_STATUS: registro porcelain inválido".into());
        }
        lista.push(registro[3..].to_string());
        if (bytes[0] == b'R' || bytes[0] == b'C' || bytes[1] == b'R' || bytes[1] == b'C')
            && registros.next().is_none()
        {
            return Err("ORCH_GIT_STATUS: falta ruta origen".into());
        }
    }
    Ok(lista)
}

/// Inicializa un repositorio desechable limpio con un commit inicial vacío.
pub fn inicializar_repo_desechable(ruta: &Path) -> Result<String, String> {
    std::fs::create_dir_all(ruta)
        .map_err(|e| format!("ORCH_REPO_MKDIR: no se pudo crear directorio: {e}"))?;
    git_seguro(ruta, &["init", "-b", "main"])?;
    git_seguro(ruta, &["config", "user.name", "Quimera Fiber"])?;
    git_seguro(ruta, &["config", "user.email", "fiber@local.invalid"])?;
    git_seguro(ruta, &["commit", "--allow-empty", "-m", "Base inicial"])?;
    head_sha(ruta)
}

/// Calcula el commit ancestro común más cercano (`merge-base`) entre dos commits.
pub fn merge_base(repo: &Path, commit_a: &str, commit_b: &str) -> Result<String, String> {
    if !es_sha_git(commit_a) || !es_sha_git(commit_b) {
        return Err(format!(
            "ORCH_GIT_INVALID_SHA: SHA inválido en merge-base ('{commit_a}', '{commit_b}')"
        ));
    }
    let salida = git_seguro(repo, &["merge-base", commit_a, commit_b])
        .map_err(|e| interpretar_error_git(&e))?;
    if !es_sha_git(&salida) {
        return Err(format!("ORCH_GIT_SHA: merge-base devolvió un SHA inválido '{salida}'"));
    }
    Ok(salida)
}

/// Comprueba de forma acotada si `posible_ancestro` es ancestro de `descendiente`.
pub fn es_ancestro(repo: &Path, posible_ancestro: &str, descendiente: &str) -> Result<bool, String> {
    if !es_sha_git(posible_ancestro) || !es_sha_git(descendiente) {
        return Err(format!(
            "ORCH_GIT_INVALID_SHA: SHA inválido ('{posible_ancestro}', '{descendiente}')"
        ));
    }
    if posible_ancestro == descendiente {
        return Ok(true);
    }
    let mut cmd = comando_git_local(repo);
    cmd.args(["merge-base", "--is-ancestor", posible_ancestro, descendiente]);
    let salida = cmd
        .output()
        .map_err(|e| format!("ORCH_GIT_EXEC: no se pudo ejecutar git: {e}"))?;
    match salida.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => {
            let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_string();
            Err(interpretar_error_git(&format!(
                "ORCH_GIT_FAILED ({}): {stderr}",
                salida.status
            )))
        }
    }
}

/// Comprueba de forma acotada si un commit es ancestro de HEAD.
pub fn es_ancestro_de_head(repo: &Path, commit: &str) -> Result<bool, String> {
    let head = head_sha(repo)?;
    es_ancestro(repo, commit, &head)
}

/// Crea un objeto commit con un árbol y padre determinados (`commit-tree`),
/// sin mover ramas, ni modificar el índice ni tocar archivos abiertos en el directorio de trabajo.
pub fn commit_tree(
    repo: &Path,
    tree_sha: &str,
    parent_sha: &str,
    mensaje: &str,
) -> Result<String, String> {
    if !es_sha_git(tree_sha) {
        return Err(format!("ORCH_GIT_INVALID_SHA: tree_sha inválido '{tree_sha}'"));
    }
    if !es_sha_git(parent_sha) {
        return Err(format!("ORCH_GIT_INVALID_SHA: parent_sha inválido '{parent_sha}'"));
    }
    if mensaje.trim().is_empty() || mensaje.contains('\0') {
        return Err("ORCH_GIT_ARGS: mensaje de commit inválido".into());
    }

    let mut cmd = comando_git_local(repo);
    cmd.args(["commit-tree", tree_sha, "-p", parent_sha, "-m", mensaje])
        .env("GIT_AUTHOR_NAME", "Quimera Fiber")
        .env("GIT_AUTHOR_EMAIL", "fiber@local.invalid")
        .env("GIT_COMMITTER_NAME", "Quimera Fiber")
        .env("GIT_COMMITTER_EMAIL", "fiber@local.invalid");

    let salida = cmd
        .output()
        .map_err(|e| format!("ORCH_GIT_EXEC: no se pudo ejecutar git: {e}"))?;

    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_string();
        return Err(interpretar_error_git(&format!(
            "ORCH_GIT_FAILED ({}): {stderr}",
            salida.status
        )));
    }
    let sha = String::from_utf8_lossy(&salida.stdout).trim().to_string();
    if !es_sha_git(&sha) {
        return Err(format!(
            "ORCH_GIT_SHA: commit-tree devolvió salida inválida '{sha}'"
        ));
    }
    Ok(sha)
}

/// Valida que el nombre de una referencia sea seguro y conforme a Git.
pub fn validar_nombre_referencia(referencia: &str) -> Result<(), String> {
    if !referencia.starts_with("refs/")
        || referencia.contains("..")
        || referencia.contains('@')
        || referencia.contains('^')
        || referencia.contains('~')
        || referencia.contains(':')
        || referencia.contains('?')
        || referencia.contains('*')
        || referencia.contains('[')
        || referencia.contains('\\')
        || referencia.contains("//")
        || referencia.ends_with('/')
        || referencia.ends_with(".lock")
        || referencia.chars().any(|c| c.is_ascii_control() || c.is_ascii_whitespace())
    {
        return Err(format!(
            "ORCH_GIT_INVALID_REF: nombre de referencia no permitido '{referencia}'"
        ));
    }
    Ok(())
}

/// Actualiza o crea una referencia (`update-ref`) de forma acotada y atómica.
pub fn update_ref(
    repo: &Path,
    referencia: &str,
    nuevo_sha: &str,
    sha_anterior_esperado: Option<&str>,
) -> Result<(), String> {
    validar_nombre_referencia(referencia)?;
    if !es_sha_git(nuevo_sha) {
        return Err(format!("ORCH_GIT_INVALID_SHA: nuevo SHA inválido '{nuevo_sha}'"));
    }
    let zeros = "0".repeat(40);
    let mut args = vec!["update-ref", referencia, nuevo_sha];
    if let Some(ant) = sha_anterior_esperado {
        if ant != zeros && !es_sha_git(ant) {
            return Err(format!(
                "ORCH_GIT_INVALID_SHA: SHA anterior esperado inválido '{ant}'"
            ));
        }
        args.push(ant);
    }
    git_seguro(repo, &args).map_err(|e| interpretar_error_git(&e))?;
    Ok(())
}

/// Comprueba bloqueos comunes de Git y accesibilidad en el repositorio.
pub fn comprobar_bloqueo_host(repo: &Path) -> Result<(), String> {
    if !repo.exists() {
        return Err(format!("ORCH_GIT_NOT_FOUND: no existe la ruta del repositorio '{repo:?}'"));
    }
    let git_dir = if repo.join(".git").is_dir() {
        repo.join(".git")
    } else {
        repo.to_path_buf()
    };
    let index_lock = git_dir.join("index.lock");
    if index_lock.exists() {
        return Err("ORCH_GIT_HOST_LOCKED: el repositorio tiene un archivo de bloqueo activo (index.lock). Otro proceso Git está ejecutándose o no liberó el bloqueo.".into());
    }
    crate::live_projects::importacion::comprobar_rama(repo)
}

/// Interpreta errores de Git para generar mensajes claros de host (bloqueos, propiedad, permisos).
pub fn interpretar_error_git(error_str: &str) -> String {
    let lower = error_str.to_ascii_lowercase();
    if lower.contains("index.lock") || (lower.contains("unable to create") && lower.contains(".lock")) {
        format!("ORCH_GIT_HOST_LOCKED: bloqueo activo de Git detectado en el host ({error_str})")
    } else if lower.contains("dubious ownership") || lower.contains("safe.directory") {
        format!("ORCH_GIT_HOST_OWNERSHIP: propiedad dudosa del repositorio en el host. Git requiere configurar safe.directory ({error_str})")
    } else if lower.contains("permission denied") || lower.contains("permiso denegado") {
        format!("ORCH_GIT_HOST_PERMISSIONS: permisos insuficientes en el sistema de archivos del host ({error_str})")
    } else {
        error_str.to_string()
    }
}

/// Comprueba que el repositorio esté en un estado limpio y que HEAD coincida exactamente con el commit esperado.
pub fn comprobar_repo_limpio_y_head(repo: &Path, head_esperado: &str) -> Result<(), String> {
    if !es_sha_git(head_esperado) {
        return Err(format!("ORCH_GIT_INVALID_SHA: SHA esperado inválido '{head_esperado}'"));
    }
    comprobar_bloqueo_host(repo)?;

    let actual = head_sha(repo)?;
    if actual != head_esperado {
        return Err(format!(
            "ORCH_GIT_HEAD_MISMATCH: HEAD actual '{actual}' no coincide con el commit esperado '{head_esperado}'"
        ));
    }
    let modifs = archivos_modificados(repo)?;
    if !modifs.is_empty() {
        return Err(format!(
            "ORCH_GIT_DIRTY: el repositorio tiene {} archivos modificados o sin seguimiento: {}",
            modifs.len(),
            modifs.join(", ")
        ));
    }
    Ok(())
}

/// Comprueba que el ejecutable `git` del host esté disponible y operativo.
pub fn comprobar_git_del_host() -> Result<(), String> {
    let mut cmd = comando_git_local(Path::new("."));
    cmd.arg("--version");
    let salida = cmd.output().map_err(|e| {
        format!("ORCH_GIT_HOST_UNAVAILABLE: no se pudo invocar el ejecutable git: {e}")
    })?;
    if !salida.status.success() {
        let stderr = String::from_utf8_lossy(&salida.stderr).trim().to_string();
        return Err(format!("ORCH_GIT_HOST_UNAVAILABLE: git --version falló: {stderr}"));
    }
    Ok(())
}

/// Devuelve el motivo descriptivo si Git no es confiable en este entorno.
pub fn motivo_git_no_confiable() -> &'static str {
    "El binario Git del sistema no cumple los requisitos de disponibilidad, permisos o aislamiento del host."
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn comando_local_no_hereda_configuracion_git() {
        let cmd = comando_git_local(Path::new("."));
        let entorno: std::collections::BTreeMap<_, _> = cmd.get_envs().collect();
        assert_eq!(entorno.get(std::ffi::OsStr::new("GIT_CONFIG_NOSYSTEM")), Some(&Some(std::ffi::OsStr::new("1"))));
        assert_eq!(entorno.get(std::ffi::OsStr::new("GIT_CONFIG_GLOBAL")), Some(&Some(std::ffi::OsStr::new(if cfg!(windows) { "NUL" } else { "/dev/null" }))));
        assert!(!entorno.contains_key(std::ffi::OsStr::new("GIT_CONFIG_COUNT")));
        let args: Vec<_> = cmd.get_args().collect();
        for config in ["core.fsmonitor=false", "core.hooksPath=/dev/null", "core.sshCommand=false", "protocol.ext.allow=never"] {
            assert!(args.contains(&std::ffi::OsStr::new(config)));
        }
    }

    #[cfg(unix)]
    #[test]
    fn repositorio_no_puede_ejecutar_fsmonitor_ni_hooks() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("fiber-git-no-ejecuta-{}", Uuid::new_v4()));
        inicializar_repo_desechable(&dir).unwrap();
        let script = dir.join(".git/monitor");
        std::fs::write(&script, "#!/bin/sh\nprintf ejecutado > ejecutado\n").unwrap();
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        git_seguro(&dir, &["config", "core.fsmonitor", script.to_str().unwrap()]).unwrap();
        let hooks = dir.join(".git/hooks-no-confiables");
        std::fs::create_dir(&hooks).unwrap();
        std::fs::copy(&script, hooks.join("pre-commit")).unwrap();
        git_seguro(&dir, &["config", "core.hooksPath", hooks.to_str().unwrap()]).unwrap();
        git_seguro(&dir, &["status", "--porcelain"]).unwrap();
        git_seguro(&dir, &["commit", "--allow-empty", "-m", "Prueba sin hooks"]).unwrap();
        assert!(!dir.join("ejecutado").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn inicializa_repo_desechable_y_detecta_archivos_modificados() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-git-{}", Uuid::new_v4()));
        let sha = inicializar_repo_desechable(&dir).expect("debe inicializar repo");
        assert!(es_sha_git(&sha));
        assert!(archivos_modificados(&dir).unwrap().is_empty());

        std::fs::write(dir.join("hola.txt"), "prueba").unwrap();
        let modifs = archivos_modificados(&dir).unwrap();
        assert_eq!(modifs, vec!["hola.txt"]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn porcelain_conserva_rutas_y_descarta_origen_de_renombrado() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-status-{}", Uuid::new_v4()));
        inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/texto.rs"), "original").unwrap();
        std::fs::write(dir.join("ruta vieja.txt"), "renombrar").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "Archivos iniciales"]).unwrap();

        std::fs::write(dir.join("src/texto.rs"), "modificado").unwrap();
        assert_eq!(archivos_modificados(&dir).unwrap(), vec!["src/texto.rs"]);

        std::fs::rename(dir.join("ruta vieja.txt"), dir.join("ruta nueva.txt")).unwrap();
        git_seguro(&dir, &["add", "-A"]).unwrap();
        std::fs::write(dir.join("sin seguimiento.txt"), "nuevo").unwrap();
        let rutas = archivos_modificados(&dir).unwrap();
        assert_eq!(rutas, vec!["ruta nueva.txt", "src/texto.rs", "sin seguimiento.txt"]);
        assert!(!rutas.contains(&"ruta vieja.txt".to_string()));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_sha_invalido() {
        assert!(!es_sha_git("corto"));
        assert!(!es_sha_git("zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"));
    }

    #[test]
    fn merge_base_y_es_ancestro_funcionan_correctamente() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-mb-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        std::fs::write(dir.join("c1.txt"), "commit 1").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "Commit 1"]).unwrap();
        let c1 = head_sha(&dir).unwrap();

        std::fs::write(dir.join("c2.txt"), "commit 2").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "Commit 2"]).unwrap();
        let c2 = head_sha(&dir).unwrap();

        // merge_base de c1 y c2 debe ser c1
        assert_eq!(merge_base(&dir, &c1, &c2).unwrap(), c1);
        // merge_base de base y c2 debe ser base
        assert_eq!(merge_base(&dir, &base, &c2).unwrap(), base);

        // ancestro de HEAD
        assert!(es_ancestro_de_head(&dir, &c1).unwrap());
        assert!(es_ancestro_de_head(&dir, &base).unwrap());
        assert!(es_ancestro_de_head(&dir, &c2).unwrap());

        let sha_falso = "1".repeat(40);
        assert!(es_ancestro_de_head(&dir, &sha_falso).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn commit_tree_y_update_ref_crean_commit_sin_mover_head() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-ct-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();
        let tree_base = git_seguro(&dir, &["rev-parse", &format!("{base}^{{tree}}")]).unwrap();

        std::fs::write(dir.join("c1.txt"), "commit 1").unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "Commit 1"]).unwrap();
        let c1 = head_sha(&dir).unwrap();

        // Creamos un commit con el árbol de la base y padre c1
        let commit_hijo = commit_tree(&dir, &tree_base, &c1, "Commit prueba").unwrap();
        assert!(es_sha_git(&commit_hijo));

        // HEAD sigue en c1
        assert_eq!(head_sha(&dir).unwrap(), c1);

        // Guardamos en una referencia de prueba
        let ref_nombre = "refs/castor/test/reversion-1";
        update_ref(&dir, ref_nombre, &commit_hijo, None).unwrap();

        let sha_leido = git_seguro(&dir, &["rev-parse", ref_nombre]).unwrap();
        assert_eq!(sha_leido, commit_hijo);

        // El padre del commit creado debe ser c1
        let padre = git_seguro(&dir, &["log", "-1", "--format=%P", &commit_hijo, "--"]).unwrap();
        assert_eq!(padre.trim(), c1);

        // El árbol del commit creado debe ser tree_base
        let arbol = git_seguro(&dir, &["rev-parse", &format!("{commit_hijo}^{{tree}}")]).unwrap();
        assert_eq!(arbol, tree_base);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn comprobar_repo_limpio_y_head_valida_correctamente() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-clean-{}", Uuid::new_v4()));
        let base = inicializar_repo_desechable(&dir).unwrap();

        // Caso exitoso
        assert!(comprobar_repo_limpio_y_head(&dir, &base).is_ok());

        // Falla si HEAD esperado no coincide
        let sha_otro = "a".repeat(40);
        let err_head = comprobar_repo_limpio_y_head(&dir, &sha_otro).unwrap_err();
        assert!(err_head.contains("ORCH_GIT_HEAD_MISMATCH"));

        // Falla si hay archivos modificados o sin seguimiento
        std::fs::write(dir.join("sucio.txt"), "sucio").unwrap();
        let err_dirty = comprobar_repo_limpio_y_head(&dir, &base).unwrap_err();
        assert!(err_dirty.contains("ORCH_GIT_DIRTY"));

        // Limpiamos el archivo
        std::fs::remove_file(dir.join("sucio.txt")).unwrap();
        assert!(comprobar_repo_limpio_y_head(&dir, &base).is_ok());

        // Falla si hay un archivo de bloqueo index.lock
        let lock_path = dir.join(".git").join("index.lock");
        std::fs::write(&lock_path, "").unwrap();
        let err_lock = comprobar_repo_limpio_y_head(&dir, &base).unwrap_err();
        assert!(err_lock.contains("ORCH_GIT_HOST_LOCKED"));

        std::fs::remove_file(lock_path).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validar_nombre_referencia_rechaza_patrones_peligrosos() {
        assert!(validar_nombre_referencia("refs/castor/reversiones/123").is_ok());
        assert!(validar_nombre_referencia("refs/heads/main").is_ok());

        assert!(validar_nombre_referencia("master").is_err());
        assert!(validar_nombre_referencia("refs/../master").is_err());
        assert!(validar_nombre_referencia("refs/castor/lock.lock").is_err());
        assert!(validar_nombre_referencia("refs/castor//rama").is_err());
        assert!(validar_nombre_referencia("refs/castor/rama/").is_err());
        assert!(validar_nombre_referencia("refs/castor/con espacio").is_err());
    }

    #[test]
    fn comprobar_git_host_y_mensajes_de_bloqueo() {
        assert!(comprobar_git_del_host().is_ok());

        let msg_lock = interpretar_error_git("fatal: Unable to create '/repo/.git/index.lock': File exists.");
        assert!(msg_lock.starts_with("ORCH_GIT_HOST_LOCKED"));

        let msg_owner = interpretar_error_git("fatal: detected dubious ownership in repository at '/repo'");
        assert!(msg_owner.starts_with("ORCH_GIT_HOST_OWNERSHIP"));

        let msg_perm = interpretar_error_git("error: Permission denied");
        assert!(msg_perm.starts_with("ORCH_GIT_HOST_PERMISSIONS"));
    }
}
