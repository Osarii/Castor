//! Lectura Seatbelt por lista positiva y bloqueo de secretos, sin recorrer el proyecto.
use super::SolicitudAislada;

fn literal(ruta: &std::path::Path) -> String {
    ruta.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"")
}

pub(super) fn dependencias_solo_lectura(repo: &std::path::Path) -> String {
    // La regla cubre también archivos aún inexistentes y manifiestos en subproyectos.
    let escapar_regex = |s: &str| s.chars().map(|c| {
        if ".^$[]()|*+?{}\\".contains(c) { format!("\\{c}") } else { c.to_string() }
    }).collect::<String>();
    let raiz = escapar_regex(&repo.to_string_lossy());
    let nombres = "package\\.json|bun\\.lockb?|package-lock\\.json|npm-shrinkwrap\\.json|pnpm-lock\\.yaml|yarn\\.lock|Cargo\\.toml|Cargo\\.lock|requirements\\.txt|pyproject\\.toml|uv\\.lock|poetry\\.lock|go\\.mod|go\\.sum|pubspec\\.yaml|pubspec\\.lock|composer\\.json|composer\\.lock|Gemfile|Gemfile\\.lock|node_modules";
    let regex = format!("^{raiz}/(.*/)?({nombres})(/|$)").replace('\\', "\\\\").replace('"', "\\\"");
    format!("(deny file-write* (regex #\"{regex}\"))")
}

fn permitir_paquete_npm(reglas: &mut String, programa: &std::path::Path) {
    if programa.read_link().is_err() {
        return;
    }
    let Ok(destino) = programa.canonicalize() else { return };
    let Some(paquete) = destino.ancestors().skip(1).find(|ruta| {
        let Some(padre) = ruta.parent() else { return false };
        if padre.ends_with("node_modules") {
            return ruta.file_name().is_some_and(|nombre| !nombre.as_encoded_bytes().starts_with(b"@"));
        }
        padre.file_name().is_some_and(|nombre| {
            let nombre = nombre.as_encoded_bytes();
            nombre.len() > 1 && nombre.starts_with(b"@")
        }) && padre.parent().is_some_and(|ruta| ruta.ends_with("node_modules"))
    }) else { return };

    reglas.push_str(&format!("(allow file-read* (subpath \"{}\"))\n", literal(paquete)));
    reglas.push_str("(allow file-read-metadata");
    for ancestro in paquete.ancestors().skip(1) {
        reglas.push_str(&format!(" (literal \"{}\")", literal(ancestro)));
    }
    reglas.push_str(")\n");
}

/// Caché de `xcrun` en la temporal del usuario (`DARWIN_USER_TEMP_DIR`): ignora TMPDIR.
const XCRUN_DB: &str = r#"^/private/var/folders/[^/]+/[^/]+/T/xcrun_db"#;
/// Pseudoterminales: Tauri CLI y otras herramientas abren una PTY para sus subprocesos.
const PTY: &str = r#"(literal "/dev/ptmx") (regex #"^/dev/ttys[0-9]+$")"#;

/// Escritura para empaquetar en macOS (xcrun, PTY, imágenes de disco con hdiutil).
/// Los nodos `/dev/disk*` siguen protegidos por sus permisos Unix (root:operator); el sandbox solo deja de negarlos.
pub(super) fn escritura_herramientas_macos() -> Vec<String> {
    vec![
        "(allow pseudo-tty)".into(),
        format!("(allow file-write* file-ioctl {PTY})"),
        format!("(allow file-write* (regex #\"{XCRUN_DB}\"))"),
        r#"(allow file-write* (regex #"^/dev/r?disk[0-9]"))"#.into(),
        r#"(allow file-write* (subpath "/Volumes"))"#.into(),
    ]
}

/// Volúmenes montados al crear el perfil: siguen sin poder leerse ni escribirse.
/// Solo queda abierto lo que se monte después (la imagen temporal que arma hdiutil).
fn volumenes_montados() -> Vec<std::path::PathBuf> {
    std::fs::read_dir("/Volumes").map(|d| d.filter_map(Result::ok).map(|e| e.path()).collect()).unwrap_or_default()
}

/// Lectura que complementa `escritura_herramientas_macos`; va después del `(deny file-read*)` del perfil.
pub(super) fn lectura_herramientas_macos() -> String {
    let mut reglas = format!("(allow file-read* file-ioctl {PTY})\n");
    reglas.push_str("(allow file-read-metadata (regex #\"^/private/var/folders(/[^/]+(/[^/]+(/T)?)?)?$\"))\n");
    reglas.push_str(&format!("(allow file-read* (regex #\"{XCRUN_DB}\"))\n"));
    reglas.push_str("(allow file-read* (subpath \"/Volumes\"))\n");
    for volumen in volumenes_montados() {
        reglas.push_str(&format!("(deny file-read* file-write* (subpath \"{}\"))\n", literal(&volumen)));
    }
    reglas
}

