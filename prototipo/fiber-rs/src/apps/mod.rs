//! Funciones de Apps: plantillas, diagnóstico, comprobaciones y resúmenes.
use crate::contratos::{manifiesto, Hallazgo, Modulo, Nivel, Tarea};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Apps;
pub const ACTIVO: bool = true;

impl Modulo for Apps {
    fn comprobar(&self, t: &Tarea) -> Vec<Hallazgo> {
        if !t.repo.is_absolute() || !crate::safe_git::es_sha_git(&t.base_commit) {
            return vec![];
        }
        match manifiesto::leer_base(&t.repo, &t.base_commit) {
            Ok(Some(m)) => {
                if m.probar.is_empty() {
                    vec![hallazgo(
                        "apps.pruebas",
                        Nivel::Revisar,
                        "El manifiesto no define un comando de pruebas.",
                        None,
                    )]
                } else {
                    vec![]
                }
            }
            Ok(None) => vec![],
            Err(e) => vec![hallazgo(
                "apps.manifiesto",
                Nivel::Revisar,
                &e,
                Some("quimera-app.json"),
            )],
        }
    }

    fn protegidos(&self, t: &Tarea) -> Vec<String> {
        manifiesto::leer_base(&t.repo, &t.base_commit)
            .ok()
            .flatten()
            .map(|m| m.protegidos)
            .unwrap_or_default()
    }
}

fn hallazgo(origen: &str, nivel: Nivel, mensaje: &str, archivo: Option<&str>) -> Hallazgo {
    Hallazgo {
        origen: origen.into(),
        nivel,
        mensaje: crate::secretos::redactar(mensaje),
        archivo: archivo.map(str::to_owned),
        linea: None,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Crear {
    destino: String,
    tipo: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CarpetaNueva {
    destino: String,
}

fn dentro_de_app(ruta: &Path) -> bool {
    ruta.ancestors()
        .any(|parte| parte.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("app")))
}

fn fuera_de_paquete(ruta: &Path) -> Result<(), String> {
    let fisica = ruta.ancestors().find_map(|parte| parte.canonicalize().ok());
    if dentro_de_app(ruta) || fisica.as_deref().is_some_and(dentro_de_app) {
        return Err("APPS_DESTINO: elige una carpeta fuera del paquete de una aplicación.".into());
    }
    Ok(())
}

fn validar_destino_vacio(destino: &Path) -> Result<(), String> {
    if !destino.is_absolute() {
        return Err("APPS_DESTINO: selecciona una ruta absoluta".into());
    }
    fuera_de_paquete(destino)?;
    if let Ok(meta) = fs::symlink_metadata(destino) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err("APPS_DESTINO: la carpeta debe ser normal y estar vacía".into());
        }
        if fs::read_dir(destino)
            .map_err(|_| "APPS_DESTINO: no se pudo revisar la carpeta")?
            .next()
            .is_some()
        {
            return Err("APPS_DESTINO: elige una carpeta vacía".into());
        }
    }
    Ok(())
}

fn carpeta_nueva(datos: Value) -> Result<Value, String> {
    let req: CarpetaNueva = serde_json::from_value(datos)
        .map_err(|_| "APPS_ENTRADA: indica una ruta de destino válida".to_string())?;
    let destino = PathBuf::from(req.destino);
    validar_destino_vacio(&destino)?;
    fs::create_dir_all(&destino).map_err(|e| format!("APPS_CREAR: {e}"))?;
    let raiz = destino
        .canonicalize()
        .map_err(|e| format!("APPS_CREAR: {e}"))?;
    fuera_de_paquete(&raiz)?;
    Ok(json!({ "destino": raiz }))
}

#[derive(Serialize)]
struct Dependencia {
    nombre: &'static str,
    presente: bool,
    recomendado: bool,
    ayuda: &'static str,
}

fn existe_en_path(programa: &str) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path).any(|dir| {
        let base = dir.join(programa);
        if base.is_file() {
            return true;
        }
        #[cfg(windows)]
        {
            std::env::var_os("PATHEXT")
                .unwrap_or_else(|| ".EXE;.CMD;.BAT".into())
                .to_string_lossy()
                .split(';')
                .any(|ext| dir.join(format!("{programa}{ext}")).is_file())
        }
        #[cfg(not(windows))]
        {
            false
        }
    })
}

