use super::*;
use std::{path::Path, time::{Duration, Instant}};

#[test]
fn limita_tamano_y_buffer() {
    assert!(tamano(0, 24).is_err());
    assert!(tamano(80, 121).is_err());
    assert!(tamano(400, 120).is_ok());
    assert_eq!(MAX_SESIONES, 4);
}

#[cfg(unix)]
fn salida(sesion: &Sesion, condicion: impl Fn(&str) -> bool) -> String {
    let inicio = Instant::now();
    let mut bytes = vec![];
    while inicio.elapsed() < Duration::from_secs(5) {
        {
            let mut b = sesion.salida.0.lock().unwrap();
            bytes.extend(b.bytes.drain(..));
            sesion.salida.1.notify_one();
        }
        let texto = String::from_utf8_lossy(&bytes).into_owned();
        if condicion(&texto) { return texto; }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("PTY sin respuesta dentro del plazo");
}

#[cfg(unix)]
#[test]
fn shell_interactivo_real_muestra_prompt_recibe_entrada_y_sale() {
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.arg("-i");
    entorno::preparar(&mut cmd, std::env::vars_os(), None).unwrap();
    cmd.env("PS1", "QUIMERA_PTY_LISTO> ");
    let mut sesion = iniciar(cmd, 80, 24).unwrap();
    assert!(salida(&sesion, |s| s.contains("QUIMERA_PTY_LISTO> ")).contains("QUIMERA_PTY_LISTO> "));
    sesion.writer.lock().unwrap().write_all(b"printf 'RESPUESTA:%s\\n' \"$((19 + 23))\"; exit\r").unwrap();
    assert!(salida(&sesion, |s| s.contains("RESPUESTA:42")).contains("RESPUESTA:42"));
    let inicio = Instant::now();
    while !sesion.salida.0.lock().unwrap().fin && inicio.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(sesion.salida.0.lock().unwrap().fin, "El lector debe terminar al salir del shell");
    let mut estado = sesion.child.try_wait().unwrap();
    while estado.is_none() && inicio.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
        estado = sesion.child.try_wait().unwrap();
    }
    assert!(estado.expect("El shell debe haber salido").success());
    drop(sesion);
}

#[cfg(unix)]
#[test]
fn pty_real_entrada_resize_y_cierre_de_hijos() {
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.args(["-m", "-c", "sleep 60 & hijo=$!; printf 'HIJO:%s\\n' \"$hijo\"; read linea; printf 'ENTRADA:%s\\n' \"$linea\"; wait"]);
    entorno::preparar(&mut cmd, std::env::vars_os(), None).unwrap();
    let sesion = iniciar(cmd, 80, 24).unwrap();
    let texto = salida(&sesion, |s| s.contains("HIJO:") && s.contains('\n'));
    let pid: u32 = texto.split("HIJO:").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    let shell = sesion.child.process_id().unwrap();
    sesion.master.resize(tamano(100, 30).unwrap()).unwrap();
    assert_eq!(sesion.master.get_size().unwrap().cols, 100);
    sesion.writer.lock().unwrap().write_all(b"persona\n").unwrap();
    assert!(salida(&sesion, |s| s.contains("ENTRADA:persona")).contains("ENTRADA:persona"));
    drop(sesion);
    for proceso in [pid, shell] {
        unsafe extern "C" { fn kill(pid: i32, sig: i32) -> i32; }
        let inicio = Instant::now();
        while unsafe { kill(proceso as i32, 0) } == 0 && inicio.elapsed() < Duration::from_secs(2) { std::thread::sleep(Duration::from_millis(10)); }
        assert_ne!(unsafe { kill(proceso as i32, 0) }, 0, "El proceso {proceso} sigue vivo");
        assert_eq!(std::io::Error::last_os_error().raw_os_error(), Some(3), "Se esperaba ESRCH, no falta de permisos");
    }
}

