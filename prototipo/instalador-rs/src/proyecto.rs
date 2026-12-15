use crate::{OpcionesInstalacion, ResultadoInstalacion, git};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Dependencia {
    pub nombre: String,
    pub version: String,
    #[serde(default)]
    pub desarrollo: bool,
    /// "npm" o "cargo"; vacío en planes antiguos o si el agente no lo declara.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ecosistema: String,
}

/// Crates habituales que no existen (o son otra cosa) en el registro de Bun.
const CRATES_CONOCIDOS: &[&str] = &["tauri", "tauri-build", "serde", "serde_json", "serde_yaml", "serde_derive",
    "tempfile", "tokio", "anyhow", "thiserror", "reqwest", "rusqlite", "sqlx", "axum", "walkdir", "rayon"];

impl Dependencia {
    pub fn es_cargo(&self) -> bool {
        match self.ecosistema.as_str() {
            "cargo" => true,
            "" => CRATES_CONOCIDOS.contains(&self.nombre.as_str()) || self.nombre.starts_with("tauri-plugin-"),
            _ => false,
        }
    }
}

fn manifiesto_cargo(raiz: &Path) -> Result<Option<&'static str>, String> {
    for ruta in ["src-tauri/Cargo.toml", "Cargo.toml"] {
        if git::ruta_sin_enlaces(raiz, ruta)?.is_file() { return Ok(Some(ruta)); }
    }
    Ok(None)
}

/// Librerías de Rust que no se pueden instalar porque el proyecto no tiene `Cargo.toml`.
pub fn dependencias_omitidas(repo: &Path, deps: &[Dependencia]) -> Result<Vec<String>, String> {
    if manifiesto_cargo(&git::raiz_repo(repo)?)?.is_some() { return Ok(Vec::new()); }
    Ok(deps.iter().filter(|d| d.es_cargo()).map(|d| d.nombre.clone()).collect())
}

/// `cargo add` sin caracteres de shell: nombre validado y solo el primer número del rango.
fn comando_cargo_add(manifiesto: &str, d: &Dependencia) -> String {
    let version = d.version.split_whitespace().next().unwrap_or("")
        .trim_start_matches(['^', '~', '>', '<', '=']);
    let version = version.split(".*").next().unwrap_or("").split(".x").next().unwrap_or("");
    let paquete = if version.starts_with(|c: char| c.is_ascii_digit()) { format!("{}@{version}", d.nombre) } else { d.nombre.clone() };
    let mut comando = format!("cargo add --manifest-path {manifiesto} {paquete}");
    if d.desarrollo { comando.push_str(" --dev"); }
    if d.nombre == "tauri-build" { comando.push_str(" --build"); }
    if d.nombre == "serde" { comando.push_str(" --features derive"); }
    comando
}

pub fn validar_dependencias(deps: &[Dependencia]) -> Result<(), String> {
    if deps.len() > 300 { return Err("El plan supera 300 dependencias.".into()); }
    let mut nombres = BTreeSet::new();
    for d in deps {
        let segmento = |s: &str| !s.is_empty() && s.len() <= 214
            && s.as_bytes()[0].is_ascii_alphanumeric()
            && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b"-._".contains(&b));
        let nombre = if let Some(scope) = d.nombre.strip_prefix('@') {
            scope.split_once('/').is_some_and(|(a,b)| segmento(a) && segmento(b))
        } else { segmento(&d.nombre) };
        // Solo rangos numéricos de registro, nunca etiquetas ejecutables, URL o alias.
        let version = rango_valido(&d.version);
        let ecosistema = matches!(d.ecosistema.as_str(), "" | "npm" | "cargo");
        let nombre = nombre && !(d.es_cargo() && d.nombre.contains(['@', '.']));
        if !ecosistema || !nombre || !version || !nombres.insert((d.es_cargo(), &d.nombre)) {
            return Err(format!("Dependencia inválida: {} ({}). Usa un paquete de registro con versión o rango, sin URL, rutas ni scripts.", d.nombre, d.version));
        }
    }
    Ok(())
}