fn plantilla(tipo: &str) -> Result<Vec<(&'static str, &'static str)>, String> {
    let archivos = match tipo {
        "web-servidor" => vec![
            (
                "quimera-app.json",
                include_str!("../../../plantillas/apps/web-servidor/quimera-app.json"),
            ),
            (
                "README.md",
                include_str!("../../../plantillas/apps/web-servidor/README.md"),
            ),
            (
                "index.html",
                include_str!("../../../plantillas/apps/web-servidor/index.html"),
            ),
            (
                "server.ts",
                include_str!("../../../plantillas/apps/web-servidor/server.ts"),
            ),
            (
                "package.json",
                include_str!("../../../plantillas/apps/web-servidor/package.json"),
            ),
            (
                "pruebas/app.test.ts",
                include_str!("../../../plantillas/apps/web-servidor/pruebas/app.test.ts"),
            ),
        ],
        "consola" => vec![
            (
                "quimera-app.json",
                include_str!("../../../plantillas/apps/consola/quimera-app.json"),
            ),
            (
                "README.md",
                include_str!("../../../plantillas/apps/consola/README.md"),
            ),
            (
                "src/main.ts",
                include_str!("../../../plantillas/apps/consola/src/main.ts"),
            ),
            (
                "package.json",
                include_str!("../../../plantillas/apps/consola/package.json"),
            ),
            (
                "pruebas/main.test.ts",
                include_str!("../../../plantillas/apps/consola/pruebas/main.test.ts"),
            ),
        ],
        "escritorio" => vec![
            (
                "quimera-app.json",
                include_str!("../../../plantillas/apps/escritorio/quimera-app.json"),
            ),
            (
                "README.md",
                include_str!("../../../plantillas/apps/escritorio/README.md"),
            ),
            (
                "src-tauri/tauri.conf.json",
                include_str!("../../../plantillas/apps/escritorio/tauri.conf.json"),
            ),
            (
                "index.html",
                include_str!("../../../plantillas/apps/escritorio/index.html"),
            ),
            (
                "src/main.js",
                include_str!("../../../plantillas/apps/escritorio/main.js"),
            ),
            (
                "vite.config.ts",
                include_str!("../../../plantillas/apps/escritorio/vite.config.ts"),
            ),
            (
                "src-tauri/Cargo.toml",
                include_str!("../../../plantillas/apps/escritorio/Cargo.toml"),
            ),
            (
                "src-tauri/build.rs",
                include_str!("../../../plantillas/apps/escritorio/build.rs"),
            ),
            (
                "src-tauri/src/main.rs",
                include_str!("../../../plantillas/apps/escritorio/main.rs"),
            ),
            (
                "src-tauri/src/lib.rs",
                include_str!("../../../plantillas/apps/escritorio/lib.rs"),
            ),
            (
                "pruebas/interfaz.test.ts",
                include_str!("../../../plantillas/apps/escritorio/pruebas/interfaz.test.ts"),
            ),
            (
                "package.json",
                include_str!("../../../plantillas/apps/escritorio/package.json"),
            ),
            (
                "bun.lock",
                include_str!("../../../plantillas/apps/escritorio/bun.lock"),
            ),
        ],
        "android" => vec![
            (
                "quimera-app.json",
                include_str!("../../../plantillas/apps/android/quimera-app.json"),
            ),
            (
                "README.md",
                include_str!("../../../plantillas/apps/android/README.md"),
            ),
            (
                "src-tauri/tauri.conf.json",
                include_str!("../../../plantillas/apps/android/tauri.conf.json"),
            ),
            (
                "index.html",
                include_str!("../../../plantillas/apps/android/index.html"),
            ),
            (
                "src/main.js",
                include_str!("../../../plantillas/apps/android/main.js"),
            ),
            (
                "vite.config.ts",
                include_str!("../../../plantillas/apps/android/vite.config.ts"),
            ),
            (
                "src-tauri/Cargo.toml",
                include_str!("../../../plantillas/apps/android/Cargo.toml"),
            ),
            (
                "src-tauri/build.rs",
                include_str!("../../../plantillas/apps/android/build.rs"),
            ),
            (
                "src-tauri/src/main.rs",
                include_str!("../../../plantillas/apps/android/main.rs"),
            ),
            (
                "src-tauri/src/lib.rs",
                include_str!("../../../plantillas/apps/android/lib.rs"),
            ),
            (
                "pruebas/interfaz.test.ts",
                include_str!("../../../plantillas/apps/android/pruebas/interfaz.test.ts"),
            ),
            (
                "package.json",
                include_str!("../../../plantillas/apps/android/package.json"),
            ),
            (
                "bun.lock",
                include_str!("../../../plantillas/apps/android/bun.lock"),
            ),
        ],
        "web-estatica" => vec![
            (
                "quimera-app.json",
                include_str!("../../../plantillas/apps/web-estatica/quimera-app.json"),
            ),
            (
                "README.md",
                include_str!("../../../plantillas/apps/web-estatica/README.md"),
            ),
            (
                "index.html",
                include_str!("../../../plantillas/apps/web-estatica/index.html"),
            ),
            (
                "server.ts",
                include_str!("../../../plantillas/apps/web-estatica/server.ts"),
            ),
            (
                "package.json",
                include_str!("../../../plantillas/apps/web-estatica/package.json"),
            ),
            (
                "pruebas/app.test.ts",
                include_str!("../../../plantillas/apps/web-estatica/pruebas/app.test.ts"),
            ),
        ],
        _ => return Err("APPS_TIPO: selecciona un tipo de app válido".into()),
    };
    Ok(archivos)
}