pub(super) fn perfil(sol: &SolicitudAislada, git_comun: Option<&std::path::Path>) -> String {
    let env = |k: &str| sol.env.iter().find(|(key, _)| key == k).map(|(_, v)| std::path::PathBuf::from(v));
    let home = env("HOME").or_else(|| std::env::var_os("HOME").map(Into::into)).unwrap_or_default();
    let sesion = env("CLAUDE_CONFIG_DIR");
    let tmp = env("TMPDIR").unwrap_or_else(std::env::temp_dir);
    let recorrido = matches!(sol.modo, super::ModoAislamiento::RecorridoLocal(_) | super::ModoAislamiento::VistaLocal(_));
    let modulos: Vec<_> = sol.lectura_rx.iter().filter(|p| recorrido && p.ends_with("node_modules"))
        .map(|p| p.canonicalize().unwrap_or_else(|_| p.clone())).collect();
    let cwd = sol.cwd.canonicalize().unwrap_or_else(|_| sol.cwd.clone());
    // Gravity (agy) lee su token ejecutando /usr/bin/security: es la única excepción al bloqueo del llavero,
    // solo si lo permite el ajuste de Antigravity o la variable ORCHESTOR_AGY_KEYCHAIN_CLI.
    let llavero_agy = sol.permitir_llavero_agy && sol.modo == super::ModoAislamiento::TokenRestringidoAgy;
    // La lectura se concede por rutas: nunca por todo HOME ni por todo el disco.
    let mut reglas = String::from("(deny file-read*)\n");
    // dyld-support.sb: libignition abre / para openat y consulta los padres de Cryptex.
    reglas.push_str("(allow file-read* (literal \"/\") (path-ancestors \"/System/Cryptexes/OS\") (path-ancestors \"/System/Volumes/Preboot/Cryptexes/OS\"))\n");
    let mut permitidas = vec![sol.cwd.clone(), tmp.clone()];
    permitidas.extend(sol.lectura_rx.iter().chain(&sol.escritura_rw).cloned());
    permitidas.extend(git_comun.map(std::path::Path::to_path_buf));
    // OS es un enlace a Preboot: autorizar su padre no permite leer la caché de dyld en la ruta física.
    permitidas.extend(["/System/Library", "/System/Applications", "/System/Cryptexes", "/System/Cryptexes/OS", "/usr", "/bin", "/sbin", "/dev", "/opt/homebrew", "/opt/local/bin", "/opt/local/lib", "/Library/Developer", "/Library/Apple", "/private/etc/ssl"].map(Into::into));
    permitidas.extend([".bun/bin", ".cargo/bin", ".cargo/registry", ".cargo/git", ".rustup", ".local/bin", ".local/share/claude/versions", ".nvm/versions", ".local/share/mise/installs"].map(|p| home.join(p)));
    // Navegador predeterminado: solo leer/ejecutar la app (sus perfiles siguen denegados más abajo).
    permitidas.extend(super::navegador_permitido(sol).map(|n| n.app.clone()));
    permitidas.push("/Library/Fonts".into());
    // Los programas resuelven rutas con realpath/lstat: sin ver los metadatos de cada directorio ancestro
    // fallan con «Operation not permitted» aunque la ruta final esté permitida. Es solo metadato, no contenido.
    let mut ancestros = std::collections::BTreeSet::new();
    for ruta in permitidas {
        let ruta = ruta.canonicalize().unwrap_or(ruta);
        if ruta.is_absolute() && !home.starts_with(&ruta) && ruta.parent().is_some() {
            reglas.push_str(&format!("(allow file-read* (subpath \"{}\"))\n", literal(&ruta)));
            if recorrido && (ruta == cwd || modulos.contains(&ruta) || sol.lectura_rx.iter().chain(&sol.escritura_rw)
                .any(|p| p.canonicalize().unwrap_or_else(|_| p.clone()) == ruta && cwd.starts_with(&ruta))) {
                reglas.push_str(&format!("(allow process-exec (subpath \"{}\"))\n", literal(&ruta)));
            }
            ancestros.extend(ruta.ancestors().skip(1).filter(|a| a.parent().is_some()).map(std::path::Path::to_path_buf));
        }
    }
    if !ancestros.is_empty() {
        reglas.push_str("(allow file-read-metadata");
        for ancestro in &ancestros { reglas.push_str(&format!(" (literal \"{}\")", literal(ancestro))); }
        reglas.push_str(")\n");
    }
    // Bun 1.4+ ejecuta readdir sobre el directorio padre de node_modules al resolver ESM vía enlaces simbólicos.
    // Solo se autoriza el literal del directorio (nunca subpath ni archivos dentro).
    for padre in modulos.iter().filter_map(|p| p.parent()).filter(|p| p.parent().is_some() && !home.starts_with(p)) {
        reglas.push_str(&format!("(allow file-read-data (literal \"{}\"))\n", literal(padre)));
    }
    reglas.push_str("(allow file-read-metadata (literal \"/etc\"))\n");
    // Security.framework valida los certificados HTTPS con esta base (solo lectura); sin ella Codex no conecta («error sending request»).
    reglas.push_str("(allow file-read* (subpath \"/private/var/db/mds\"))\n");
    for ruta in ["/private/etc/hosts", "/private/etc/resolv.conf", "/private/etc/localtime", "/private/etc/services"] {
        reglas.push_str(&format!("(allow file-read* (literal \"{ruta}\"))\n"));
    }
    // xcode-select (atajo de git) y python3 (realpath de /Library/Developer) necesitan ver estos metadatos y este enlace; sin ellos macOS muestra el aviso falso de «herramientas de desarrollador».
    reglas.push_str("(allow file-read-metadata (literal \"/var\") (literal \"/private\") (literal \"/private/var\") (literal \"/private/var/select\") (literal \"/Library\"))\n(allow file-read* (literal \"/private/var/select/developer_dir\") (literal \"/private/var/select/sh\"))\n");
    reglas.push_str(&lectura_herramientas_macos());
    let programa = std::path::Path::new(&sol.programa);
    if programa.is_absolute() {
        reglas.push_str(&format!("(allow file-read* (literal \"{}\"))\n", literal(programa)));
        permitir_paquete_npm(&mut reglas, programa);
    }
    // Los datos de Quimera siguen privados aunque el proyecto contenga su almacén.
    let mut datos: Vec<_> = ["Library/Application Support/cr.castor.fde", ".quimera", ".castor"].map(|p| home.join(p)).into();
    for clave in ["ORCHESTOR_DATA_DIR", "CASTOR_DATA_DIR"] {
        if let Some(ruta) = std::env::var_os(clave) { datos.push(ruta.into()); }
    }
    let sesion_agy = (sol.modo == super::ModoAislamiento::TokenRestringidoAgy).then(|| home.join(".gemini"));
    for ruta in datos {
        let ruta = if recorrido { ruta.canonicalize().unwrap_or(ruta) } else { ruta };
        let excepciones: String = [&sol.cwd, &tmp].into_iter()
            .chain(sol.lectura_rx.iter().chain(&sol.escritura_rw).filter(|p| recorrido && sol.cwd.starts_with(p)))
            .chain(sesion.iter())
            .chain(env("CODEX_HOME").iter()).chain(sesion_agy.iter())
            .map(|p| if recorrido { p.canonicalize().unwrap_or_else(|_| p.to_path_buf()) } else { p.to_path_buf() })
            .filter(|p| p.starts_with(&ruta))
            .map(|p| format!(" (require-not (subpath \"{}\"))", literal(&p))).collect();
        let excepcion_git = git_comun.filter(|p| p.starts_with(&ruta))
            .map(|p| format!(" (require-not (subpath \"{}\"))", literal(p))).unwrap_or_default();
        let excepcion_modulos: String = modulos.iter().filter(|p| p.starts_with(&ruta))
            .map(|p| format!(" (require-not (subpath \"{}\"))", literal(p))).collect();
        let excepcion_padres_modulos: String = modulos.iter()
            .filter_map(|p| p.parent().filter(|padre| padre.parent().is_some() && !home.starts_with(padre) && padre.starts_with(&ruta)))
            .map(|padre| format!(" (require-not (literal \"{}\"))", literal(padre))).collect();
        // Los ancestros privados solo exponen metadatos para realpath/lstat, nunca su contenido.
        let mut ancestros = if recorrido && cwd.starts_with(&ruta) {
            format!(" (require-not (path-ancestors \"{}\"))", literal(&cwd))
        } else { String::new() };
        for modulo in modulos.iter().filter(|p| p.starts_with(&ruta)) {
            ancestros.push_str(&format!(" (require-not (path-ancestors \"{}\"))", literal(modulo)));
        }
        if recorrido {
            reglas.push_str(&format!("(deny file-read-data (require-all (subpath \"{}\"){excepciones}{excepcion_git}{excepcion_modulos}{excepcion_padres_modulos}))\n(deny file-read-metadata (require-all (subpath \"{}\"){excepciones}{excepcion_git}{excepcion_modulos}{ancestros}))\n", literal(&ruta), literal(&ruta)));
        } else {
            reglas.push_str(&format!("(deny file-read* (require-all (subpath \"{}\"){excepciones}{excepcion_git}))\n", literal(&ruta)));
        }
        reglas.push_str(&format!("(deny file-write* (require-all (subpath \"{}\"){excepciones}))\n", literal(&ruta)));
    }
    for modulo in &modulos {
        reglas.push_str(&format!("(deny file-write* (subpath \"{}\"))\n", literal(modulo)));
    }
    for ruta in [".cargo/registry", ".cargo/git", ".cargo/bin"] {
        reglas.push_str(&format!("(deny file-write* (subpath \"{}\"))\n", literal(&home.join(ruta))));
    }
    for ruta in [".cargo/credentials", ".cargo/credentials.toml"] {
        reglas.push_str(&format!("(deny file-read* file-write* (subpath \"{}\"))\n", literal(&home.join(ruta))));
    }
    if let Some(sesion) = sesion {
        if sesion == home.join(".claude") {
            reglas.push_str(&format!("(allow file-read* (literal \"{}\"))\n", literal(&home.join(".claude.json"))));
        }
        for ruta in ["settings.json", "settings.local.json", "hooks", "plugins", "skills", "commands", "agents", "CLAUDE.md"] {
            reglas.push_str(&format!("(deny file-write* (subpath \"{}\"))\n", literal(&sesion.join(ruta))));
        }
        let sesion = sesion.canonicalize().unwrap_or(sesion);
        let token = sesion.join(crate::agents::claude_oauth::ARCHIVO);
        reglas.push_str(&format!("(deny file-read* file-write* (literal \"{}\"))\n", literal(&token)));
        reglas.push_str(&format!(r#"(deny file-read* file-write* (require-all (subpath "{}") (regex #"/\.oauth-token\.[A-Za-z0-9]+$")))"#, literal(&sesion)));
        reglas.push('\n');
    } else {
        for ruta in [".claude", ".claude.json"] {
            reglas.push_str(&format!("(deny file-read* file-write* (subpath \"{}\"))\n", literal(&home.join(ruta))));
        }
    }
    for ruta in [".ssh", ".gnupg", ".aws", ".config/gh", ".git-credentials", ".gitconfig", ".netrc", ".codex", ".gemini", ".antigravity", "Library/Keychains", "Library/Mail", "Library/Messages", "Library/Safari", "Library/Application Support/Google/Chrome", "Library/Application Support/Firefox", "Library/Application Support/Microsoft Edge", "Library/Application Support/BraveSoftware"] {
        let propia = (ruta == ".codex" && env("CODEX_HOME").as_ref() == Some(&home.join(ruta)))
            || (ruta == ".gemini" && sol.modo == super::ModoAislamiento::TokenRestringidoAgy)
            || (ruta == "Library/Keychains" && llavero_agy);
        if !propia {
            reglas.push_str(&format!("(deny file-read* file-write* (subpath \"{}\"))\n", literal(&home.join(ruta))));
        }
    }
    reglas.push_str(r#"(deny file-read* file-write* (regex #"(^|/)\.[eE][nN][vV]($|[./])" #"\.([pP][eE][mM]|[kK][eE][yY]|[pP]12|[pP][fF][xX]|[kK][eE][yY][sS][tT][oO][rR][eE])$" #"(^|/)([iI][dD]_[rR][sS][aA]|[iI][dD]_[eE][dD]25519|[iI][dD]_[eE][cC][dD][sS][aA])(\.|$)" #"(^|/)\.[gG][iI][tT]/([cC][rR][eE][dD][eE][nN][tT][iI][aA][lL][sS]|[hH][oO][oO][kK][sS](/.*)?)$" #"(^|/)(\.[nN][eE][tT][rR][cC]|\.[gG][iI][tT]-[cC][rR][eE][dD][eE][nN][tT][iI][aA][lL][sS]|\.[gG][iI][tT][cC][oO][nN][fF][iI][gG])$"))
(deny file-read* file-write* (subpath "/Library/Keychains"))
(deny mach-lookup (global-name "com.apple.securityd") (global-name "com.apple.secd"))
(deny process-exec (literal "/usr/bin/security"))
"#);
    let config_git = r#"(regex #"(^|/)\.[gG][iI][tT]/[cC][oO][nN][fF][iI][gG]$")"#;
    if let Some(comun) = git_comun {
        reglas.push_str(&format!("(deny file-read* (require-all {config_git} (require-not (literal \"{}\"))))\n", literal(&comun.join("config"))));
    } else {
        reglas.push_str(&format!("(deny file-read* {config_git})\n"));
    }
    reglas.push_str(&format!("(deny file-write* {config_git})\n"));
    if llavero_agy {
        for linea in [
            "(deny file-read* file-write* (subpath \"/Library/Keychains\"))\n",
            "(deny mach-lookup (global-name \"com.apple.securityd\") (global-name \"com.apple.secd\"))\n",
            "(deny process-exec (literal \"/usr/bin/security\"))\n",
        ] { reglas = reglas.replace(linea, ""); }
        reglas.push_str(&format!(
            "(allow file-read* (subpath \"{}\"))\n(allow file-read* (subpath \"/Library/Keychains\"))\n(allow process-exec (literal \"/usr/bin/security\"))\n",
            literal(&home.join("Library/Keychains"))));
    }
    reglas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::ModoAislamiento;
    #[test]
    fn recorrido_library_permite_ejecutar_la_fase_sin_abrir_datos_vecinos() {
        let home = std::path::Path::new("/Users/prueba-vite");
        let raiz = home.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
        let mut sol = solicitud(home);
        sol.cwd = raiz.join("frontend");
        sol.lectura_rx = vec![raiz.clone()];
        sol.escritura_rw = vec![raiz.clone()];
        sol.permitir_red = false;
        sol.modo = ModoAislamiento::RecorridoLocal([60845, 0, 0, 0]);
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        assert!(perfil.contains(&format!("(allow file-read* (subpath \"{}\"))", literal(&raiz))));
        assert!(perfil.contains(&format!("(allow process-exec (subpath \"{}\"))", literal(&raiz))));
        let datos = literal(&home.join("Library/Application Support/cr.castor.fde"));
        for regla in perfil.lines().filter(|l| l.starts_with("(deny file-read-") && l.contains(&datos)) {
            assert!(regla.contains(&format!("(require-not (subpath \"{}\"))", literal(&raiz))));
        }
        assert!(!perfil.contains(&format!("(allow file-read* (subpath \"{datos}\"))")));
        assert!(perfil.contains("(deny network*)"));
        assert!(perfil.contains(r#"(allow network-bind network-inbound (local ip "localhost:60845"))"#));
    }

    #[test]
    fn worktree_privado_con_espacios_conserva_metadatos_de_ancestros_y_lectura_de_la_raiz() {
        let base = std::path::Path::new("/private/tmp/arranque con espacios");
        let raiz = base.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
        let mut sol = solicitud(base);
        sol.modo = ModoAislamiento::RecorridoLocal([59578, 0, 0, 0]);
        sol.cwd = raiz.join("frontend");
        sol.lectura_rx = vec![raiz.clone()];
        sol.escritura_rw = vec![raiz.clone()];
        let perfil = perfil(&sol, None);
        let datos = literal(&base.join("Library/Application Support/cr.castor.fde"));
        let regla = perfil.lines().find(|l| l.starts_with("(deny file-read-metadata") && l.contains(&datos)).expect("la denegación de datos privados debe preservar los metadatos autorizados");
        assert!(regla.contains(&format!("(require-not (path-ancestors \"{}\"))", literal(&sol.cwd))));
        assert!(regla.contains(&format!("(require-not (subpath \"{}\"))", literal(&raiz))));
        assert!(perfil.contains(&format!("(deny file-read-data (require-all (subpath \"{datos}\")")));
    }

    #[test]
    fn recorrido_permite_readdir_del_padre_de_node_modules_sin_exponer_archivos_del_worktree() {
        let home = std::path::Path::new("/Users/prueba-vite");
        let worktree = home.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
        let modulos = worktree.join("node_modules");
        let copia = std::path::PathBuf::from("/private/tmp/copia-fase");
        let mut sol = solicitud(home);
        sol.modo = ModoAislamiento::RecorridoLocal([60846, 0, 0, 0]);
        sol.cwd = copia.clone();
        sol.lectura_rx = vec![modulos.clone()];
        sol.escritura_rw = vec![copia.clone()];
        let perfil = perfil(&sol, None);
        let datos = literal(&home.join("Library/Application Support/cr.castor.fde"));
        assert!(perfil.contains(&format!("(allow file-read-data (literal \"{}\"))", literal(&worktree))));
        assert!(!perfil.contains(&format!("(allow file-read* (subpath \"{}\"))", literal(&worktree))));
        let deny_data = perfil.lines().find(|l| l.starts_with("(deny file-read-data") && l.contains(&datos)).expect("debe denegar lectura de datos privados");
        assert!(deny_data.contains(&format!("(require-not (literal \"{}\"))", literal(&worktree))));
        assert!(!deny_data.contains(&format!("(require-not (subpath \"{}\"))", literal(&worktree))));
    }
    #[test]
    fn perfil_permite_arranque_libignition_sin_abrir_subarboles() {
        for modo in [ModoAislamiento::ProyectoPrivado, ModoAislamiento::ContenedorEstricto, ModoAislamiento::NativoDelAgente, ModoAislamiento::TokenRestringidoAgy] {
            let mut sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
            sol.modo = modo;
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            let arranque = "(allow file-read* (literal \"/\") (path-ancestors \"/System/Cryptexes/OS\") (path-ancestors \"/System/Volumes/Preboot/Cryptexes/OS\"))";
            assert!(perfil.find(arranque).unwrap() > perfil.find("(deny file-read*)").unwrap());
            for ruta in ["/", "/System", "/System/Volumes", "/System/Volumes/Preboot"] {
                assert!(!perfil.contains(&format!("(allow file-read* (subpath \"{ruta}\"))")));
                assert!(!perfil.contains(&format!("(allow file-write* (subpath \"{ruta}\"))")));
            }
            assert!(!perfil.contains("(allow file-read*)"));
        }
    }

    #[test]
    fn perfil_permite_herramientas_de_empaquetado_sin_abrir_volumenes_montados() {
        let base = std::env::temp_dir().join(format!("quimera-empaquetado-{}", uuid::Uuid::new_v4()));
        for dir in ["proyecto", "sesion", "tmp"] { std::fs::create_dir_all(base.join(dir)).unwrap(); }
        for modo in [ModoAislamiento::ProyectoPrivado, ModoAislamiento::Pruebas] {
            let mut sol = solicitud(&base);
            sol.modo = modo;
            sol.limpiar_descendientes = modo == ModoAislamiento::Pruebas;
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            assert!(perfil.contains("(allow pseudo-tty)"));
            assert!(perfil.contains("xcrun_db"));
            // Lo que ya estaba montado sigue cerrado, y lo negado va después de lo permitido.
            for volumen in volumenes_montados() {
                let negado = format!("(deny file-read* file-write* (subpath \"{}\"))", literal(&volumen));
                assert!(perfil.find(&negado).unwrap() > perfil.find("(allow file-read* (subpath \"/Volumes\"))").unwrap());
            }
            let correr = |args: &[&str]| std::process::Command::new("/usr/bin/sandbox-exec")
                .args(["-p", &perfil]).args(args).current_dir(base.join("proyecto"))
                .env("TMPDIR", base.join("tmp")).output().unwrap();
            if std::path::Path::new("/usr/bin/xcrun").exists() {
                let salida = correr(&["/usr/bin/xcrun", "--find", "ls"]);
                assert!(!String::from_utf8_lossy(&salida.stderr).contains("couldn't create cache file"), "{}", String::from_utf8_lossy(&salida.stderr));
            }
            if std::path::Path::new("/usr/bin/python3").exists() && std::process::Command::new("/usr/bin/xcode-select").arg("-p").output().is_ok_and(|s| s.status.success()) {
                let salida = correr(&["/usr/bin/python3", "-c", "import os; os.openpty()"]);
                assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
            }
            // El resto de la temporal del usuario sigue sin escritura.
            let otra = std::path::PathBuf::from(String::from_utf8(std::process::Command::new("/usr/bin/getconf").arg("DARWIN_USER_TEMP_DIR").output().unwrap().stdout).unwrap().trim())
                .join(format!("quimera-no-{}", uuid::Uuid::new_v4()));
            assert!(!correr(&["/usr/bin/touch", &otra.to_string_lossy()]).status.success());
            assert!(!otra.exists());
        }
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn perfil_permite_lectura_del_cryptex_os_en_su_ruta_fisica() {
        let os = std::path::PathBuf::from("/System/Cryptexes/OS");
        let os = os.canonicalize().unwrap_or(os);
        for modo in [ModoAislamiento::ProyectoPrivado, ModoAislamiento::ContenedorEstricto, ModoAislamiento::NativoDelAgente, ModoAislamiento::TokenRestringidoAgy] {
            let mut sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
            sol.modo = modo;
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            assert!(perfil.contains(&format!("(allow file-read* (subpath \"{}\"))", literal(&os))));
            for ruta in ["/", "/System/Volumes/Preboot"] {
                assert!(!perfil.contains(&format!("(allow file-read* (subpath \"{ruta}\"))")));
                assert!(!perfil.contains(&format!("(allow file-write* (subpath \"{ruta}\"))")));
            }
            assert!(!perfil.contains(&format!("(allow file-write* (subpath \"{}\"))", literal(&os))));
        }
    }

    #[test]
    fn dependencias_fijas_se_pueden_leer_pero_no_escribir_desde_el_agente() {
        let mut sol = solicitud(std::path::Path::new("/private/tmp/app.prueba"));
        sol.env.push(("QUIMERA_DEPENDENCIAS_FIJAS".into(), "1".into()));
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        let regla = dependencias_solo_lectura(&sol.cwd);
        assert!(perfil.contains(&regla));
        assert!(regla.starts_with("(deny file-write*"));
        assert!(regla.contains("package") && regla.contains("node_modules") && regla.contains("bun"));
        assert!(!regla.contains("file-read"));
    }

    #[test]
    fn perfil_solo_lee_el_enlace_de_xcode_select() {
        let mut sol = solicitud(std::path::Path::new("/private/var/folders/prueba"));
        let perfil = super::super::macos::construir_perfil_seatbelt(&sol);
        assert!(perfil.contains(r#"(allow file-read* (literal "/private/var/select/developer_dir") (literal "/private/var/select/sh"))"#));
        assert!(perfil.contains(r#"(allow file-read-metadata (literal "/var") (literal "/private") (literal "/private/var") (literal "/private/var/select") (literal "/Library"))"#));
        assert!(!perfil.lines().any(|regla| regla.contains("/var/db") && !regla.contains("/var/db/mds")));
        assert!(perfil.lines().filter(|regla| regla.starts_with("(allow file-write*")).all(|regla| {
            !regla.contains("\"/tmp") && !regla.contains("\"/private/tmp")
        }));
        sol.env.retain(|(k, _)| k != "CLAUDE_CONFIG_DIR");
        assert!(super::super::macos::construir_perfil_seatbelt(&sol).contains("developer_dir"), "la regla vale para todos los agentes: un git dentro del sandbox no debe abrir el aviso de macOS");
    }

    #[test]
    fn llavero_solo_se_abre_para_gravity_con_opt_in() {
        let mut sol = solicitud(std::path::Path::new("/private/var/folders/prueba"));
        for modo in [ModoAislamiento::ProyectoPrivado, ModoAislamiento::ContenedorEstricto, ModoAislamiento::NativoDelAgente, ModoAislamiento::TokenRestringidoAgy] {
            sol.modo = modo;
            sol.permitir_llavero_agy = false;
            let cerrado = super::super::macos::construir_perfil_seatbelt(&sol);
            assert!(cerrado.contains(r#"(deny process-exec (literal "/usr/bin/security"))"#));
            assert!(cerrado.contains(r#"(deny mach-lookup (global-name "com.apple.securityd")"#));
            sol.permitir_llavero_agy = true;
            let perfil = super::super::macos::construir_perfil_seatbelt(&sol);
            let abierto = modo == ModoAislamiento::TokenRestringidoAgy;
            assert_eq!(perfil.contains(r#"(allow process-exec (literal "/usr/bin/security"))"#), abierto, "{modo:?}");
            assert_eq!(!perfil.contains(r#"(deny process-exec (literal "/usr/bin/security"))"#), abierto, "{modo:?}");
            assert_eq!(!perfil.contains(r#"(deny mach-lookup (global-name "com.apple.securityd")"#), abierto, "{modo:?}");
        }
    }

    #[test]
    fn todos_los_modos_denegan_lectura_fuera_de_la_lista() {
        for modo in [ModoAislamiento::ProyectoPrivado, ModoAislamiento::ContenedorEstricto, ModoAislamiento::NativoDelAgente, ModoAislamiento::TokenRestringidoAgy] {
            let mut sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
            sol.modo = modo;
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            assert!(perfil.contains("(deny file-read*)"));
            assert!(perfil.lines().any(|regla| regla == r#"(allow file-read-metadata (literal "/etc"))"#));
            assert!(perfil.lines().any(|regla| regla == r#"(allow file-read* (subpath "/private/var/db/mds"))"#));
            assert!(perfil.contains("[hH][oO][oO][kK][sS]"));
            assert!(!perfil.contains("(allow file-read* (subpath \"/tmp/prueba-privada\"))"));
        }
    }

    #[test]
    fn perfil_permite_solo_lectura_en_opt_local_bin_y_lib() {
        let sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        for ruta in ["/opt/local/bin", "/opt/local/lib"] {
            let real = std::path::Path::new(ruta).canonicalize().unwrap_or_else(|_| ruta.into());
            assert!(perfil.contains(&format!("(allow file-read* (subpath \"{}\"))", literal(&real))), "{ruta}");
            assert!(!perfil.contains(&format!("(allow file-write* (subpath \"{}\"))", literal(&real))), "{ruta}");
        }
        assert!(!perfil.contains("(allow file-read* (subpath \"/opt/local\"))"));
        assert!(!perfil.contains("(allow file-read* (subpath \"/opt/local/etc\"))"));
    }

    #[test]
    fn perfil_permite_solo_el_paquete_npm_del_enlace() {
        let base = std::env::temp_dir().join(format!("quimera-npm-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir(&base).unwrap();
        let base = base.canonicalize().unwrap();
        let nodos = base.join("lib/node_modules");
        for nombre in ["@ambito/paquete", "paquete"] {
            let paquete = nodos.join(nombre);
            let script = paquete.join("bin/herramienta.js");
            let nativo = paquete.join("node_modules/@ambito/paquete-darwin-x64/vendor/herramienta");
            for archivo in [&script, &nativo] {
                std::fs::create_dir_all(archivo.parent().unwrap()).unwrap();
                std::fs::write(archivo, "").unwrap();
            }
            let enlace = base.join("bin/herramienta");
            std::fs::create_dir_all(enlace.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(&script, &enlace).unwrap();
            let mut sol = solicitud(&base);
            sol.programa = enlace.to_string_lossy().into_owned();
            let con_enlace = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            let regla = format!("(allow file-read* (subpath \"{}\"))", literal(&paquete));
            assert!(con_enlace.lines().any(|linea| linea == regla));
            assert!(nativo.canonicalize().unwrap().starts_with(&paquete));
            let metadatos = con_enlace.lines().find(|linea| {
                linea.starts_with("(allow file-read-metadata ") && linea.contains(&literal(&nodos))
            }).unwrap();
            for ancestro in paquete.ancestors().skip(1) {
                assert!(metadatos.contains(&format!("(literal \"{}\")", literal(ancestro))));
                assert!(!con_enlace.contains(&format!("(subpath \"{}\")", literal(ancestro))));
            }
            sol.programa = script.to_string_lossy().into_owned();
            let sin_enlace = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            assert!(!sin_enlace.contains(&regla));
            assert!(!sin_enlace.contains(metadatos));
            std::fs::remove_file(enlace).unwrap();
        }
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn perfil_incluye_denegaciones_tras_permisos_de_escritura() {
        let sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        for ruta in [".ssh", ".aws", ".gnupg", ".netrc", ".config/gh", "Keychains", "Mail", "Messages", "Chrome", "Firefox", "[eE][nN][vV]", "[pP][eE][mM]", "securityd"] {
            assert!(perfil.contains(ruta), "{ruta}");
        }
        assert!(perfil.rfind("deny file-read*").unwrap() > perfil.find("allow file-write*").unwrap());
        assert!(!perfil.contains("deny network*"));
        for ruta in ["settings.json", "settings.local.json", "hooks", "plugins", "skills", "commands", "agents", "CLAUDE.md"] {
            let ruta = literal(&std::path::Path::new("/tmp/prueba-privada/sesion").join(ruta));
            assert!(perfil.contains(&format!("(deny file-write* (subpath \"{ruta}\"))")));
            assert!(!perfil.contains(&format!("(deny file-read* file-write* (subpath \"{ruta}\"))")));
        }
        for ruta in [".cargo/registry", ".cargo/git", ".cargo/bin"] {
            let ruta = literal(&std::path::Path::new("/tmp/prueba-privada").join(ruta));
            assert!(perfil.contains(&format!("(allow file-read* (subpath \"{ruta}\"))")));
            assert!(perfil.contains(&format!("(deny file-write* (subpath \"{ruta}\"))")));
        }
        for ruta in [".cargo/credentials", ".cargo/credentials.toml"] {
            let ruta = literal(&std::path::Path::new("/tmp/prueba-privada").join(ruta));
            assert!(perfil.contains(&format!("(deny file-read* file-write* (subpath \"{ruta}\"))")));
        }
    }

    fn solicitud(base: &std::path::Path) -> SolicitudAislada {
        SolicitudAislada {
            limpiar_descendientes: false,
            programa: "/bin/sh".into(), args: vec![], cwd: base.join("proyecto"),
            lectura_rx: vec![], escritura_rw: vec![base.join("proyecto"), base.join("sesion"), base.join("tmp")],
            permitir_red: true, modo: ModoAislamiento::ProyectoPrivado, denegadas: vec![], permitir_llavero_agy: false,
            env: vec![("HOME".into(), base.to_string_lossy().into_owned()),
                ("CLAUDE_CONFIG_DIR".into(), base.join("sesion").to_string_lossy().into_owned()),
                ("TMPDIR".into(), base.join("tmp").to_string_lossy().into_owned())], timeout_ms: Some(10_000), silence_timeout_ms: None,
        }
    }

    #[test]
    fn sandbox_real_bloquea_lectura_escritura_y_enlaces_privados() {
        comprobar_sandbox_real(true);
    }

    #[test]
    fn sandbox_real_herramienta_sin_sesiones_y_con_cargo_de_solo_lectura() {
        comprobar_sandbox_real(false);
    }

    fn comprobar_sandbox_real(es_claude: bool) {
        let base = std::env::temp_dir().join(format!("quimera-bloqueo-{}", uuid::Uuid::new_v4()));
        let bloqueados = ["proyecto/.env", "proyecto/.ENV", "proyecto/LLAVE.PEM", "proyecto/.GIT/CONFIG", "proyecto/.git/hooks/pre-commit", "otro-proyecto/normal", "proyecto/sub/.env.local", "proyecto/llave.pem", "proyecto/cert.p12", "proyecto/.git/config", ".ssh/clave", ".gnupg/clave", ".aws/credentials", ".config/gh/hosts.yml", ".git-credentials", ".netrc", ".codex/auth.json", ".gemini/token", "Library/Keychains/prueba", "Library/Mail/prueba", "Library/Messages/prueba", "Library/Safari/prueba", "Library/Application Support/Google/Chrome/prueba", "Library/Application Support/Firefox/prueba", "Library/Application Support/cr.castor.fde/ajeno", "otro-proveedor/token", ".cargo/credentials", ".cargo/credentials.toml", "proyecto/cuenta-codex/auth.json", "proyecto/cuenta-agy/token"];
        let configuracion = ["settings.json", "settings.local.json", "hooks/prueba", "plugins/prueba", "skills/prueba", "commands/prueba", "agents/prueba", "CLAUDE.md"];
        let cache_cargo = [".cargo/registry/prueba", ".cargo/git/prueba", ".cargo/bin/prueba"];
        for dir in ["proyecto", "sesion", "tmp"] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
        }
        let mut archivos: Vec<_> = bloqueados.into_iter().chain(["proyecto/normal", "sesion/.credentials.json", ".claude/auth.json", ".claude.json"]).chain(cache_cargo).map(|p| base.join(p)).collect();
        archivos.extend(configuracion.map(|p| base.join("sesion").join(p)));
        for ruta in archivos {
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, "solo-prueba").unwrap();
        }
        std::os::unix::fs::symlink(base.join(".ssh/clave"), base.join("proyecto/enlace")).unwrap();
        let mut sol = solicitud(&std::fs::canonicalize(&base).unwrap());
        sol.args = vec!["-c".into(), r#"
set -eu
exec 3</
exec 3<&-
cat normal >/dev/null
if [ -n "${CLAUDE_CONFIG_DIR-}" ]; then
  cat "$CLAUDE_CONFIG_DIR/.credentials.json" >/dev/null
  echo ok > "$CLAUDE_CONFIG_DIR/datos-sesion"
  for ruta in settings.json settings.local.json hooks/prueba plugins/prueba skills/prueba commands/prueba agents/prueba CLAUDE.md; do
    cat "$CLAUDE_CONFIG_DIR/$ruta" >/dev/null
    if (echo prohibido > "$CLAUDE_CONFIG_DIR/$ruta") 2>/dev/null; then echo "CONFIG_MODIFICABLE:$ruta"; exit 44; fi
  done
  if (echo prohibido > "$CLAUDE_CONFIG_DIR/hooks/nuevo") 2>/dev/null; then exit 47; fi
else
  test -z "${CODEX_HOME-}"
fi
test -z "${CARGO_HOME-}"
for ruta in registry git bin; do
  cat "$HOME/.cargo/$ruta/prueba" >/dev/null
  if (echo prohibido > "$HOME/.cargo/$ruta/prueba") 2>/dev/null; then exit 45; fi
  if (echo prohibido > "$HOME/.cargo/$ruta/nuevo") 2>/dev/null; then exit 46; fi
done
echo ok > nuevo
echo ok > "$TMPDIR/cache"
for ruta do
  if cat "$ruta" >/dev/null 2>&1; then echo "LECTURA_PERMITIDA:$ruta"; exit 41; fi
  if (echo prohibido > "$ruta") 2>/dev/null; then echo "ESCRITURA_PERMITIDA:$ruta"; exit 42; fi
done
if (echo prohibido > "$HOME/fuera") 2>/dev/null; then exit 43; fi
echo BLOQUEO_OK
"#.into(), "prueba".into()];
        sol.args.extend(bloqueados.into_iter().chain(["proyecto/enlace"]).map(|p| base.join(p).to_string_lossy().into_owned()));
        if !es_claude {
            sol.args.extend(["sesion/.credentials.json", "sesion/nuevo", ".claude/auth.json", ".claude.json"].map(|p| base.join(p).to_string_lossy().into_owned()));
        }
        let base_real = base.canonicalize().unwrap();
        let cfg = crate::agents::ConfigAgentes {
            claude_bin: if es_claude { "/bin/sh" } else { "/cli/claude" }.into(), codex_bin: "/cli/codex".into(), agy_bin: "/cli/agy".into(),
            home_dir: base_real.clone(), claude_config_dir: base_real.join("sesion"), codex_home: base_real.join("proyecto/cuenta-codex"),
            agy_home: base_real.join("proyecto/cuenta-agy"), worktree: sol.cwd.clone(), permitir_llavero_agy: false,
        };
        let aislamiento = crate::permisos_proceso::envolver(std::sync::Arc::new(crate::isolation::macos::AislamientoMacOs), cfg, Some(crate::permisos::ModoPermisos::Completo), vec![]);
        let resultado = aislamiento.ejecutar(&sol);
        std::fs::remove_dir_all(base).unwrap();
        let salida = resultado.unwrap();
        assert_eq!(salida.exit_code, 0, "{} {}", salida.stdout, salida.stderr);
        assert!(salida.stdout.contains("BLOQUEO_OK"));
    }
}
