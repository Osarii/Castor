//! Lista de bloqueo Seatbelt de mejor esfuerzo, sin recorrer el proyecto.
// shortcut: las credenciales fuera de estas rutas y la sesión propia siguen accesibles; ampliar la lista ante nuevos casos.
use super::SolicitudAislada;

fn literal(ruta: &std::path::Path) -> String {
    ruta.to_string_lossy().replace('\\', "\\\\").replace('"', "\\\"")
}

pub(super) fn perfil(sol: &SolicitudAislada) -> String {
    let env = |k: &str| sol.env.iter().find(|(key, _)| key == k).map(|(_, v)| std::path::PathBuf::from(v));
    let home = env("HOME").unwrap_or_default();
    let sesion = env("CLAUDE_CONFIG_DIR").unwrap_or_else(|| home.join(".claude"));
    let tmp = env("TMPDIR").unwrap_or_else(|| sol.cwd.clone());
    let config = if sesion == home.join(".claude") {
        format!(" (require-not (literal \"{}\"))", literal(&home.join(".claude.json")))
    } else { String::new() };
    let runtime: String = [".bun/bin", ".cargo/bin", ".rustup", ".local/bin", ".local/share/claude/versions", ".nvm/versions", ".local/share/mise/installs"].iter()
        .map(|ruta| format!(" (require-not (subpath \"{}\"))", literal(&home.join(ruta))))
        .collect();
    // Se bloquea el resto del hogar, incluidos otros proyectos, proveedores y datos de Quimera.
    let mut reglas = String::new();
    let mut privados = vec![home.clone()];
    privados.extend(["Library/Application Support/cr.castor.fde", ".quimera", ".castor"].map(|p| home.join(p)));
    for clave in ["ORCHESTOR_DATA_DIR", "CASTOR_DATA_DIR"] {
        if let Some(ruta) = std::env::var_os(clave) { privados.push(ruta.into()); }
    }
    for privado in privados {
        let excepciones: String = [&sol.cwd, &sesion, &tmp].into_iter().filter(|p| p.starts_with(&privado))
            .map(|p| format!(" (require-not (subpath \"{}\"))", literal(p))).collect();
        reglas.push_str(&format!(
            "(deny file-read* file-write* (require-all (subpath \"{}\"){excepciones}{config} (require-not (literal \"{}\")){runtime}))\n",
            literal(&privado), literal(std::path::Path::new(&sol.programa))
        ));
    }
    for ruta in [".ssh", ".gnupg", ".aws", ".config/gh", ".git-credentials", ".gitconfig", ".netrc", ".codex", ".gemini", ".antigravity", "Library/Keychains", "Library/Mail", "Library/Messages", "Library/Safari", "Library/Application Support/Google/Chrome", "Library/Application Support/Firefox", "Library/Application Support/Microsoft Edge", "Library/Application Support/BraveSoftware"] {
        reglas.push_str(&format!("(deny file-read* file-write* (subpath \"{}\"))\n", literal(&home.join(ruta))));
    }
    reglas.push_str(r#"(deny file-read* file-write* (regex #"(^|/)\.env($|[./])" #"\.(pem|key|p12|pfx|keystore)$" #"(^|/)(id_rsa|id_ed25519|id_ecdsa)(\.|$)" #"(^|/)\.git/(config|credentials)$" #"(^|/)(\.netrc|\.git-credentials|\.gitconfig)$"))
(deny file-read* file-write* (subpath "/Library/Keychains"))
(deny mach-lookup (global-name "com.apple.securityd") (global-name "com.apple.secd"))
(deny process-exec (literal "/usr/bin/security"))
"#);
    reglas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::{Aislamiento, ModoAislamiento};
    #[test]
    fn perfil_incluye_denegaciones_tras_permisos_de_escritura() {
        let sol = solicitud(std::path::Path::new("/tmp/prueba-privada"));
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        for ruta in [".ssh", ".aws", ".gnupg", ".netrc", ".config/gh", "Keychains", "Mail", "Messages", "Chrome", "Firefox", "\\.env", "pem|key", "securityd"] {
            assert!(perfil.contains(ruta), "{ruta}");
        }
        assert!(perfil.rfind("deny file-read*").unwrap() > perfil.find("allow file-write*").unwrap());
        assert!(!perfil.contains("deny network*"));
    }

    fn solicitud(base: &std::path::Path) -> SolicitudAislada {
        SolicitudAislada {
            programa: "/bin/sh".into(), args: vec![], cwd: base.join("proyecto"),
            lectura_rx: vec![], escritura_rw: vec![base.join("proyecto"), base.join("sesion"), base.join("tmp")],
            permitir_red: true, modo: ModoAislamiento::ProyectoPrivado, permitir_llavero_agy: false,
            env: vec![("HOME".into(), base.to_string_lossy().into_owned()),
                ("CLAUDE_CONFIG_DIR".into(), base.join("sesion").to_string_lossy().into_owned()),
                ("TMPDIR".into(), base.join("tmp").to_string_lossy().into_owned())], timeout_ms: Some(10_000),
        }
    }

    #[test]
    fn sandbox_real_bloquea_lectura_escritura_y_enlaces_privados() {
        let base = std::env::temp_dir().join(format!("quimera-bloqueo-{}", uuid::Uuid::new_v4()));
        let bloqueados = ["proyecto/.env", "proyecto/sub/.env.local", "proyecto/llave.pem", "proyecto/cert.p12", "proyecto/.git/config", ".ssh/clave", ".gnupg/clave", ".aws/credentials", ".config/gh/hosts.yml", ".git-credentials", ".netrc", ".codex/auth.json", ".gemini/token", "Library/Keychains/prueba", "Library/Mail/prueba", "Library/Messages/prueba", "Library/Safari/prueba", "Library/Application Support/Google/Chrome/prueba", "Library/Application Support/Firefox/prueba", "Library/Application Support/cr.castor.fde/ajeno", "otro-proveedor/token"];
        for dir in ["proyecto", "sesion", "tmp"] {
            std::fs::create_dir_all(base.join(dir)).unwrap();
        }
        for ruta in bloqueados.into_iter().chain(["proyecto/normal", "sesion/auth.json"]) {
            let ruta = base.join(ruta);
            std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            std::fs::write(ruta, "solo-prueba").unwrap();
        }
        std::os::unix::fs::symlink(base.join(".ssh/clave"), base.join("proyecto/enlace")).unwrap();
        let mut sol = solicitud(&std::fs::canonicalize(&base).unwrap());
        sol.args = vec!["-c".into(), r#"
set -eu
cat normal >/dev/null
cat "$CLAUDE_CONFIG_DIR/auth.json" >/dev/null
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
        let resultado = crate::isolation::macos::AislamientoMacOs.ejecutar(&sol);
        std::fs::remove_dir_all(base).unwrap();
        let salida = resultado.unwrap();
        assert_eq!(salida.exit_code, 0, "{} {}", salida.stdout, salida.stderr);
        assert!(salida.stdout.contains("BLOQUEO_OK"));
    }
}