fn crear(datos: Value) -> Result<Value, String> {
    let req: Crear = serde_json::from_value(datos)
        .map_err(|_| "APPS_ENTRADA: indica destino y tipo válidos".to_string())?;
    let archivos = plantilla(&req.tipo)?;
    let destino = PathBuf::from(req.destino);
    if !destino.is_absolute() {
        return Err("APPS_DESTINO: selecciona una ruta absoluta".into());
    }
    if let Ok(meta) = fs::symlink_metadata(&destino) {
        if meta.file_type().is_symlink() || !meta.is_dir() {
            return Err("APPS_DESTINO: la carpeta debe ser normal y estar vacía".into());
        }
        if fs::read_dir(&destino)
            .map_err(|_| "APPS_DESTINO: no se pudo revisar la carpeta")?
            .next()
            .is_some()
        {
            return Err("APPS_DESTINO: elige una carpeta vacía".into());
        }
    }
    fs::create_dir_all(&destino).map_err(|e| format!("APPS_CREAR: {e}"))?;
    let raiz = destino
        .canonicalize()
        .map_err(|e| format!("APPS_CREAR: {e}"))?;
    for (ruta, contenido) in &archivos {
        let salida = raiz.join(ruta);
        if !salida.starts_with(&raiz) {
            return Err("APPS_RUTA: ruta de plantilla inválida".into());
        }
        let padre = salida
            .parent()
            .ok_or("APPS_RUTA: falta carpeta de destino")?;
        fs::create_dir_all(padre).map_err(|e| format!("APPS_CREAR: {e}"))?;
        if salida.exists() {
            return Err("APPS_DESTINO: la carpeta dejó de estar vacía".into());
        }
        fs::write(salida, contenido).map_err(|e| format!("APPS_CREAR: {e}"))?;
    }
    let mut nombres: Vec<&str> = archivos.iter().map(|a| a.0).collect();
    let icono = match req.tipo.as_str() {
        "escritorio" => Some((
            "src-tauri/icons/icon.ico",
            include_bytes!("../../../plantillas/apps/escritorio/icons/icon.ico").as_slice(),
        )),
        "android" => Some((
            "src-tauri/icons/icon.ico",
            include_bytes!("../../../plantillas/apps/android/icons/icon.ico").as_slice(),
        )),
        _ => None,
    };
    if let Some((ruta, contenido)) = icono {
        let salida = raiz.join(ruta);
        let padre = salida
            .parent()
            .ok_or("APPS_RUTA: falta carpeta de destino")?;
        fs::create_dir_all(padre).map_err(|e| format!("APPS_CREAR: {e}"))?;
        fs::write(salida, contenido).map_err(|e| format!("APPS_CREAR: {e}"))?;
        nombres.push(ruta);
    }
    Ok(json!({"destino": raiz, "tipo": req.tipo, "archivos": nombres }))
}

