//! Prueba HTTP + Seatbelt (fuera de un sandbox que deniegue loopback/Seatbelt anidado):
//! cargo test --offline --manifest-path fiber-rs/Cargo.toml --lib copia_visual_arranca -- --ignored --nocapture
//! Sonda de resolución sin servidor (antes del arreglo: exit 127; con enlaces: vite/8.3.8):
//! cargo test --offline --manifest-path fiber-rs/Cargo.toml --lib copia_visual_resuelve -- --ignored --nocapture

use super::*;
use std::{io::{Read, Write}, process::Command};

struct HogarDePrueba(PathBuf);
impl Aislamiento for HogarDePrueba {
    fn nombre(&self) -> &'static str { "macos-sandbox-exec" }
    fn ejecutar(&self, _: &SolicitudAislada) -> Result<crate::isolation::SalidaAislada, String> { unreachable!() }
    fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, cancelar: &AtomicBool,
        linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<crate::isolation::SalidaAislada, String> {
        let mut sol = sol.clone();
        sol.env.push(("HOME".into(), self.0.to_string_lossy().into_owned()));
        sol.lectura_rx.push(Path::new(&sol.programa).parent().unwrap().into());
        crate::isolation::macos::AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, cancelar, linea)
    }
}

// Sonda real sin servidor: también se puede ejecutar donde se deniega loopback/Seatbelt anidado.
struct VersionVite;
impl Aislamiento for VersionVite {
    fn nombre(&self) -> &'static str { "sonda-vite-sin-servidor" }
    fn ejecutar(&self, _: &SolicitudAislada) -> Result<crate::isolation::SalidaAislada, String> { unreachable!() }
    fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, _: &AtomicBool,
        _: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<crate::isolation::SalidaAislada, String> {
        let salida = Command::new(&sol.programa).args(&sol.args).current_dir(&sol.cwd)
            .envs(sol.env.iter().cloned()).output().unwrap();
        assert!(salida.status.success(), "Vite real: {:?}: {}", salida.status.code(), String::from_utf8_lossy(&salida.stderr));
        assert!(String::from_utf8_lossy(&salida.stdout).contains("vite/"));
        Err("SONDA_VITE_RESUELTO".into())
    }
}

