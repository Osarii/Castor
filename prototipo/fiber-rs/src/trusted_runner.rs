//! Ejecutor confiable de comandos de verificación (port de `src/trusted-runner.mjs`).
//! Solo ejecuta comandos explícitamente permitidos dentro de una raíz autorizada.

use std::path::Path;
use std::process::Command;

pub const COMANDOS_PERMITIDOS_DEFECTO: &[&str] = &["true", "false", "cargo", "git", "echo"];

/// Un argv literal: los operadores, expansiones y comillas de shell no se interpretan.
pub fn argv_pruebas(comando: &str) -> Result<Vec<String>, String> {
    if comando.chars().any(|c| !(c.is_ascii_alphanumeric() || " /._-:=@+,*".contains(c))) {
        return Err("El comando de pruebas debe ser un ejecutable con argumentos, sin operadores ni expansiones de shell".into());
    }
    let argv: Vec<String> = comando.split_whitespace().map(str::to_owned).collect();
    if argv.is_empty() { return Err("Falta el comando de pruebas".into()); }
    Ok(argv)
}

fn es_reporter_node_valido(valor: &str) -> bool {
    matches!(valor, "spec" | "tap" | "dot" | "junit" | "lcov")
}

fn es_ruta_o_glob_relativo_valido(arg: &str) -> bool {
    let ruta = arg.strip_prefix("./").unwrap_or(arg);
    if ruta.is_empty() || ruta.starts_with('/') || ruta.starts_with('~')
        || ruta.contains('\\') || ruta.contains(':')
    {
        return false;
    }
    ruta.split('/').all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// Valida un comando `node --test …` con banderas de solo prueba y rutas/globs relativos.
pub fn validar_comando_node_test(comando: &str) -> Result<Vec<String>, String> {
    let argv = argv_pruebas(comando)?;
    if argv.first().map(String::as_str) != Some("node") {
        return Err("El comando de pruebas con Node debe iniciar con `node`".into());
    }
    let mut tiene_test = false;
    let mut i = 1;
    while i < argv.len() {
        let arg = argv[i].as_str();
        if arg == "--test" {
            tiene_test = true;
        } else if matches!(arg, "--experimental-strip-types" | "--test-only" | "--test-force-exit") {
            // Bandera de solo prueba permitida.
        } else if let Some(rep) = arg.strip_prefix("--test-reporter=") {
            if !es_reporter_node_valido(rep) {
                return Err("El comando incluye un reporter de pruebas de Node no autorizado".into());
            }
        } else if arg == "--test-reporter" {
            i += 1;
            let Some(rep) = argv.get(i).map(String::as_str) else {
                return Err("Falta el valor de --test-reporter".into());
            };
            if !es_reporter_node_valido(rep) {
                return Err("El comando incluye un reporter de pruebas de Node no autorizado".into());
            }
        } else if arg.starts_with('-') {
            return Err("El comando incluye una opción de pruebas de Node no autorizada".into());
        } else if !es_ruta_o_glob_relativo_valido(arg) {
            return Err("El comando de pruebas de Node solo admite rutas o globs relativos dentro del proyecto".into());
        }
        i += 1;
    }
    if !tiene_test {
        return Err("El comando de pruebas con Node debe incluir `--test`".into());
    }
    Ok(argv)
}

/// Traduce `npm test` / `npm run test` al `node --test …` equivalente de `package.json`,
/// fallando cerrado si `scripts.test` no cumple la política de `node --test`.
pub fn resolver_npm_test(repo: &Path) -> Result<Vec<String>, String> {
    let pkg = std::fs::read_to_string(repo.join("package.json"))
        .map_err(|_| "npm test requiere un package.json con un script `test` de `node --test`".to_string())?;
    let script = serde_json::from_str::<serde_json::Value>(&pkg)
        .ok()
        .and_then(|v| v.pointer("/scripts/test").and_then(|v| v.as_str()).map(str::to_owned))
        .ok_or_else(|| "package.json no define scripts.test".to_string())?;
    validar_comando_node_test(script.trim())
}

fn coincide_glob_segmento(pat: &str, texto: &str) -> bool {
    let (p, t) = (pat.as_bytes(), texto.as_bytes());
    let (mut pi, mut ti) = (0, 0);
    let (mut estrella, mut match_t) = (None, 0);
    while ti < t.len() {
        if pi < p.len() && p[pi] == t[ti] {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            estrella = Some(pi);
            pi += 1;
            match_t = ti;
        } else if let Some(s) = estrella {
            pi = s + 1;
            match_t += 1;
            ti = match_t;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

fn coincide_glob_ruta(pat: &[&str], ruta: &[&str]) -> bool {
    match (pat, ruta) {
        ([], []) => true,
        (["**", resto_pat @ ..], _) => {
            coincide_glob_ruta(resto_pat, ruta)
                || (!ruta.is_empty() && coincide_glob_ruta(pat, &ruta[1..]))
        }
        ([p, resto_pat @ ..], [r, resto_ruta @ ..]) => {
            coincide_glob_segmento(p, r) && coincide_glob_ruta(resto_pat, resto_ruta)
        }
        _ => false,
    }
}

fn recolectar_archivos_relativos(raiz: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), String> {
    let entradas = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("TESTS_GLOB_READ: {e}")),
    };
    for entrada in entradas {
        let entrada = entrada.map_err(|e| format!("TESTS_GLOB_READ: {e}"))?;
        let tipo = entrada.file_type().map_err(|e| format!("TESTS_GLOB_READ: {e}"))?;
        if tipo.is_symlink() { continue; }
        let ruta = entrada.path();
        if tipo.is_dir() {
            if matches!(entrada.file_name().to_str(), Some(".git" | "node_modules" | "target" | ".fiber-tmp")) {
                continue;
            }
            recolectar_archivos_relativos(raiz, &ruta, out)?;
        } else if tipo.is_file() {
            if let Ok(rel) = ruta.strip_prefix(raiz) {
                out.push(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(())
}

fn expandir_glob_candidato(raiz: &Path, patron: &str) -> Result<Vec<String>, String> {
    let patron = patron.strip_prefix("./").unwrap_or(patron);
    let pat_segs: Vec<&str> = patron.split('/').collect();
    let mut inicio = raiz.to_path_buf();
    for seg in &pat_segs {
        if seg.contains('*') { break; }
        inicio.push(seg);
        match std::fs::symlink_metadata(&inicio) {
            Ok(m) if m.file_type().is_symlink() => return Err(format!("TESTS_GLOB_SYMLINK: {patron}")),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(format!("TESTS_GLOB_EMPTY: ningún archivo coincide con '{patron}'"));
            }
            Err(e) => return Err(format!("TESTS_GLOB_READ: {e}")),
            Ok(_) => {}
        }
    }
    let mut archivos = Vec::new();
    if inicio.is_dir() {
        recolectar_archivos_relativos(raiz, &inicio, &mut archivos)?;
    }
    let mut coincidencias: Vec<String> = archivos
        .into_iter()
        .filter(|ruta| {
            let ruta_segs: Vec<&str> = ruta.split('/').collect();
            coincide_glob_ruta(&pat_segs, &ruta_segs)
        })
        .collect();
    coincidencias.sort();
    if coincidencias.is_empty() {
        return Err(format!("TESTS_GLOB_EMPTY: ningún archivo coincide con '{patron}'"));
    }
    Ok(coincidencias)
}

/// Busca `node` en `PATH` y en ubicaciones habituales (MacPorts, Homebrew, nvm, mise, `~/.local/bin`).
pub fn resolver_binario_node() -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH");
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(std::path::PathBuf::from);
    resolver_binario_node_en(path.as_deref(), home.as_deref())
}

pub(crate) fn resolver_binario_node_en(
    path: Option<&std::ffi::OsStr>,
    home: Option<&Path>,
) -> Option<std::path::PathBuf> {
    use crate::objetivo_proveedores::es_archivo_ejecutable;
    let buscar_en = |dir: &Path| -> Option<std::path::PathBuf> {
        let bin = dir.join("node");
        if es_archivo_ejecutable(&bin) { return Some(bin); }
        #[cfg(windows)]
        {
            let exe = dir.join("node.exe");
            if es_archivo_ejecutable(&exe) { return Some(exe); }
        }
        None
    };
    if let Some(p) = path {
        for dir in std::env::split_paths(p) {
            if let Some(bin) = buscar_en(&dir) { return Some(bin); }
        }
    }
    if cfg!(target_os = "macos") {
        for dir in ["/opt/local/bin", "/opt/homebrew/bin", "/usr/local/bin"] {
            if let Some(bin) = buscar_en(Path::new(dir)) { return Some(bin); }
        }
    }
    if let Some(h) = home {
        for base in [h.join(".nvm/versions/node"), h.join(".local/share/mise/installs/node")] {
            if let Ok(entradas) = std::fs::read_dir(&base) {
                let mut versiones: Vec<_> = entradas
                    .flatten()
                    .map(|e| e.path())
                    .filter(|p| p.is_dir())
                    .collect();
                versiones.sort();
                versiones.reverse();
                for ver in versiones {
                    if let Some(bin) = buscar_en(&ver.join("bin")) { return Some(bin); }
                }
            }
        }
        if let Some(bin) = buscar_en(&h.join(".local/bin")) { return Some(bin); }
    }
    None
}

/// Resuelve `npm test` / `npm run test` a `node --test …`, valida los argumentos de `node`,
/// expande globs relativos contra `raiz` (sin shell, ordenado) y resuelve la ruta de `node`.
pub fn preparar_argv_pruebas(argv: &[String], raiz: &Path) -> Result<Vec<String>, String> {
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let base = if matches!(args.as_slice(), ["npm", "test"] | ["npm", "run", "test"]) {
        resolver_npm_test(raiz)?
    } else if args.first() == Some(&"node") {
        validar_comando_node_test(&argv.join(" "))?
    } else {
        return Ok(argv.to_vec());
    };
    let mut resultado = Vec::with_capacity(base.len());
    let bin = resolver_binario_node()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "node".into());
    resultado.push(bin);
    let mut esperando_reporter = false;
    for arg in &base[1..] {
        if esperando_reporter {
            resultado.push(arg.clone());
            esperando_reporter = false;
        } else if arg == "--test-reporter" {
            resultado.push(arg.clone());
            esperando_reporter = true;
        } else if arg.starts_with('-') {
            resultado.push(arg.clone());
        } else if arg.contains('*') {
            resultado.extend(expandir_glob_candidato(raiz, arg)?);
        } else {
            resultado.push(arg.strip_prefix("./").unwrap_or(arg).to_owned());
        }
    }
    Ok(resultado)
}

fn es_ruta_pytest_valida(arg: &str) -> bool {
    let (ruta, selector) = match arg.split_once("::") {
        Some((r, s)) => (r, Some(s)),
        None => (arg, None),
    };
    if !es_ruta_o_glob_relativo_valido(ruta) {
        return false;
    }
    selector.is_none_or(|s| {
        !s.is_empty()
            && s.split("::")
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')))
    })
}

fn es_ruta_go_test_valida(arg: &str) -> bool {
    if arg == "." || arg == "./..." {
        return true;
    }
    let limpia = arg.strip_suffix("/...").unwrap_or(arg);
    es_ruta_o_glob_relativo_valido(limpia)
}

fn validar_python_pytest(resto: &[&str]) -> Result<(), String> {
    const FLAGS: &[&str] = &[
        "-q", "--quiet", "-v", "--verbose", "-x", "--exitfirst",
        "--tb=short", "--tb=line", "--tb=no", "--tb=auto",
        "--disable-warnings", "--no-header", "--color=no",
    ];
    let mut i = 0;
    while i < resto.len() {
        let arg = resto[i];
        if matches!(arg, "-k" | "-m") {
            i += 1;
            let Some(val) = resto.get(i) else {
                return Err(format!("Falta el valor de {arg} en pytest"));
            };
            if val.starts_with('-') || val.is_empty() {
                return Err(format!("Valor inválido para {arg} en pytest"));
            }
        } else if let Some(n) = arg.strip_prefix("--maxfail=") {
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return Err("El valor de --maxfail en pytest debe ser numérico".into());
            }
        } else if arg.starts_with('-') {
            if !FLAGS.contains(&arg) {
                return Err("El comando incluye una opción de pytest no autorizada".into());
            }
        } else if !es_ruta_pytest_valida(arg) {
            return Err("pytest solo admite rutas relativas dentro del proyecto".into());
        }
        i += 1;
    }
    Ok(())
}

fn validar_python_unittest(resto: &[&str]) -> Result<(), String> {
    const FLAGS_SIMPLES: &[&str] = &["-v", "--verbose", "-f", "--failfast", "-b", "--buffer"];
    let (discover, args) = match resto {
        ["discover", cola @ ..] => (true, cola),
        _ => (false, resto),
    };
    let mut i = 0;
    while i < args.len() {
        let arg = args[i];
        if discover && matches!(arg, "-s" | "-t" | "-p") {
            i += 1;
            let Some(val) = args.get(i) else {
                return Err(format!("Falta el valor de {arg} en unittest"));
            };
            let valido = if arg == "-t" && *val == "." {
                true
            } else {
                es_ruta_o_glob_relativo_valido(val)
            };
            if !valido {
                return Err(format!("Ruta inválida para {arg} en unittest"));
            }
        } else if arg.starts_with('-') {
            if !FLAGS_SIMPLES.contains(&arg) {
                return Err("El comando incluye una opción de unittest no autorizada".into());
            }
        } else if !es_ruta_o_glob_relativo_valido(arg) {
            return Err("unittest solo admite módulos o rutas relativas dentro del proyecto".into());
        }
        i += 1;
    }
    Ok(())
}

fn validar_go_test(resto: &[&str]) -> Result<(), String> {
    const FLAGS_SIMPLES: &[&str] = &["-v", "-race", "-short", "-failfast", "-count=1"];
    let mut i = 0;
    while i < resto.len() {
        let arg = resto[i];
        if matches!(arg, "-run" | "-timeout" | "-count") {
            i += 1;
            let Some(val) = resto.get(i) else {
                return Err(format!("Falta el valor de {arg} en go test"));
            };
            if val.starts_with('-') || val.is_empty() {
                return Err(format!("Valor inválido para {arg} en go test"));
            }
        } else if arg.starts_with('-') {
            if !FLAGS_SIMPLES.contains(&arg) {
                return Err("El comando incluye una opción de go test no autorizada".into());
            }
        } else if !es_ruta_go_test_valida(arg) {
            return Err("go test solo admite paquetes relativos dentro del proyecto".into());
        }
        i += 1;
    }
    Ok(())
}

/// Archivos de configuración que el comando necesita en el repositorio o en la fase/sus dependencias.
pub fn archivos_config_requeridos(comando: &str) -> &'static [&'static str] {
    let Ok(argv) = argv_pruebas(comando) else {
        return &[];
    };
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["cargo", "test", ..] => &["Cargo.toml"],
        ["go", "test", ..] => &["go.mod"],
        ["bun", "test", ..]
        | ["bun", "run", "test", ..]
        | ["bun", "--bun", "run", "test", ..]
        | ["npm", "test"]
        | ["npm", "run", "test"] => &["package.json"],
        _ => &[],
    }
}