fn doctor(tipo: &str) -> Result<Value, String> {
    let requisitos: &[(&str, &str, bool)] = match tipo {
        "web-estatica" => &[("Bun", "bun", true)],
        "web-servidor" => &[("Bun", "bun", true)],
        "consola" => &[("Bun", "bun", true)],
        "escritorio" => &[
            ("Bun", "bun", true),
            ("Rust", "rustc", true),
            ("Cargo", "cargo", true),
        ],
        "android" => &[
            ("Bun", "bun", true),
            ("Rust", "rustc", true),
            ("Cargo", "cargo", true),
            ("Java", "java", true),
            ("Android SDK", "adb", true),
        ],
        _ => return Err("APPS_TIPO: selecciona un tipo de app válido".into()),
    };
    let deps: Vec<_> = requisitos.iter().map(|(nombre, binario, recomendado)| Dependencia {
        nombre, presente: existe_en_path(binario), recomendado: *recomendado, ayuda: match *nombre {
            "Bun" => "Instálalo desde bun.sh y reinicia Quimera para actualizar PATH.",
            "Rust" | "Cargo" => "Instala Rust con rustup.rs; incluye rustc y Cargo.",
            "Java" => "Instala un JDK 17 y agrega java al PATH.",
            "Android SDK" => "Instala Android Studio y Platform Tools; configura ANDROID_HOME y agrega platform-tools al PATH.",
            _ => "Revisa la instalación y PATH.",
        },
    }).collect();
    let faltan: Vec<_> = deps
        .iter()
        .filter(|d| d.recomendado && !d.presente)
        .map(|d| d.nombre)
        .collect();
    Ok(
        json!({"tipo": tipo, "dependencias": deps, "listo": faltan.is_empty(), "mensaje": if faltan.is_empty() { "Las herramientas necesarias aparecen en PATH.".to_string() } else { format!("Faltan: {}. Sigue las instrucciones de cada herramienta.", faltan.join(", ")) }}),
    )
}

fn explicar(datos: Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Req {
        repo: String,
    }
    let req: Req = serde_json::from_value(datos)
        .map_err(|_| "APPS_ENTRADA: indica la ruta del repositorio".to_string())?;
    let repo = PathBuf::from(req.repo);
    if !repo.is_absolute() || !repo.is_dir() {
        return Err("APPS_REPO: la carpeta del proyecto no está disponible".into());
    }
    let nombres = crate::safe_git::git_seguro(&repo, &["diff", "--name-only", "HEAD"])?;
    let stats = crate::safe_git::git_seguro(&repo, &["diff", "--shortstat", "HEAD"])?;
    let archivos: Vec<_> = nombres
        .lines()
        .filter(|p| !p.is_empty() && !p.starts_with(".quimera/"))
        .take(40)
        .collect();
    let texto = if archivos.is_empty() {
        "No hay cambios pendientes frente a la versión guardada.".to_string()
    } else {
        format!(
            "Hay cambios en {} {}. {}",
            archivos.len(),
            if archivos.len() == 1 {
                "archivo"
            } else {
                "archivos"
            },
            stats.trim()
        )
    };
    Ok(
        json!({"resumen": texto, "archivos": archivos, "total": nombres.lines().filter(|p| !p.is_empty()).count()}),
    )
}

fn leer_manifiesto(datos: Value) -> Result<Value, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Req {
        repo: String,
    }
    let req: Req = serde_json::from_value(datos)
        .map_err(|_| "APPS_ENTRADA: indica la ruta del repositorio".to_string())?;
    let repo = PathBuf::from(req.repo);
    if !repo.is_absolute() || !repo.is_dir() {
        return Err("APPS_REPO: la carpeta del proyecto no está disponible".into());
    }
    let base = crate::safe_git::head_sha(&repo)?;
    let m = manifiesto::leer_base(&repo, &base)?
        .ok_or("APPS_MANIFIESTO: no hay quimera-app.json en el commit actual")?;
    Ok(json!({"base_commit":base,"manifiesto":m}))
}