#[test]
#[ignore = "requiere Vite instalado en el repositorio; ejecuta bun y Vite reales sin red ni servidor"]
fn copia_visual_resuelve_vite_real_por_con_proceso_sin_servidor() {
    let repo = crate::permisos_proceso::Temporal(std::env::temp_dir().canonicalize().unwrap()
        .join(format!("sonda-vite-{}", uuid::Uuid::new_v4())));
    crate::safe_git::inicializar_repo_desechable(&repo.0).unwrap();
    fs::write(repo.0.join(".gitignore"), "node_modules/\n").unwrap();
    fs::write(repo.0.join("package.json"), r#"{"scripts":{"dev":"vite --version"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
    let salida = Command::new("/bin/cp").arg("-cR")
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node_modules"))
        .arg(repo.0.join("node_modules")).output().unwrap();
    assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    con_copia_fase_preparada(&repo.0, false, |copia| {
        let cancelar = AtomicBool::new(false);
        let entorno = Entorno { cache_local: false, repo: copia, aislamiento: &VersionVite,
            cancelar: &cancelar, tiempo_ms: 1000, puertos: [60845, 0, 0, 0] };
        let proceso = Proceso::bun(copia.into(), &["dev"]).unwrap();
        let error = entorno.con_proceso::<()>(&proceso, "127.0.0.1:60845".parse().unwrap(), |_| unreachable!()).unwrap_err();
        assert!(error.contains("SONDA_VITE_RESUELTO"), "{error}");
        Ok(())
    }).unwrap();
}

#[test]
fn copia_visual_enlaza_subproyectos_y_autoriza_solo_los_modulos() {
    let temp = crate::permisos_proceso::Temporal(std::env::temp_dir().canonicalize().unwrap()
        .join(format!("permisos-copia-{}", uuid::Uuid::new_v4())));
    let repo = temp.0.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
    crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    fs::write(repo.join(".gitignore"), "node_modules/\n").unwrap();
    for carpeta in ["", "frontend", "paquetes/cliente"] {
        let cwd = repo.join(carpeta);
        fs::create_dir_all(cwd.join("node_modules/vite")).unwrap();
        fs::create_dir_all(cwd.join("node_modules/.vite")).unwrap();
        fs::create_dir_all(cwd.join("node_modules/.vite-temp")).unwrap();
        fs::write(cwd.join("package.json"), r#"{"scripts":{"dev":"vite"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
    }
    con_copia_fase_preparada(&repo, false, |copia| {
        let aislamiento = HogarDePrueba(temp.0.clone());
        let cancelar = AtomicBool::new(false);
        let entorno = Entorno { cache_local: false, repo: copia, aislamiento: &aislamiento,
            cancelar: &cancelar, tiempo_ms: 1000, puertos: [60845, 0, 0, 0] };
        let proceso = Proceso::bun(copia.into(), &["dev"]).unwrap();
        let mut sol = entorno.solicitud(&proceso, Path::new("/bin/sh"), vec![], 60845);
        modulos_enlazados(copia, &mut sol.lectura_rx)?;
        sol.env.push(("HOME".into(), temp.0.to_string_lossy().into_owned()));
        assert_eq!(sol.escritura_rw, vec![copia.to_path_buf()]);
        assert!(!sol.permitir_red);
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        for carpeta in ["", "frontend", "paquetes/cliente"] {
            let origen = repo.join(carpeta).join("node_modules");
            assert!(fs::symlink_metadata(copia.join(carpeta).join("node_modules/vite")).unwrap().is_symlink());
            assert!(sol.lectura_rx.contains(&origen));
            for cache in [".vite", ".vite-temp"] {
                let local = copia.join(carpeta).join("node_modules").join(cache);
                assert!(!local.exists(), "no reutiliza cachés de la fase");
                fs::create_dir_all(&local).unwrap();
                fs::write(local.join("cache-local"), "ok").unwrap();
                assert!(!origen.join(cache).join("cache-local").exists());
            }
            assert!(perfil.contains(&format!("(allow process-exec (subpath \"{}\"))", origen.display())));
            assert!(perfil.contains(&format!("(deny file-write* (subpath \"{}\"))", origen.display())));
            for regla in perfil.lines().filter(|l| l.starts_with("(deny file-read-") && l.contains("cr.castor.fde")) {
                assert!(regla.contains(&format!("(require-not (subpath \"{}\"))", origen.display())), "{regla}");
            }
        }
        assert!(!perfil.contains(&format!("(allow file-read* (subpath \"{}\"))", repo.display())));
        Ok(())
    }).unwrap();
    assert!(repo.join("node_modules").is_dir(), "limpiar la copia conserva el origen");
}

#[test]
fn copia_visual_sin_dependencias_da_error_antes_de_ejecutar() {
    let repo = crate::permisos_proceso::Temporal(std::env::temp_dir().canonicalize().unwrap()
        .join(format!("sin-deps-{}", uuid::Uuid::new_v4())));
    crate::safe_git::inicializar_repo_desechable(&repo.0).unwrap();
    fs::write(repo.0.join("package.json"), r#"{"scripts":{"dev":"vite"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
    let error = con_copia_fase_preparada::<()>(&repo.0, false, |_| unreachable!("no arranca sin dependencias")).unwrap_err();
    assert!(error.contains("Faltan dependencias instaladas en la fase"), "{error}");
    {
        let copia = &repo.0;
        let aislamiento = HogarDePrueba(repo.0.clone());
        let cancelar = AtomicBool::new(false);
        let entorno = Entorno { cache_local: false, repo: copia, aislamiento: &aislamiento,
            cancelar: &cancelar, tiempo_ms: 1000, puertos: [60845, 0, 0, 0] };
        let proceso = Proceso::bun(copia.into(), &["dev"]).unwrap();
        let error = entorno.con_proceso::<()>(&proceso, "127.0.0.1:60845".parse().unwrap(), |_| unreachable!()).unwrap_err();
        assert!(error.contains("Faltan dependencias instaladas en la fase"), "{error}");
        assert!(!error.contains("127"));
    }
}

#[test]
#[ignore = "requiere Seatbelt no anidado y Vite instalado en el repositorio; sin red"]
fn copia_visual_arranca_vite_con_dependencias_de_la_fase_solo_lectura() {
    let temp = crate::permisos_proceso::Temporal(std::env::temp_dir().canonicalize().unwrap()
        .join(format!("copia visual {}", uuid::Uuid::new_v4())));
    // HOME ficticio: reproduce el bloqueo del almacén privado sin escribir bajo el HOME real.
    let repo = temp.0.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
    crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let modulos = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node_modules");
    for carpeta in ["", "frontend"] {
        let cwd = repo.join(carpeta);
        fs::create_dir_all(cwd.join("public")).unwrap();
        fs::write(cwd.join("package.json"), r#"{"type":"module","scripts":{"dev":"vite --host 127.0.0.1 --port ${PORT:-5173}"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
        fs::write(cwd.join("index.html"), "<h1>Copia visual</h1>").unwrap();
        fs::write(cwd.join("public/salud"), "salud-copia-ok").unwrap();
        fs::write(cwd.join("vite.config.js"), r#"
import { writeFileSync } from 'node:fs';
try { writeFileSync(new URL('./node_modules/vite/escritura-prohibida', import.meta.url), 'no'); throw Error('dependencias modificables'); }
catch (e) { if (e.code !== 'EPERM' && e.code !== 'EACCES') throw e; }
// Vite suele escribir la configuración compilada en node_modules/.vite-temp.
export default {};
"#).unwrap();
        let salida = Command::new("/bin/cp").arg("-cR").arg(&modulos).arg(cwd.join("node_modules")).output().unwrap();
        assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    }
    fs::write(repo.join(".gitignore"), "node_modules/\n").unwrap();
    con_copia_fase_preparada(&repo, false, |copia| {
        for carpeta in ["", "frontend"] {
            let reserva = TcpListener::bind("127.0.0.1:0").unwrap();
            let direccion = reserva.local_addr().unwrap();
            let aislamiento = HogarDePrueba(temp.0.clone());
            let cancelar = AtomicBool::new(false);
            let entorno = Entorno { cache_local: false, repo: copia, aislamiento: &aislamiento,
                cancelar: &cancelar, tiempo_ms: 20_000, puertos: [direccion.port(), 0, 0, 0] };
            let proceso = Proceso::bun(copia.join(carpeta), &["dev"]).unwrap();
            drop(reserva);
            entorno.con_proceso(&proceso, direccion, |origen| {
                let mut conexion = TcpStream::connect(origen.trim_start_matches("http://")).map_err(|e| e.to_string())?;
                conexion.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
                conexion.write_all(b"GET /salud HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").unwrap();
                let mut respuesta = String::new();
                conexion.read_to_string(&mut respuesta).map_err(|e| e.to_string())?;
                assert!(respuesta.starts_with("HTTP/1.1 200"), "{respuesta}");
                assert!(respuesta.contains("salud-copia-ok"), "{respuesta}");
                Ok(())
            })?;
        }
        Ok(())
    }).unwrap();
}