/// Resuelve la raíz del paquete dentro del candidato para ejecutar el comando de pruebas.
/// Si el marcador del stack está en la raíz del candidato, mantiene esa raíz; si no,
/// busca un único subdirectorio padre de `archivos_fase` que contenga el marcador y ajusta rutas relativas.
pub fn resolver_raiz_paquete(
    argv: &[String],
    ruta_candidato: &Path,
    archivos_fase: &[String],
) -> Result<(std::path::PathBuf, Vec<String>), String> {
    let args: Vec<&str> = argv.iter().map(String::as_str).collect();
    let marcadores: &[&str] = match args.as_slice() {
        ["cargo", "test", ..] => &["Cargo.toml"],
        ["go", "test", ..] => &["go.mod"],
        ["bun", "run", "test", ..]
        | ["bun", "--bun", "run", "test", ..]
        | ["npm", "test"]
        | ["npm", "run", "test"] => &["package.json"],
        ["bun", "test", ..] | ["node", ..] => &["package.json", "bun.lock", "bun.lockb"],
        ["python3", "-m", "pytest", ..] => &["pyproject.toml", "pytest.ini", "conftest.py"],
        ["python3", "-m", "unittest", ..] => &["pyproject.toml"],
        _ => return Ok((ruta_candidato.to_path_buf(), argv.to_vec())),
    };
    if marcadores.iter().any(|m| ruta_candidato.join(m).is_file()) {
        return Ok((ruta_candidato.to_path_buf(), argv.to_vec()));
    }
    let mut candidatos = std::collections::BTreeSet::new();
    for archivo in archivos_fase {
        let mut actual = Path::new(archivo).parent();
        while let Some(dir) = actual {
            let rel = dir.to_string_lossy().replace('\\', "/");
            if rel.is_empty() || rel == "." {
                break;
            }
            if let Ok(seguro) = crate::scope_audit::ruta_segura(ruta_candidato, &rel) {
                if seguro.is_dir() && marcadores.iter().any(|m| seguro.join(m).is_file()) {
                    candidatos.insert(rel);
                }
            }
            actual = dir.parent();
        }
    }
    if candidatos.len() != 1 {
        return Ok((ruta_candidato.to_path_buf(), argv.to_vec()));
    }
    let rel_sub = candidatos.into_iter().next().unwrap();
    let sub = crate::scope_audit::ruta_segura(ruta_candidato, &rel_sub)?;
    verificar_cwd_en_raiz(&sub, ruta_candidato)?;
    let prefijo = format!("{rel_sub}/");
    let mut ajustado = Vec::with_capacity(argv.len());
    for (idx, tok) in argv.iter().enumerate() {
        if idx == 0 || tok.starts_with('-') {
            ajustado.push(tok.clone());
            continue;
        }
        let limpio = tok.strip_prefix("./").unwrap_or(tok);
        if let Some(resto) = limpio.strip_prefix(&prefijo) {
            ajustado.push(if resto.is_empty() { ".".into() } else { resto.to_string() });
        } else if limpio == rel_sub {
            ajustado.push(".".into());
        } else {
            ajustado.push(tok.clone());
        }
    }
    Ok((sub, ajustado))
}

