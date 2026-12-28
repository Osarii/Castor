use crate::{OpcionesInstalacion, ProyectoCargo, ResultadoInstalacion, git};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, io::Write, path::{Path, PathBuf}};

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

/// Herramientas de Cargo que no pertenecen al manifiesto de la aplicación.
pub fn dependencias_omitidas(deps: &[Dependencia]) -> Vec<String> {
    deps.iter().filter(|d| d.es_cargo() && d.nombre == "tauri-cli").map(|d| d.nombre.clone()).collect()
}

/// `cargo add` sin caracteres de shell: nombre validado y solo el primer número del rango.
fn comando_cargo_add(manifiesto: &str, d: &Dependencia) -> String {
    let version = d.version.split_whitespace().next().unwrap_or("")
        .trim_start_matches(['^', '~', '>', '<', '=']);
    let version = version.split(".*").next().unwrap_or("").split(".x").next().unwrap_or("");
    let paquete = if version.starts_with(|c: char| c.is_ascii_digit()) { format!("{}@{version}", d.nombre) } else { d.nombre.clone() };
    let manifiesto = escapar_argumento_cargo(manifiesto);
    let mut comando = format!("cargo add --manifest-path {manifiesto} {paquete}");
    if d.nombre == "tauri-build" { comando.push_str(" --build"); }
    else if d.desarrollo { comando.push_str(" --dev"); }
    if d.nombre == "serde" { comando.push_str(" --features derive"); }
    comando
}