#[cfg(unix)]
#[test]
fn contrapresion_no_acumula_salida_y_cierra_sin_consumidor() {
    let mut cmd = CommandBuilder::new("/usr/bin/yes");
    entorno::preparar(&mut cmd, std::env::vars_os(), None).unwrap();
    let sesion = iniciar(cmd, 80, 24).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    assert!(sesion.salida.0.lock().unwrap().bytes.len() <= MAX_SALIDA);
    let inicio = Instant::now();
    drop(sesion);
    assert!(inicio.elapsed() < Duration::from_secs(3));
}

#[cfg(target_os = "macos")]
#[test]
fn cierra_trabajos_del_pty_aunque_el_shell_ya_haya_salido() {
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.args(["-m", "-c", "/bin/sh -c 'trap \"\" HUP; printf \"HIJO:%s\\n\" \"$$\"; exec sleep 60' & read listo; exit"]);
    entorno::preparar(&mut cmd, std::env::vars_os(), None).unwrap();
    let mut sesion = iniciar(cmd, 80, 24).unwrap();
    let texto = salida(&sesion, |s| s.contains("HIJO:") && s.contains('\n'));
    let pid: i32 = texto.split("HIJO:").nth(1).unwrap().split_whitespace().next().unwrap().parse().unwrap();
    sesion.writer.lock().unwrap().write_all(b"salir\n").unwrap();
    sesion.child.wait().unwrap();
    unsafe extern "C" { fn kill(pid: i32, sig: i32) -> i32; }
    assert_eq!(unsafe { kill(pid, 0) }, 0);
    drop(sesion);
    let inicio = Instant::now();
    while unsafe { kill(pid, 0) } == 0 && inicio.elapsed() < Duration::from_secs(2) { std::thread::sleep(Duration::from_millis(10)); }
    assert_ne!(unsafe { kill(pid, 0) }, 0);
}

#[test]
fn gravity_no_finge_aislamiento() {
    let mut cmd = CommandBuilder::new("sh");
    assert!(entorno::preparar(&mut cmd, std::iter::empty(), Some(("agy", Path::new("/cuenta"), Path::new("/cli/agy")))).is_err());
}

#[cfg(unix)]
#[test]
fn emisor_empuja_salida_en_lotes_y_notifica_fin_sin_sondeo() {
    let mut cmd = CommandBuilder::new("/bin/sh");
    cmd.args(["-c", "printf 'HOLA_CANAL\\n'; head -c 25000 /dev/zero | tr '\\0' 'x'; printf '\\nFIN_CANAL\\n'"]);
    entorno::preparar(&mut cmd, std::env::vars_os(), None).unwrap();
    let (tx, rx) = std::sync::mpsc::channel();
    let sesion = iniciar_con_emisor(cmd, 80, 24, Some(Box::new(move |bytes, fin| tx.send((bytes, fin)).is_ok()))).unwrap();
    let mut acumulado = Vec::new();
    let mut vio_fin = false;
    let inicio = Instant::now();
    while !vio_fin && inicio.elapsed() < Duration::from_secs(5) {
        if let Ok((lote, fin)) = rx.recv_timeout(Duration::from_millis(200)) {
            assert!(lote.len() <= MAX_LOTE, "Cada lote debe respetar MAX_LOTE");
            acumulado.extend(lote);
            if fin { vio_fin = true; }
        }
    }
    assert!(vio_fin, "El emisor debe notificar fin al terminar el proceso");
    let texto = String::from_utf8_lossy(&acumulado);
    assert!(texto.contains("HOLA_CANAL"));
    assert!(texto.contains("FIN_CANAL"));
    assert!(texto.matches('x').count() >= 25000);
    drop(sesion);
}

#[test]
fn orden_de_inicio_de_sesion_por_proveedor_y_cuenta() {
    assert_eq!(super::orden_inicio_sesion("codex", false), "\"$QUIMERA_CLI\" login\n");
    assert_eq!(super::orden_inicio_sesion("codex", true), "\"$QUIMERA_CLI\" login\n");
    assert_eq!(super::orden_inicio_sesion("claude", true), "\"$QUIMERA_CLI\" auth login\n");
    assert_eq!(super::orden_inicio_sesion("claude", false), "\"$QUIMERA_CLI\" setup-token\n");
}