fn rango_valido(rango: &str) -> bool {
    if rango.is_empty() || rango.len() > 128 || rango.contains(['\n', '\r']) { return false; }
    rango.split("||").all(|alternativa| {
        let tokens: Vec<_> = alternativa.split_whitespace().collect();
        !tokens.is_empty() && tokens.iter().enumerate().all(|(i, t)| {
            if *t == "-" { return i > 0 && i + 1 < tokens.len(); }
            let t = t.trim_start_matches(['^', '~', '>', '<', '=']);
            let (base, resto) = t.split_once(['-', '+']).unwrap_or((t, ""));
            !base.is_empty() && base.split('.').all(|n| !n.is_empty() && (n == "*" || n == "x" || n == "X" || n.bytes().all(|b| b.is_ascii_digit())))
                && resto.bytes().all(|b| b.is_ascii_alphanumeric() || b".-+".contains(&b))
        })
    })
}

/// Actualiza el manifiesto e instala en una sola transacción y un commit propio.
/// Sin dependencias ni manifiesto, conserva los proyectos que no usan gestor.
pub fn instalar_proyecto(repo: &Path, deps: &[Dependencia], opciones: &OpcionesInstalacion) -> Result<Option<ResultadoInstalacion>, String> {
    validar_dependencias(deps)?;
    let raiz = git::raiz_repo(repo)?;
    if !git::estado_cambios(&raiz)?.is_empty() { return Err("Guarda los cambios del proyecto antes de instalar dependencias.".into()); }
    let manifiesto = git::ruta_sin_enlaces(&raiz, "package.json")?;
    // Rust va por Cargo. Sin Cargo.toml se omite: `dependencias_omitidas` permite avisarlo antes.
    let ruta_cargo = manifiesto_cargo(&raiz)?;
    let crates: Vec<&Dependencia> = deps.iter().filter(|d| d.es_cargo() && ruta_cargo.is_some()).collect();
    let paquetes: Vec<Dependencia> = deps.iter().filter(|d| !d.es_cargo()).cloned().collect();
    let deps = paquetes.as_slice();
    let tocar_paquetes = !deps.is_empty() || manifiesto.exists();
    if !tocar_paquetes && crates.is_empty() {
        return crate::planificar(&raiz)?.map(|p| crate::instalar(&raiz, &p, opciones)).transpose();
    }
    let anterior = fs::read(&manifiesto).ok();
    let mut valor: Value = match &anterior {
        Some(bytes) => serde_json::from_slice(bytes).map_err(|e| format!("package.json no es válido: {e}"))?,
        None => json!({"name":"quimera-app","version":"0.1.0","private":true,"type":"module","packageManager":"bun@1.3.0"}),
    };
    if !valor.is_object() { return Err("package.json debe ser un objeto.".into()); }
    for d in deps {
        let campo = if d.desarrollo { "devDependencies" } else { "dependencies" };
        let otro = if d.desarrollo { "dependencies" } else { "devDependencies" };
        if let Some(obj) = valor.get_mut(otro).and_then(Value::as_object_mut) { obj.remove(&d.nombre); }
        let obj = valor.as_object_mut().unwrap().entry(campo).or_insert(json!({}));
        obj.as_object_mut().ok_or("Las dependencias del manifiesto deben ser un objeto")?.insert(d.nombre.clone(), json!(d.version));
    }
    let scripts = valor.as_object_mut().unwrap().entry("scripts").or_insert(json!({}));
    let scripts = scripts.as_object_mut().ok_or("Los scripts del manifiesto deben ser un objeto")?;
    scripts.entry("test").or_insert(json!("bun test"));
    scripts.entry("quimera:dev").or_insert(json!("bun --bun arranque.ts"));
    if deps.iter().any(|d| d.nombre == "vite") {
        scripts.entry("dev").or_insert(json!("bun --bun ./node_modules/.bin/vite --host 127.0.0.1 --port ${PORT:-5173}"));
        scripts.entry("build").or_insert(json!("bun --bun ./node_modules/.bin/vite build"));
    } else if deps.iter().any(|d| d.nombre == "next") {
        scripts.entry("dev").or_insert(json!("bun --bun ./node_modules/.bin/next dev --hostname 127.0.0.1 --port ${PORT:-3000}"));
        scripts.entry("build").or_insert(json!("bun --bun ./node_modules/.bin/next build"));
    } else if anterior.is_none() {
        scripts.entry("dev").or_insert(json!("bun --watch src/index.ts"));
    }
    let bytes = serde_json::to_vec_pretty(&valor).map_err(|e| e.to_string())?;
    let resultado = (|| {
        let mut manifiestos: Vec<String> = Vec::new();
        if tocar_paquetes {
            fs::write(&manifiesto, bytes).map_err(|e| e.to_string())?;
            manifiestos.push("package.json".into());
        }
        if let (Some(ruta), false) = (ruta_cargo, crates.is_empty()) {
            agregar_crates(&raiz, ruta, &crates, opciones)?;
            manifiestos.push(ruta.into());
        }
        let plan = crate::planificar(&raiz)?.ok_or("No hay un gestor compatible para las dependencias del plan")?;
        crate::instalar_interno(&raiz, &plan, opciones, &manifiestos).map(Some)
    })();
    if resultado.is_err() {
        git::revertir_cambios(&raiz, &git::estado_cambios(&raiz)?)?;
        match anterior { Some(bytes) => fs::write(manifiesto, bytes).map_err(|e| e.to_string())?, None => { let _ = fs::remove_file(manifiesto); } }
    }
    resultado
}

