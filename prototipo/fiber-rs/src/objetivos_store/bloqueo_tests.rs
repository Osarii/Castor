use super::*;
use std::fs::OpenOptions;
use std::io::{BufRead, Read};
use std::process::{Command, Stdio};

#[cfg(unix)]
#[test]
fn libera_guardia_aunque_otro_descriptor_siga_abierto() {
    let dir = std::env::temp_dir().join(format!("fiber-guardia-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("datos.lock");
    let archivo = OpenOptions::new().read(true).write(true).create_new(true)
        .open(dir.join("datos.lock.guard")).unwrap();
    archivo.try_lock().unwrap();
    // dup comparte el bloqueo como el descriptor heredado entre fork y exec.
    let heredado = archivo.try_clone().unwrap();
    let guardia = GuardiaAdquisicion(archivo);
    assert!(BloqueoArchivo::adquirir(&ruta).is_err());
    drop(guardia);
    let candado = BloqueoArchivo::adquirir(&ruta).unwrap();
    assert!(BloqueoArchivo::adquirir(&ruta).is_err());
    drop(candado);
    drop(heredado);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn proceso_candado() {
    let Some(ruta) = std::env::var_os("QUIMERA_TEST_CANDADO") else { return; };
    let candado = BloqueoArchivo::adquirir(Path::new(&ruta));
    println!("CANDADO:{}", if candado.is_ok() { "adquirido" } else { "ocupado" });
    std::io::stdout().flush().unwrap();
    if candado.is_ok() {
        let _ = std::io::stdin().read(&mut [0]);
    }
}

fn proceso(ruta: &Path) -> std::process::Child {
    Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "objetivos_store::bloqueo_tests::proceso_candado", "--nocapture"])
        .env("QUIMERA_TEST_CANDADO", ruta).stdin(Stdio::piped()).stdout(Stdio::piped())
        .spawn().unwrap()
}

fn adquirido(proceso: &mut std::process::Child) -> bool {
    BufReader::new(proceso.stdout.as_mut().unwrap()).lines()
        .map(Result::unwrap).find(|linea| linea.starts_with("CANDADO:"))
        .expect("El proceso debe informar el resultado") == "CANDADO:adquirido"
}

#[test]
fn guardia_impide_borrar_un_candado_observado_por_otro_proceso() {
    let dir = std::env::temp_dir().join(format!("fiber-candado-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("datos.lock");
    let mut terminado = Command::new(std::env::current_exe().unwrap()).arg("--list")
        .stdout(Stdio::null()).spawn().unwrap();
    let pid_muerto = terminado.id();
    assert!(terminado.wait().unwrap().success());
    assert!(!crate::proceso::vivo(pid_muerto));
    fs::write(&ruta, pid_muerto.to_string()).unwrap();
    let guardia = OpenOptions::new().read(true).write(true).create_new(true)
        .open(dir.join("datos.lock.guard")).unwrap();
    guardia.try_lock().unwrap();
    let mut hijo = proceso(&ruta);
    assert!(!adquirido(&mut hijo));
    assert!(hijo.wait().unwrap().success());
    assert_eq!(fs::read_to_string(&ruta).unwrap(), pid_muerto.to_string());
    drop(guardia);

    let mut primero = proceso(&ruta);
    let mut segundo = proceso(&ruta);
    let a = adquirido(&mut primero);
    let b = adquirido(&mut segundo);
    primero.stdin.take().unwrap().write_all(b"x").ok();
    segundo.stdin.take().unwrap().write_all(b"x").ok();
    assert!(primero.wait().unwrap().success());
    assert!(segundo.wait().unwrap().success());
    assert_ne!(a, b, "Solo una instancia puede recuperar el candado huérfano");
    let recuperado = BloqueoArchivo::adquirir(&ruta).unwrap();
    assert!(BloqueoArchivo::adquirir(&ruta).is_err());
    drop(recuperado);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn recupera_un_candado_vacio_solo_con_la_guardia_libre() {
    let dir = std::env::temp_dir().join(format!("fiber-candado-vacio-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("datos.lock");
    fs::write(&ruta, "").unwrap();
    // Con la guardia ocupada, otro proceso puede estar por anotar su PID: no se toca.
    let guardia = OpenOptions::new().read(true).write(true).create_new(true)
        .open(dir.join("datos.lock.guard")).unwrap();
    guardia.try_lock().unwrap();
    assert!(BloqueoArchivo::adquirir(&ruta).err().unwrap().starts_with("STORE_LOCKED:"));
    assert!(ruta.exists());
    guardia.unlock().unwrap();
    let candado = BloqueoArchivo::adquirir(&ruta).unwrap();
    assert_eq!(fs::read_to_string(&ruta).unwrap().trim(), std::process::id().to_string());
    assert!(BloqueoArchivo::adquirir(&ruta).is_err());
    drop(candado);
    assert!(!ruta.exists());
    // Un contenido que no se entiende no prueba que el dueño haya muerto.
    fs::write(&ruta, "desconocido").unwrap();
    assert!(BloqueoArchivo::adquirir(&ruta).is_err());
    assert_eq!(fs::read_to_string(&ruta).unwrap(), "desconocido");
    fs::remove_dir_all(dir).unwrap();
}