/// Comandos que puede proponer el planificador, con opciones de pruebas acotadas.
pub fn validar_pruebas_planificador(comando: &str) -> Result<(), String> {
    let argv = argv_pruebas(comando)?;
    let args: Vec<_> = argv.iter().map(String::as_str).collect();
    if args.first() == Some(&"node") {
        return validar_comando_node_test(comando).map(|_| ());
    }
    if matches!(args.as_slice(), ["npm", "test"] | ["npm", "run", "test"]) {
        return Ok(());
    }
    match args.as_slice() {
        ["python3", "-m", "pytest", resto @ ..] => return validar_python_pytest(resto),
        ["python3", "-m", "unittest", resto @ ..] => return validar_python_unittest(resto),
        ["go", "test", resto @ ..] => return validar_go_test(resto),
        _ => {}
    }
    let (resto, flags): (&[&str], &[&str]) = match args.as_slice() {
        ["cargo", "test", resto @ ..] => (resto, &["--offline", "--locked", "--frozen", "--workspace", "--all-targets", "--all-features", "--no-default-features", "--lib", "--bins", "--tests", "--benches", "--doc", "--release", "--quiet", "-q", "--package", "-p", "--test", "--bin", "--features"]),
        ["bun", "test", resto @ ..] | ["bun", "run", "test", resto @ ..] | ["bun", "--bun", "run", "test", resto @ ..] =>
            (resto, &["--timeout", "--bail", "--coverage", "--only", "--todo", "--test-name-pattern", "-t"]),
        _ => return Err("Indica cargo test, bun test, bun run test, python3 -m pytest, python3 -m unittest, go test ./... o node --test sin shell ni descargas".into()),
    };
    if resto.iter().any(|a| a.starts_with('-') && !flags.contains(a)) {
        return Err("El comando incluye una opción de pruebas no autorizada".into());
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultadoComando {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Verifica que `cwd` esté contenido dentro de `allowed_root` (usando rutas canónicas).
pub fn verificar_cwd_en_raiz(cwd: &Path, allowed_root: &Path) -> Result<(), String> {
    let cwd_real = std::fs::canonicalize(cwd)
        .map_err(|e| format!("TRUSTED_CWD_INVALID: {e}"))?;
    let root_real = std::fs::canonicalize(allowed_root)
        .map_err(|e| format!("TRUSTED_ROOT_INVALID: {e}"))?;
    if !cwd_real.starts_with(&root_real) {
        return Err("TRUSTED_CWD_ESCAPE: el directorio de trabajo escapa de la raíz permitida".into());
    }
    Ok(())
}

/// Ejecuta un comando cuya cabeza esté en `permitidos`, con entorno limpio y `cwd` validado.
pub fn ejecutar_verificacion(
    argv: &[&str],
    cwd: &Path,
    allowed_root: &Path,
    permitidos: &[&str],
) -> Result<ResultadoComando, String> {
    let (&programa, args) = argv
        .split_first()
        .ok_or_else(|| "TRUSTED_EMPTY_ARGV: comando vacío".to_string())?;

    if !permitidos.contains(&programa) {
        return Err(format!("TRUSTED_COMMAND_DENIED: comando '{programa}' no permitido"));
    }

    verificar_cwd_en_raiz(cwd, allowed_root)?;

    let mut cmd = Command::new(programa);
    crate::proceso::ocultar_ventana(&mut cmd);
    let salida = cmd
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", std::env::var("HOME").unwrap_or_default())
        .env("LANG", "C")
        .output()
        .map_err(|e| format!("TRUSTED_EXEC_FAILED: {e}"))?;

    Ok(ResultadoComando {
        exit_code: salida.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&salida.stdout).to_string(),
        stderr: String::from_utf8_lossy(&salida.stderr).to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn pruebas_sin_shell_y_planificador_con_lista_positiva() {
        for comando in ["cargo test --offline", "bun test", "bun --bun run test", "cargo test -p fiber-rs --lib"] {
            assert!(validar_pruebas_planificador(comando).is_ok(), "{comando}");
            assert!(!argv_pruebas(comando).unwrap().iter().any(|a| a == "sh" || a == "cmd"));
        }
        for comando in ["", "rm archivo", "sh -c true", "cargo run", "bun x paquete", "bun test; id", "bun test && id", "bun test | cat", "bun test $(id)", "bun test >archivo", "bun test\nid", "cargo test --config runner=malicioso", "bun test --preload archivo", "bun test --eval codigo"] {
            assert!(validar_pruebas_planificador(comando).is_err(), "{comando}");
        }
    }

    #[test]
    fn ejecuta_comando_en_lista_blanca_y_rechaza_desconocidos() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-tr-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        #[cfg(unix)]
        let (orden, esperado): (&[&str], &str) = (&["echo", "verificacion-ok"], "verificacion-ok");
        // En Windows `echo` no es un ejecutable: se usa git, que sí lo es.
        #[cfg(windows)]
        let (orden, esperado): (&[&str], &str) = (&["git", "--version"], "git version");
        let ok = ejecutar_verificacion(
            orden,
            &dir,
            &dir,
            COMANDOS_PERMITIDOS_DEFECTO,
        )
        .unwrap();
        assert_eq!(ok.exit_code, 0);
        assert!(ok.stdout.trim().starts_with(esperado));

        let denegado = ejecutar_verificacion(
            &["rm", "-rf", "/"],
            &dir,
            &dir,
            COMANDOS_PERMITIDOS_DEFECTO,
        );
        assert!(denegado.unwrap_err().contains("TRUSTED_COMMAND_DENIED"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_cwd_fuera_de_raiz_permitida() {
        let base = std::env::temp_dir().join(format!("fiber-rs-tr-root-{}", Uuid::new_v4()));
        let fuera = std::env::temp_dir().join(format!("fiber-rs-tr-out-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&base).unwrap();
        std::fs::create_dir_all(&fuera).unwrap();

        let err = ejecutar_verificacion(&["true"], &fuera, &base, COMANDOS_PERMITIDOS_DEFECTO);
        assert!(err.unwrap_err().contains("TRUSTED_CWD_ESCAPE"));

        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&fuera);
    }

    #[test]
    fn valida_y_rechaza_comandos_node_test_y_npm_test() {
        for ok in [
            "node --test",
            "node --experimental-strip-types --test tests/*.test.ts",
            "node --test --test-reporter=spec tests/a.test.mjs",
            "node --test --test-reporter tap tests/**/*.test.ts",
            "npm test",
            "npm run test",
        ] {
            assert!(validar_pruebas_planificador(ok).is_ok(), "{ok}");
        }
        for mal in [
            "node -e 1",
            "node --eval console.log",
            "node script.js",
            "node --experimental-strip-types script.ts",
            "node --test --import=./evil.js",
            "node --test --require evil.js",
            "node --test --test-reporter=./evil.js",
            "node --test tests/*.test.ts && id",
            "node --test tests/*.test.ts; id",
            "node --test tests/*.test.ts | cat",
            "node --test $(id)",
            "node --test /etc/passwd",
            "node --test ../fuera.test.ts",
            "node --test tests/../fuera.test.ts",
            "npm run build",
            "npm test -- --eval=1",
        ] {
            assert!(validar_pruebas_planificador(mal).is_err(), "{mal}");
        }
    }

    #[test]
    fn expande_glob_mycar_ordenado_y_traduce_npm_test() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-node-glob-{}", Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("tests/sub")).unwrap();
        std::fs::write(dir.join("tests/b.test.ts"), "").unwrap();
        std::fs::write(dir.join("tests/a.test.ts"), "").unwrap();
        std::fs::write(dir.join("tests/sub/c.test.ts"), "").unwrap();
        std::fs::write(dir.join("tests/helper.ts"), "").unwrap();
        std::fs::write(
            dir.join("package.json"),
            r#"{"scripts":{"test":"node --experimental-strip-types --test tests/*.test.ts"}}"#,
        ).unwrap();

        let argv = preparar_argv_pruebas(&["npm".into(), "test".into()], &dir).unwrap();
        assert_eq!(Path::new(&argv[0]).file_name().and_then(|n| n.to_str()), Some("node"));
        assert_eq!(&argv[1..], ["--experimental-strip-types", "--test", "tests/a.test.ts", "tests/b.test.ts"]);

        let recursivo = preparar_argv_pruebas(&["node".into(), "--test".into(), "tests/**/*.test.ts".into()], &dir).unwrap();
        assert_eq!(&recursivo[1..], ["--test", "tests/a.test.ts", "tests/b.test.ts", "tests/sub/c.test.ts"]);

        std::fs::write(dir.join("package.json"), r#"{"scripts":{"test":"node -e 1"}}"#).unwrap();
        assert!(preparar_argv_pruebas(&["npm".into(), "run".into(), "test".into()], &dir).is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(unix)]
    #[test]
    fn resuelve_node_en_nvm_cuando_path_esta_vacio() {
        use std::os::unix::fs::PermissionsExt;
        let home = std::env::temp_dir().join(format!("fiber-rs-node-nvm-{}", Uuid::new_v4()));
        let bin = home.join(".nvm/versions/node/v22.14.0/bin/node");
        std::fs::create_dir_all(bin.parent().unwrap()).unwrap();
        std::fs::write(&bin, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o700)).unwrap();
        let encontrado = resolver_binario_node_en(Some(std::ffi::OsStr::new("")), Some(&home));
        if cfg!(not(target_os = "macos")) || (!Path::new("/opt/local/bin/node").is_file() && !Path::new("/opt/homebrew/bin/node").is_file() && !Path::new("/usr/local/bin/node").is_file()) {
            assert_eq!(encontrado.as_deref(), Some(bin.as_path()));
        } else {
            assert!(encontrado.is_some());
        }
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn acepta_pytest_unittest_go_test_y_rechaza_shell_o_playwright() {
        for ok in [
            "python3 -m pytest",
            "python3 -m pytest -q tests/test_api.py",
            "python3 -m pytest -q tests/test_api.py::test_salud",
            "python3 -m unittest discover -s tests -t .",
            "python3 -m unittest discover -s tests",
            "go test ./...",
            "go test -v -count=1 ./internal/api",
        ] {
            assert!(validar_pruebas_planificador(ok).is_ok(), "{ok}");
        }
        for mal in [
            "python3 -m pytest && echo x",
            "python3 -m pytest; id",
            "python3 -m pytest > salida.txt",
            "python3 -m pytest -c /etc/passwd",
            "python3 -m pytest -o addopts=mal",
            "python3 -m pytest ../fuera.py",
            "python3 -m unittest discover -s ../fuera",
            "go test -exec sh ./...",
            "go test /etc/passwd",
            "bunx playwright test",
            "npx playwright test",
        ] {
            assert!(validar_pruebas_planificador(mal).is_err(), "{mal}");
        }
    }

    #[test]
    fn resuelve_raiz_del_paquete_en_subdirectorio_del_candidato() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-pkg-root-{}", Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("backend/tests")).unwrap();
        std::fs::write(dir.join("backend/pyproject.toml"), "[project]\nname='api'\n").unwrap();
        std::fs::write(dir.join("backend/tests/test_ok.py"), "def test_ok(): assert True\n").unwrap();

        let argv = argv_pruebas("python3 -m pytest -q backend/tests/test_ok.py").unwrap();
        let archivos = vec!["backend/pyproject.toml".into(), "backend/tests/test_ok.py".into()];
        let (cwd, ajustado) = resolver_raiz_paquete(&argv, &dir, &archivos).unwrap();
        assert_eq!(cwd.canonicalize().unwrap(), dir.join("backend").canonicalize().unwrap());
        assert_eq!(ajustado, ["python3", "-m", "pytest", "-q", "tests/test_ok.py"]);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