fn escapar_argumento_cargo(ruta: &str) -> String {
    if ruta.bytes().all(|c| c.is_ascii_alphanumeric() || b"/-._".contains(&c)) {
        return ruta.to_owned();
    }
    #[cfg(not(windows))]
    { format!("'{}'", ruta.replace('\'', "'\\''")) }
    #[cfg(windows)]
    { format!(r#""{ruta}""#) }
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
    let cargo = deps.iter().any(Dependencia::es_cargo)
        .then(|| ProyectoCargo::desde_fases(std::iter::empty::<[&str; 0]>()));
    instalar_proyecto_con_cargo(repo, deps, cargo.as_ref(), opciones)
}

pub fn instalar_proyecto_con_cargo(
    repo: &Path, deps: &[Dependencia], cargo: Option<&ProyectoCargo>, opciones: &OpcionesInstalacion,
) -> Result<Option<ResultadoInstalacion>, String> {
    validar_dependencias(deps)?;
    let raiz = git::raiz_repo(repo)?;
    if !git::estado_cambios(&raiz)?.is_empty() { return Err("Guarda los cambios del proyecto antes de instalar dependencias.".into()); }
    let manifiesto = git::ruta_sin_enlaces(&raiz, "package.json")?;
    let ruta_cargo = cargo.map(|c| c.manifiesto_existente(&raiz)).transpose()?.flatten();
    let cargo_nuevo = cargo.filter(|_| ruta_cargo.is_none());
    let crates: Vec<_> = deps.iter().filter(|d| d.es_cargo() && d.nombre != "tauri-cli").collect();
    let paquetes: Vec<Dependencia> = deps.iter().filter(|d| !d.es_cargo()).cloned().collect();
    let deps = paquetes.as_slice();
    let tocar_paquetes = !deps.is_empty() || manifiesto.exists();
    if !tocar_paquetes && crates.is_empty() && cargo_nuevo.is_none() {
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
    let base_cargo = cargo.filter(|_| cargo_nuevo.is_some() || !crates.is_empty())
        .map(|_| Ok::<_, String>((git::head_sha(&raiz)?, git::rama_actual(&raiz)?))).transpose()?;
    let mut manifiesto_cargo_previo = None;
    let mut lock_previo = None;
    let mut exclude_previo = None;
    let mut creados = Vec::new();
    let resultado = (|| {
        let mut manifiestos: Vec<String> = Vec::new();
        let mut cargo_modificado = cargo_nuevo.map(|_| "Cargo.toml");
        if tocar_paquetes {
            fs::write(&manifiesto, bytes).map_err(|e| e.to_string())?;
            manifiestos.push("package.json".into());
        }
        if let (Some(ruta), false) = (&ruta_cargo, crates.is_empty()) {
            let archivo = git::ruta_sin_enlaces(&raiz, ruta)?;
            let previo = fs::read(&archivo).map_err(|e| e.to_string())?;
            let (archivo, previo) = manifiesto_cargo_previo.insert((archivo, previo));
            agregar_crates(&raiz, ruta, &crates, opciones)?;
            if fs::read(archivo).map_err(|e| e.to_string())? != *previo {
                manifiestos.push(ruta.clone());
                cargo_modificado = Some(ruta.as_str());
            }
        }
        if let Some(cargo) = cargo_nuevo {
            for (ruta, contenido) in cargo.archivos_nuevos(&raiz, crates.iter().any(|d| d.nombre == "tauri-build"))? {
                let destino = git::ruta_sin_enlaces(&raiz, &ruta)?;
                if ruta.split('/').any(|p| p.eq_ignore_ascii_case(".git")) {
                    return Err(format!("Ruta reservada para Cargo: {ruta}"));
                }
                fs::create_dir_all(destino.parent().unwrap()).map_err(|e| e.to_string())?;
                let mut archivo = fs::OpenOptions::new().write(true).create_new(true).open(&destino)
                    .map_err(|e| format!("No se pudo crear {ruta}: {e}"))?;
                creados.push(destino);
                archivo.write_all(contenido.as_bytes()).map_err(|e| e.to_string())?;
                manifiestos.push(ruta);
            }
            // El catálogo debe ver el workspace y sus archivos aunque el usuario los ignore.
            let mut agregar = vec!["add", "--force", "--"];
            agregar.extend(manifiestos.iter().filter(|p| p.as_str() != "package.json").map(String::as_str));
            git::git_crudo(&raiz, &agregar)?;
            for (ruta, tauri) in cargo.crates() {
                let dependencias: Vec<_> = crates.iter().copied()
                    .filter(|d| tauri || !matches!(d.nombre.as_str(), "tauri" | "tauri-build")).collect();
                agregar_crates(&raiz, &ruta, &dependencias, opciones)?;
            }
        }
        let mut plan = crate::planificar(&raiz)?.ok_or("No hay un gestor compatible para las dependencias del plan")?;
        let lock_cargo = if let Some(manifiesto) = cargo_modificado {
            let paso = plan.pasos.iter_mut()
                .filter(|p| p.ecosistema == "Cargo" && Path::new(manifiesto).starts_with(&p.carpeta))
                .max_by_key(|p| p.carpeta.len())
                .ok_or("No se encontró el paso Cargo del manifiesto modificado")?;
            // Fiber prueba en otros worktrees que comparten la caché normal de Cargo,
            // igual que cargo add. La caché local del instalador se queda en este árbol.
            let comando = paso.comando.strip_suffix(" --locked").unwrap_or(&paso.comando);
            let prefijo = comando.strip_suffix(r#"CARGO_HOME="$PWD/.quimera-deps/cargo" cargo fetch"#)
                .ok_or("Comando Cargo inesperado en el plan de instalación")?;
            paso.comando = format!("{prefijo}cargo fetch");
            let lock = if paso.carpeta.is_empty() { "Cargo.lock".into() } else { format!("{}/Cargo.lock", paso.carpeta) };
            lock_previo = Some(guardar_archivo(git::ruta_sin_enlaces(&raiz, &lock)?)?);
            exclude_previo = Some(guardar_archivo(git::ruta_info_exclude(&raiz)?)?);
            Some(lock)
        } else {
            None
        };
        crate::instalar_interno(&raiz, &plan, opciones, &manifiestos, lock_cargo.as_deref()).map(Some)
    })();
    if resultado.is_err() {
        if let Some((head, rama)) = base_cargo {
            git::restaurar_head_y_rama(&raiz, &head, rama.as_deref())?;
        } else {
            git::revertir_cambios(&raiz, &git::estado_cambios(&raiz)?)?;
        }
        // También limpia archivos nuevos que el .gitignore del proyecto puede ocultar.
        for destino in creados {
            quitar_archivo_nuevo(&destino)?;
        }
        if let Some(lock) = lock_previo {
            restaurar_archivo(lock)?;
        }
        if let Some((archivo, previo)) = manifiesto_cargo_previo {
            fs::write(archivo, previo).map_err(|e| e.to_string())?;
        }
        match anterior { Some(bytes) => fs::write(manifiesto, bytes).map_err(|e| e.to_string())?, None => { let _ = fs::remove_file(manifiesto); } }
        if let Some(exclude) = exclude_previo {
            restaurar_archivo(exclude)?;
            // Limpia también los archivos que las exclusiones temporales ocultaron.
            git::revertir_cambios(&raiz, &git::estado_cambios(&raiz)?)?;
        }
    }
    resultado
}

fn guardar_archivo(ruta: PathBuf) -> Result<(PathBuf, Option<Vec<u8>>), String> {
    match fs::read(&ruta) {
        Ok(bytes) => Ok((ruta, Some(bytes))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((ruta, None)),
        Err(e) => Err(format!("No se pudo leer {}: {e}", ruta.display())),
    }
}

fn restaurar_archivo((ruta, previo): (PathBuf, Option<Vec<u8>>)) -> Result<(), String> {
    match previo {
        Some(bytes) => fs::write(&ruta, bytes).map_err(|e| format!("No se pudo restaurar {}: {e}", ruta.display())),
        None => quitar_archivo_nuevo(&ruta),
    }
}

fn quitar_archivo_nuevo(ruta: &Path) -> Result<(), String> {
    match fs::remove_file(ruta) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("No se pudo limpiar {}: {e}", ruta.display())),
    }
}

fn agregar_crates(raiz: &Path, manifiesto: &str, crates: &[&Dependencia], opciones: &OpcionesInstalacion) -> Result<(), String> {
    #[cfg(windows)]
    if manifiesto.contains(['"', '%', '!', '\r', '\n']) {
        return Err(format!("Ruta incompatible con Cargo: {manifiesto}"));
    }
    // `cargo add` también toca el lockfile; se restaura y `cargo fetch` lo resuelve en la instalación.
    if crates.is_empty() { return Ok(()); }
    let previos = Path::new(manifiesto).ancestors().skip(1).map(|dir| {
        let lock = dir.join("Cargo.lock");
        guardar_archivo(git::ruta_sin_enlaces(raiz, &lock.to_string_lossy())?)
    }).collect::<Result<Vec<_>, _>>()?;
    let resultado = (|| {
        for d in crates {
            let salida = opciones.ejecutar(&crate::ComandoInstalacion {
                ecosistema: "Cargo".into(), repo: raiz.to_path_buf(), carpeta: String::new(),
                comando: comando_cargo_add(manifiesto, d),
            })?;
            if !salida.exito {
                return Err(format!("Falló la instalación de Cargo ({}): {}", d.nombre, crate::detalle_fallo(&salida, "Cargo")));
            }
        }
        Ok(())
    })();
    for previo in previos {
        restaurar_archivo(previo)?;
    }
    resultado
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

    fn repo_temporal(archivos: &[(&str, &str)]) -> std::path::PathBuf {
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
        repo
    }

    /// Repositorio Git temporal y un ejecutor que anota los comandos sin descargar nada.
    fn instalar_en(
        archivos: &[(&str, &str)], deps: &[Dependencia], cargo: Option<&ProyectoCargo>, fallar_fetch: bool,
    ) -> (std::path::PathBuf, Vec<String>, Result<Option<ResultadoInstalacion>, String>) {
        use crate::{ComandoInstalacion, EjecutorComando, SalidaComando};
        use std::sync::{Arc, Mutex};
        struct Anota {
            comandos: Arc<Mutex<Vec<String>>>,
            fallar_fetch: bool,
            locks: Vec<(PathBuf, String)>,
        }
        impl EjecutorComando for Anota {
            fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
                self.comandos.lock().unwrap().push(c.comando.clone());
                if c.comando.starts_with("cargo add") {
                    let manifiesto = c.comando.split_whitespace().nth(3).unwrap();
                    let ruta = c.repo.join(manifiesto);
                    let previo = fs::read_to_string(&ruta).unwrap();
                    fs::write(&ruta, format!("{previo}# {}\n", c.comando)).unwrap();
                    fs::write(ruta.with_file_name("Cargo.lock"), "resuelto por cargo add").unwrap();
                }
                let fetch = c.comando == "cargo fetch" || c.comando.ends_with(" && cargo fetch");
                let falla = self.fallar_fetch && fetch;
                if fetch {
                    for (ruta, esperado) in &self.locks {
                        assert_eq!(&fs::read_to_string(ruta).unwrap(), esperado);
                    }
                    let lock = if falla { "incompleto" } else { "resuelto\n" };
                    fs::write(c.repo.join(&c.carpeta).join("Cargo.lock"), lock).unwrap();
                }
                Ok(SalidaComando {
                    exito: !falla, codigo: Some(i32::from(falla)), stdout: String::new(),
                    stderr: if falla {
                        "warning: unused build dependency tauri-build\nerror: Registro inaccesible\n\nCaused by:\n  tiempo agotado".into()
                    } else { String::new() },
                })
            }
        }
        let repo = repo_temporal(archivos);
        let exclude = git::ruta_info_exclude(&repo).unwrap();
        let exclude_antes = fs::read(&exclude).ok();
        let comandos = Arc::new(Mutex::new(Vec::new()));
        let locks = archivos.iter().filter(|(ruta, _)| Path::new(ruta).ends_with("Cargo.lock"))
            .map(|(ruta, bytes)| (repo.join(ruta), (*bytes).to_owned())).collect();
        let opciones = OpcionesInstalacion::con_ejecutor(Anota { comandos: comandos.clone(), fallar_fetch, locks });
        let resultado = match cargo {
            Some(cargo) => instalar_proyecto_con_cargo(&repo, deps, Some(cargo), &opciones),
            None => instalar_proyecto(&repo, deps, &opciones),
        };
        if fallar_fetch {
            assert_eq!(fs::read(exclude).ok(), exclude_antes);
        }
        let comandos = comandos.lock().unwrap().clone();
        (repo, comandos, resultado)
    }

    const TOML_EXISTENTE: &str = "[package]\nname = \"app\"\nversion = \"0.1.0\"\n";
    const LOCK_EXISTENTE: &str = "version = 4\n";

    fn comprobar_fetch_despues_de_agregar(manifiesto: &str, lock: &str, fetch: &str) {
        for ignorar in ["", lock] {
            let (repo, comandos, resultado) = instalar_en(
                &[(manifiesto, TOML_EXISTENTE), (lock, LOCK_EXISTENTE), (".gitignore", ignorar)],
                &[dep("itoa", "1", "cargo")], None, false,
            );
            assert_eq!(comandos, [format!("cargo add --manifest-path {manifiesto} itoa@1"), fetch.into()]);
            let resultado = resultado.unwrap().unwrap();
            assert_eq!(resultado.lockfiles, [lock]);
            assert_eq!(git::git_crudo(&repo, &["show", &format!("HEAD:{lock}")]).unwrap(), "resuelto\n");
            fs::remove_dir_all(repo).unwrap();
        }
    }

    #[test]
    fn segundo_plan_instala_en_cargo_existente() {
        comprobar_fetch_despues_de_agregar("Cargo.toml", "Cargo.lock", "cargo fetch");
    }

    #[test]
    fn segundo_plan_instala_en_src_tauri_sin_workspace() {
        comprobar_fetch_despues_de_agregar(
            "src-tauri/Cargo.toml", "src-tauri/Cargo.lock", "cd './src-tauri' && cargo fetch",
        );
    }

    #[test]
    fn plan_sin_crates_nuevas_conserva_locked() {
        let cargo = ProyectoCargo::desde_fases([["src/lib.rs"]]);
        let repo = repo_temporal(&[("Cargo.toml", TOML_EXISTENTE), ("Cargo.lock", LOCK_EXISTENTE)]);
        // El lock pertenece al primer plan y el segundo solo debe descargarlo.
        let head = git::head_sha(&repo).unwrap();
        git::registrar_instalacion(&repo, &head).unwrap();
        struct Verifica;
        impl crate::EjecutorComando for Verifica {
            fn ejecutar(&self, c: &crate::ComandoInstalacion) -> Result<crate::SalidaComando, String> {
                assert_eq!(c.comando, r#"CARGO_HOME="$PWD/.quimera-deps/cargo" cargo fetch --locked"#);
                assert_eq!(fs::read_to_string(c.repo.join("Cargo.lock")).unwrap(), LOCK_EXISTENTE);
                Ok(crate::SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
            }
        }
        let resultado = instalar_proyecto_con_cargo(
            &repo, &[], Some(&cargo), &OpcionesInstalacion::con_ejecutor(Verifica),
        ).unwrap().unwrap();
        assert!(resultado.commit.is_none());
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn fetch_fallido_revierte_cargo_existente_con_lock_versionado_o_ignorado() {
        for ignorar in ["", "Cargo.lock\n"] {
            let (repo, comandos, resultado) = instalar_en(
                &[("Cargo.toml", TOML_EXISTENTE), ("Cargo.lock", LOCK_EXISTENTE), (".gitignore", ignorar)],
                &[dep("itoa", "1", "cargo")], None, true,
            );
            assert_eq!(comandos, ["cargo add --manifest-path Cargo.toml itoa@1", "cargo fetch"]);
            let error = resultado.unwrap_err();
            assert!(error.starts_with("Falló la instalación de Cargo: error: Registro inaccesible"), "{error}");
            assert!(error.contains("warning: unused build dependency tauri-build"));
            assert!(error.contains("Caused by:\n  tiempo agotado"));
            assert_eq!(fs::read_to_string(repo.join("Cargo.toml")).unwrap(), TOML_EXISTENTE);
            assert_eq!(fs::read_to_string(repo.join("Cargo.lock")).unwrap(), LOCK_EXISTENTE);
            assert!(git::estado_cambios(&repo).unwrap().is_empty());
            assert_eq!(git::git_trim(&repo, &["log", "-1", "--format=%s"]).unwrap(), "init");
            assert_eq!(git::rama_actual(&repo).unwrap().as_deref(), Some("refs/heads/main"));
            assert_eq!(
                git::git_trim(&repo, &["ls-files", "--", "Cargo.lock"]).unwrap(),
                if ignorar.is_empty() { "Cargo.lock" } else { "" },
            );
            fs::remove_dir_all(repo).unwrap();
        }
    }

    #[test]
    fn rust_va_por_cargo_y_nunca_llega_a_package_json() {
        let toml = "[package]\nname=\"a\"\nversion=\"0.1.0\"\n";
        let (repo, comandos, resultado) = instalar_en(
            &[("src-tauri/Cargo.toml", toml), ("package.json", "{}")],
            &[dep("tauri", "^2", "cargo"), dep("serde", ">=1 <2", ""), dep("tauri-build", "2", "cargo"), dep("zod", "^3", "npm")],
            None, false,
        );
        resultado.unwrap();
        let pkg = fs::read_to_string(repo.join("package.json")).unwrap();
        assert!(pkg.contains("zod") && !pkg.contains("serde") && !pkg.contains("tauri"));
        assert!(comandos.contains(&"cargo add --manifest-path src-tauri/Cargo.toml tauri@2".into()), "{comandos:?}");
        assert!(comandos.contains(&"cargo add --manifest-path src-tauri/Cargo.toml serde@1 --features derive".into()));
        assert!(comandos.iter().any(|c| c.ends_with("tauri-build@2 --build")));
        let _ = fs::remove_dir_all(repo);
    }

    #[test]
    fn sin_cargo_toml_crea_una_crate_y_omite_la_cli() {
        let deps = [dep("serde", "1", "cargo"), dep("tauri-cli", "2", "cargo")];
        let (repo, comandos, resultado) = instalar_en(&[], &deps, None, false);
        resultado.unwrap();
        assert_eq!(dependencias_omitidas(&deps), ["tauri-cli"]);
        assert_eq!(comandos, [
            "cargo add --manifest-path Cargo.toml serde@1 --features derive", "cargo fetch",
        ]);
        assert!(repo.join("Cargo.toml").is_file());
        assert!(repo.join("src/lib.rs").is_file());
        assert!(!repo.join("package.json").exists());
        let _ = fs::remove_dir_all(&repo);
    }

    #[test]
    fn reparte_las_crates_y_genera_el_build_de_tauri_si_no_esta_en_el_plan() {
        let cargo = ProyectoCargo::desde_fases([
            ["src/lib.rs", "tests/raiz.rs"],
            ["nativa/tauri.conf.json", "nativa/src/main.rs"],
            ["servidor/src/lib.rs", "servidor/tests/http.rs"],
        ]);
        let deps = [
            dep("tauri", "2", "cargo"),
            Dependencia { desarrollo: true, ..dep("tauri-build", "2", "cargo") },
            dep("serde", "1", "cargo"),
            Dependencia { desarrollo: true, ..dep("tempfile", "3", "cargo") },
        ];
        let (repo, comandos, resultado) = instalar_en(
            &[("nativa/src/main.rs", "fn main() {}")], &deps, Some(&cargo), false,
        );
        resultado.unwrap();
        assert_eq!(comandos, [
            "cargo add --manifest-path Cargo.toml serde@1 --features derive",
            "cargo add --manifest-path Cargo.toml tempfile@3 --dev",
            "cargo add --manifest-path nativa/Cargo.toml tauri@2",
            "cargo add --manifest-path nativa/Cargo.toml tauri-build@2 --build",
            "cargo add --manifest-path nativa/Cargo.toml serde@1 --features derive",
            "cargo add --manifest-path nativa/Cargo.toml tempfile@3 --dev",
            "cargo add --manifest-path servidor/Cargo.toml serde@1 --features derive",
            "cargo add --manifest-path servidor/Cargo.toml tempfile@3 --dev",
            "cargo fetch",
        ]);
        assert!(fs::read_to_string(repo.join("Cargo.toml")).unwrap()
            .contains(r#"default-members = [".","nativa","servidor"]"#));
        assert!(fs::read_to_string(repo.join("nativa/build.rs")).unwrap().contains("tauri_build::build()"));
        assert!(!repo.join("nativa/src/lib.rs").exists());
        assert!(repo.join("servidor/src/lib.rs").is_file());
        assert_eq!(git::git_crudo(&repo, &["show", "HEAD:nativa/src/main.rs"]).unwrap(), "fn main() {}");
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn fetch_fallido_revierte_workspace_targets_y_lockfiles_incluso_ignorados() {
        let cargo = ProyectoCargo::desde_fases([["src-tauri/src/lib.rs"], ["servidor/src/lib.rs"]]);
        let (repo, _, resultado) = instalar_en(
            &[(".gitignore", "Cargo.lock\nsrc-tauri/\n")], &[], Some(&cargo), true,
        );
        assert!(resultado.unwrap_err().contains("Registro inaccesible"));
        for ruta in ["Cargo.toml", "Cargo.lock", "src-tauri/Cargo.toml", "src-tauri/src/lib.rs",
            "servidor/Cargo.toml", "servidor/src/lib.rs"] {
            assert!(!repo.join(ruta).exists(), "{ruta}");
        }
        assert!(git::estado_cambios(&repo).unwrap().is_empty());
        assert_eq!(git::git_crudo(&repo, &["log", "-1", "--format=%s"]).unwrap().trim(), "init");
        fs::remove_dir_all(repo).unwrap();
    }


    #[test]
    #[ignore = "Descarga itoa del registro de Cargo y verifica su uso offline en un worktree nuevo"]
    fn descarga_crates_para_los_worktrees_de_las_fases() {
        let repo = repo_temporal(&[(".gitignore", "target/\n"), ("servidor/src/lib.rs",
            "#[test] fn formatea() { assert_eq!(itoa::Buffer::new().format(42), \"42\"); }")]);
        let cargo = ProyectoCargo::desde_fases([["servidor/src/lib.rs"]]);
        instalar_proyecto_con_cargo(&repo, &[dep("itoa", "1", "cargo")], Some(&cargo), &OpcionesInstalacion::default()).unwrap();
        let candidato = repo.with_extension("fase");
        git::git_crudo(&repo, &["worktree", "add", "--detach", candidato.to_str().unwrap(), "HEAD"]).unwrap();
        let salida = std::process::Command::new(env!("CARGO"))
            .args(["test", "--offline", "--locked"]).current_dir(&candidato).output().unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
        git::git_crudo(&repo, &["worktree", "remove", candidato.to_str().unwrap()]).unwrap();
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    #[ignore = "Descarga itoa y ryu en dos planes y los prueba offline en un worktree nuevo"]
    fn descarga_crates_del_segundo_plan_para_los_worktrees_de_las_fases() {
        let repo = repo_temporal(&[(".gitignore", "target/\n"), ("servidor/src/lib.rs", r#"
#[test]
fn formatea() {
    assert_eq!(itoa::Buffer::new().format(42), "42");
    assert_eq!(ryu::Buffer::new().format(1.5), "1.5");
}
"#)]);
        let cargo = ProyectoCargo::desde_fases([["servidor/src/lib.rs"]]);
        let opciones = OpcionesInstalacion::default();
        instalar_proyecto_con_cargo(&repo, &[dep("itoa", "1", "cargo")], Some(&cargo), &opciones).unwrap();
        let lock_primero = fs::read_to_string(repo.join("Cargo.lock")).unwrap();
        let resultado = instalar_proyecto_con_cargo(
            &repo, &[dep("ryu", "1", "cargo")], Some(&cargo), &opciones,
        ).unwrap().unwrap();
        assert_eq!(resultado.lockfiles, ["Cargo.lock"]);
        let lock = git::git_crudo(&repo, &["show", "HEAD:Cargo.lock"]).unwrap();
        assert!(lock.contains(lock_primero.split("[[package]]").find(|p| p.contains("name = \"itoa\"")).unwrap()));
        assert!(lock.contains("name = \"ryu\""));

        let candidato = repo.with_extension("fase");
        git::git_crudo(&repo, &["worktree", "add", "--detach", candidato.to_str().unwrap(), "HEAD"]).unwrap();
        let salida = std::process::Command::new(env!("CARGO"))
            .args(["test", "--offline", "--locked"]).current_dir(&candidato).output().unwrap();
        git::git_crudo(&repo, &["worktree", "remove", candidato.to_str().unwrap()]).unwrap();
        fs::remove_dir_all(repo).unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    }

    #[test]
    #[ignore = "Descarga itoa al regenerar un lock ajeno y lo prueba offline en un worktree nuevo"]
    fn descarga_crates_del_lock_ajeno_para_los_worktrees_de_las_fases() {
        let repo = repo_temporal(&[
            (".gitignore", "target/\n"),
            ("Cargo.toml", "[package]\nname = \"prueba\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\nitoa = \"1\"\n"),
            ("src/lib.rs", r#"#[test] fn formatea() { assert_eq!(itoa::Buffer::new().format(42), "42"); }"#),
        ]);
        for args in [&["generate-lockfile"][..], &["update", "-p", "itoa", "--precise", "1.0.5"]] {
            let salida = std::process::Command::new(env!("CARGO"))
                .args(args).env_remove("CARGO_HOME").current_dir(&repo).output().unwrap();
            assert!(salida.status.success(), "{args:?}: {}", String::from_utf8_lossy(&salida.stderr));
        }
        let itoa_viejo = "name = \"itoa\"\nversion = \"1.0.5\"";
        assert!(fs::read_to_string(repo.join("Cargo.lock")).unwrap().contains(itoa_viejo));
        git::git_crudo(&repo, &["add", "Cargo.lock"]).unwrap();
        git::git_crudo(&repo, &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-m", "lock ajeno"]).unwrap();

        let cargo = ProyectoCargo::desde_fases([["src/lib.rs"]]);
        let resultado = instalar_proyecto_con_cargo(
            &repo, &[], Some(&cargo), &OpcionesInstalacion::default(),
        ).unwrap().unwrap();
        assert_eq!(resultado.lockfiles, ["Cargo.lock"]);
        let lock = git::git_crudo(&repo, &["show", "HEAD:Cargo.lock"]).unwrap();
        assert!(lock.contains("name = \"itoa\"") && !lock.contains(itoa_viejo));

        let candidato = repo.with_extension("fase");
        git::git_crudo(&repo, &["worktree", "add", "--detach", candidato.to_str().unwrap(), "HEAD"]).unwrap();
        let salida = std::process::Command::new(env!("CARGO"))
            .args(["test", "--offline", "--locked"]).env_remove("CARGO_HOME")
            .current_dir(&candidato).output().unwrap();
        git::git_crudo(&repo, &["worktree", "remove", candidato.to_str().unwrap()]).unwrap();
        fs::remove_dir_all(repo).unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    }

}
