//! Ejecutar fuera del sandbox de Codex:
//! cargo test --offline --manifest-path fiber-rs/Cargo.toml --lib vite_library -- --ignored --nocapture
use super::*;
use std::{io::{Read, Write}, process::Command};

#[test]
#[ignore = "escribe bajo el HOME real y requiere Seatbelt no anidado; usa dependencias locales"]
fn vite_library_arranca_en_worktree_bajo_home_real() {
    let home = PathBuf::from(std::env::var_os("HOME").expect("HOME real requerido"));
    let temporal = crate::permisos_proceso::Temporal(home.join("Library/Application Support/cr.castor.fde")
        .join(format!("prueba-vite-{}", uuid::Uuid::new_v4())));
    let repo = temporal.0.join("fases-worktrees/fase");
    fs::create_dir_all(repo.join("public")).unwrap();
    fs::write(repo.join("package.json"), r#"{"scripts":{"dev":"vite --host 127.0.0.1 --port ${PORT:-5173}"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
    fs::write(repo.join("index.html"), "<h1>Vite bajo Library</h1>").unwrap();
    fs::write(repo.join("public/salud"), "salud-ok").unwrap();
    let modulos = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node_modules");
    // Copia local: .bin/vite conserva el enlace a ../vite/bin/vite.js dentro del worktree.
    let copia = Command::new("/bin/cp").arg("-cR").arg(modulos).arg(repo.join("node_modules")).output().unwrap();
    assert!(copia.status.success(), "{}", String::from_utf8_lossy(&copia.stderr));
    assert!(fs::symlink_metadata(repo.join("node_modules/.bin/vite")).unwrap().is_symlink());
    assert!(repo.join("node_modules/.bin/vite").is_file());
    let reserva = TcpListener::bind("127.0.0.1:0").unwrap();
    let direccion = reserva.local_addr().unwrap();
    let cancelar = AtomicBool::new(false);
    let entorno = Entorno {
        cache_local: false, repo: &repo,
        aislamiento: &crate::isolation::macos::AislamientoMacOs,
        cancelar: &cancelar, tiempo_ms: 20_000, puertos: [direccion.port(), 0, 0, 0],
    };
    let proceso = Proceso::bun(repo.clone(), &["dev"]).unwrap();
    drop(reserva);
    entorno.con_proceso(&proceso, direccion, |origen| {
        let mut conexion = TcpStream::connect(origen.trim_start_matches("http://")).map_err(|e| e.to_string())?;
        conexion.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        conexion.write_all(b"GET /salud HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").unwrap();
        let mut respuesta = String::new();
        conexion.read_to_string(&mut respuesta).map_err(|e| e.to_string())?;
        assert!(respuesta.starts_with("HTTP/1.1 200"), "{respuesta}");
        assert!(respuesta.contains("salud-ok"), "{respuesta}");
        Ok(())
    }).unwrap();
}