pub fn comando(_data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    match accion {
        "crear" => crear(datos),
        "carpeta_nueva" => carpeta_nueva(datos),
        "doctor" => doctor(
            datos
                .get("tipo")
                .and_then(Value::as_str)
                .ok_or("APPS_ENTRADA: falta el tipo")?,
        ),
        "explicar" => explicar(datos),
        "manifiesto" => leer_manifiesto(datos),
        "tipos" => Ok(json!([
            "web-estatica",
            "web-servidor",
            "consola",
            "escritorio",
            "android"
        ])),
        _ => Err("APPS_ACCION: acción no reconocida".into()),
    }
}

pub mod mcp;

#[cfg(test)]
mod tests {
    use super::comando;
    use serde_json::json;
    use std::{fs, path::PathBuf};

    #[test]
    fn crear_tauri_incluye_icono_de_windows() {
        for tipo in ["escritorio", "android"] {
            let destino = std::env::temp_dir().join(format!(
                "quimera-apps-{tipo}-test-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&destino);
            let resultado = comando(
                &PathBuf::new(),
                "crear",
                json!({ "tipo": tipo, "destino": destino }),
            )
            .expect("se debe crear la plantilla Tauri");
            let destino = PathBuf::from(resultado["destino"].as_str().unwrap());
            let icono = fs::read(destino.join("src-tauri/icons/icon.ico"))
                .expect("la plantilla debe incluir el icono para Windows");
            assert_eq!(&icono[..4], &[0, 0, 1, 0]);
            assert!(resultado["archivos"]
                .as_array()
                .unwrap()
                .iter()
                .any(|ruta| ruta == "src-tauri/icons/icon.ico"));
            fs::remove_dir_all(destino).expect("limpiar la plantilla de prueba");
        }
    }

    #[test]
    fn carpeta_nueva_crea_y_valida_destinos() {
        let base = std::env::temp_dir().join(format!("quimera-carpeta-nueva-{}", uuid::Uuid::new_v4()));
        let destino = base.join("mi-app");

        let creado = comando(&PathBuf::new(), "carpeta_nueva", json!({ "destino": destino }))
            .expect("debe crear la carpeta nueva");
        let ruta_creada = PathBuf::from(creado["destino"].as_str().unwrap());
        assert!(ruta_creada.is_dir());

        // Rechaza ruta relativa.
        assert!(comando(&PathBuf::new(), "carpeta_nueva", json!({ "destino": "relativa/mi-app" })).is_err());

        // Rechaza carpeta existente no vacía.
        fs::write(ruta_creada.join("archivo.txt"), "hola").unwrap();
        assert!(comando(&PathBuf::new(), "carpeta_nueva", json!({ "destino": ruta_creada })).is_err());

        // Rechaza destinos dentro de un paquete .app.
        assert!(comando(
            &PathBuf::new(),
            "carpeta_nueva",
            json!({ "destino": base.join("Quimera.app/Contents/mi-app") })
        )
        .is_err());
        assert!(comando(
            &PathBuf::new(),
            "carpeta_nueva",
            json!({ "destino": base.join("Demo.APP") })
        )
        .is_err());

        // Rechaza enlace simbólico.
        #[cfg(unix)]
        {
            let vacia = base.join("vacia-real");
            fs::create_dir_all(&vacia).unwrap();
            let enlace = base.join("enlace-app");
            std::os::unix::fs::symlink(&vacia, &enlace).unwrap();
            assert!(comando(&PathBuf::new(), "carpeta_nueva", json!({ "destino": enlace })).is_err());

            let paquete = base.join("Paquete.app/Contents");
            fs::create_dir_all(&paquete).unwrap();
            let enlace_paquete = base.join("alias-paquete");
            std::os::unix::fs::symlink(&paquete, &enlace_paquete).unwrap();
            assert!(comando(
                &PathBuf::new(),
                "carpeta_nueva",
                json!({ "destino": enlace_paquete.join("sub") })
            )
            .is_err());
        }

        let _ = fs::remove_dir_all(&base);
    }
}
