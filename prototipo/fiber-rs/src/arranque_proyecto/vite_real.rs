//! Ejecutar fuera de un sandbox que impida Seatbelt anidado:
//! cargo test --offline --lib vite_real -- --ignored --nocapture

use super::*;
use std::{fs, io::{Read, Write}, net::TcpStream, path::PathBuf, process::Command, sync::atomic::AtomicBool};

struct HogarDePrueba(PathBuf);
impl Aislamiento for HogarDePrueba {
    fn nombre(&self) -> &'static str { "macos-sandbox-exec" }
    fn ejecutar(&self, _: &SolicitudAislada) -> Result<crate::isolation::SalidaAislada, String> { unreachable!() }
    fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, cancelar: &AtomicBool,
        linea: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<crate::isolation::SalidaAislada, String> {
        let mut sol = sol.clone();
        sol.env.push(("HOME".into(), self.0.to_string_lossy().into_owned()));
        // HOME es ficticio; el runtime instalado sigue siendo el de esta máquina.
        sol.lectura_rx.push(Path::new(&sol.programa).parent().unwrap().into());
        crate::isolation::macos::AislamientoMacOs.ejecutar_cancelable_con_lineas(&sol, cancelar, linea)
    }
}

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
}

#[test]
#[ignore = "requiere Seatbelt no anidado y node_modules del repositorio; no descarga dependencias"]
fn vite_real_arranca_aislado_en_ruta_con_espacios() {
    let reserva = TcpListener::bind("127.0.0.1:0").expect("la prueba requiere poder reservar un puerto de loopback");
    let direccion = reserva.local_addr().unwrap();
    let temp = Temporal(std::env::temp_dir().canonicalize().unwrap()
        .join(format!("Application Support vite {}", uuid::Uuid::new_v4())));
    let repo = temp.0.join("Library/Application Support/cr.castor.fde/fiber/fases-worktrees/fase");
    let cwd = repo.join("frontend");
    fs::create_dir_all(cwd.join("public")).unwrap();
    fs::write(cwd.join("package.json"), r#"{"scripts":{"dev":"vite --host 127.0.0.1 --port ${PORT:-5173}"},"devDependencies":{"vite":"8.3.8"}}"#).unwrap();
    fs::write(cwd.join("index.html"), "<h1>Vite aislado</h1>").unwrap();
    fs::write(cwd.join("public/salud"), "salud-ok").unwrap();
    fs::write(repo.join("compartido.txt"), "raiz autorizada").unwrap();
    fs::write(cwd.join("vite.config.js"), r#"
import { readFileSync, statSync } from 'node:fs';
statSync(new URL('../../', import.meta.url));
if (readFileSync(new URL('../compartido.txt', import.meta.url), 'utf8') !== 'raiz autorizada') throw Error('raiz ilegible');
export default {};
"#).unwrap();
    // Clones APFS: los enlaces de .bin quedan dentro de la copia y la caché global no se escribe.
    let modulos = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../node_modules");
    let instalacion = Command::new("/bin/cp").arg("-cR").arg(modulos).arg(cwd.join("node_modules")).output().unwrap();
    assert!(instalacion.status.success(), "Preparación local: {}", String::from_utf8_lossy(&instalacion.stderr));
    assert!(cwd.join("node_modules/.bin/vite").is_file());
    let cancelar = AtomicBool::new(false);
    let aislamiento = HogarDePrueba(temp.0.clone());
    let entorno = Entorno { cache_local: false, repo: &repo, aislamiento: &aislamiento,
        cancelar: &cancelar, tiempo_ms: 20_000, puertos: [direccion.port(), 0, 0, 0] };
    let proceso = Proceso::bun(cwd, &["dev"]).unwrap();
    drop(reserva);
    entorno.con_proceso(&proceso, direccion, |origen| {
        let mut conexion = TcpStream::connect(origen.trim_start_matches("http://")).map_err(|e| e.to_string())?;
        conexion.set_read_timeout(Some(std::time::Duration::from_secs(3))).unwrap();
        conexion.write_all(b"GET /salud HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n").unwrap();
        let mut respuesta = String::new();
        conexion.read_to_string(&mut respuesta).map_err(|e| e.to_string())?;
        assert!(respuesta.starts_with("HTTP/1.1 200"), "{respuesta}");
        assert!(respuesta.contains("salud-ok"), "{respuesta}");
        Ok(())
    }).unwrap();
}