fn agregar_crates(raiz: &Path, manifiesto: &str, crates: &[&Dependencia], opciones: &OpcionesInstalacion) -> Result<(), String> {
    // `cargo add` también toca el lockfile; se restaura y `cargo fetch` lo resuelve en la instalación.
    let locks = ["Cargo.lock".to_owned(), manifiesto.replace("Cargo.toml", "Cargo.lock")];
    let previos: Vec<_> = locks.iter().map(|r| (raiz.join(r), fs::read(raiz.join(r)).ok())).collect();
    for d in crates {
        let salida = opciones.ejecutar(&crate::ComandoInstalacion {
            ecosistema: "Cargo".into(), repo: raiz.to_path_buf(), carpeta: String::new(),
            comando: comando_cargo_add(manifiesto, d),
        })?;
        if !salida.exito {
            return Err(format!("Falló la instalación de Cargo ({}): {}", d.nombre, salida.stderr.trim()));
        }
    }
    for (ruta, bytes) in previos {
        match bytes {
            Some(bytes) => fs::write(ruta, bytes).map_err(|e| e.to_string())?,
            None => { let _ = fs::remove_file(ruta); }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paquetes_del_plan_solo_admiten_registro() {
        for (nombre, version) in [("react", "^19.0.0"), ("@types/react", ">=18 <20"), ("zod", "3.24.1")] {
            validar_dependencias(&[Dependencia { nombre: nombre.into(), version: version.into(), desarrollo: false, ecosistema: String::new() }]).unwrap();
        }
        for (nombre, version) in [("git+https://x", "1"), ("zod", "git+https://x"), ("zod", "file:../x"), ("zod", "1; touch x"), ("../x", "1"), ("zod", "https://x")] {
            assert!(validar_dependencias(&[Dependencia { nombre: nombre.into(), version: version.into(), desarrollo: false, ecosistema: String::new() }]).is_err());
        }
    }

    #[test]
    fn scripts_base_de_vite_ejecutan_con_bun_sin_depender_de_node() {
        use crate::{ComandoInstalacion, EjecutorComando, SalidaComando};
        struct EjecutorLock;
        impl EjecutorComando for EjecutorLock {
            fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
                fs::write(c.repo.join("bun.lock"), "{}\n").map_err(|e| e.to_string())?;
                Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
            }
        }
        let repo = std::env::temp_dir().join(format!(
            "instalador-vite-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git").arg("-C").arg(&repo).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "init"]);
        let deps = [Dependencia { nombre: "vite".into(), version: "^7.0.0".into(), desarrollo: true, ecosistema: String::new() }];
        instalar_proyecto(&repo, &deps, &OpcionesInstalacion::con_ejecutor(EjecutorLock)).unwrap();
        let pkg: Value = serde_json::from_slice(&fs::read(repo.join("package.json")).unwrap()).unwrap();
        assert_eq!(pkg["scripts"]["dev"], "bun --bun ./node_modules/.bin/vite --host 127.0.0.1 --port ${PORT:-5173}");
        assert_eq!(pkg["scripts"]["build"], "bun --bun ./node_modules/.bin/vite build");
        assert_eq!(pkg["scripts"]["test"], "bun test");
        assert_eq!(pkg["scripts"]["quimera:dev"], "bun --bun arranque.ts");
        let _ = fs::remove_dir_all(&repo);
    }

    fn dep(nombre: &str, version: &str, ecosistema: &str) -> Dependencia {
        Dependencia { nombre: nombre.into(), version: version.into(), desarrollo: false, ecosistema: ecosistema.into() }
    }

    /// Repositorio Git temporal y un ejecutor que anota los comandos sin descargar nada.
    fn instalar_en(archivos: &[(&str, &str)], deps: &[Dependencia]) -> (std::path::PathBuf, Vec<String>, Vec<String>) {
        use crate::{ComandoInstalacion, EjecutorComando, SalidaComando};
        use std::sync::{Arc, Mutex};
        struct Anota(Arc<Mutex<Vec<String>>>);
        impl EjecutorComando for Anota {
            fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
                self.0.lock().unwrap().push(c.comando.clone());
                if c.comando.starts_with("cargo add") {
                    let ruta = c.repo.join("src-tauri/Cargo.toml");
                    let previo = fs::read_to_string(&ruta).unwrap();
                    fs::write(ruta, format!("{previo}# {}\n", c.comando)).unwrap();
                }
                Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
            }
        }
        static CUENTA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let repo = std::env::temp_dir().join(format!("instalador-cargo-{}-{}", std::process::id(),
            CUENTA.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
        let _ = fs::remove_dir_all(&repo);
        fs::create_dir_all(&repo).unwrap();
        for (ruta, texto) in archivos {
            fs::create_dir_all(repo.join(ruta).parent().unwrap()).unwrap();
            fs::write(repo.join(ruta), texto).unwrap();
        }
        let git = |args: &[&str]| {
            let out = std::process::Command::new("git").arg("-C").arg(&repo).args(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
        };
        git(&["init", "-q", "-b", "main"]);
        git(&["add", "-A"]);
        git(&["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-q", "--allow-empty", "-m", "init"]);
        let comandos = Arc::new(Mutex::new(Vec::new()));
        let omitidas = dependencias_omitidas(&repo, deps).unwrap();
        instalar_proyecto(&repo, deps, &OpcionesInstalacion::con_ejecutor(Anota(comandos.clone()))).unwrap();
        let comandos = comandos.lock().unwrap().clone();
        (repo, comandos, omitidas)
    }

    #[test]
    fn rust_va_por_cargo_y_nunca_llega_a_package_json() {
        let toml = "[package]\nname=\"a\"\nversion=\"0.1.0\"\n";
        let (repo, comandos, omitidas) = instalar_en(
            &[("src-tauri/Cargo.toml", toml), ("package.json", "{}")],
            &[dep("tauri", "^2", "cargo"), dep("serde", ">=1 <2", ""), dep("tauri-build", "2", "cargo"), dep("zod", "^3", "npm")],
        );
        assert!(omitidas.is_empty());
        let pkg = fs::read_to_string(repo.join("package.json")).unwrap();
        assert!(pkg.contains("zod") && !pkg.contains("serde") && !pkg.contains("tauri"));
        assert!(comandos.contains(&"cargo add --manifest-path src-tauri/Cargo.toml tauri@2".into()), "{comandos:?}");
        assert!(comandos.contains(&"cargo add --manifest-path src-tauri/Cargo.toml serde@1 --features derive".into()));
        assert!(comandos.iter().any(|c| c.ends_with("tauri-build@2 --build")));
        let _ = fs::remove_dir_all(repo);
    }

    #[test]
    fn sin_cargo_toml_las_librerias_de_rust_se_omiten_con_aviso() {
        let (repo, comandos, omitidas) = instalar_en(&[],
            &["tauri", "tauri-build", "serde", "serde_json", "tempfile", "tauri-plugin-notification"].map(|n| dep(n, "1", "")));
        assert_eq!(omitidas.len(), 6);
        assert!(comandos.is_empty(), "{comandos:?}");
        assert!(!repo.join("package.json").exists());
        let _ = fs::remove_dir_all(repo);
    }
}
