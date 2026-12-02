use super::*;
use crate::biblioteca::{instalacion_disco::bloquear_proyecto, reforzado_politica::validar_url_mcp_remota};

#[test]
fn activacion_espera_el_cerrojo_antes_de_leer_la_version() {
    let dir = temporal("activacion-concurrente");
    let candado = bloquear_proyecto(&dir, "proy-1").unwrap();
    let (envia, recibe) = std::sync::mpsc::channel();
    let copia = dir.clone();
    let hilo = std::thread::spawn(move || {
        let resultado = activar_reforzado(&copia, &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(), id: "mcps/web/fetch".into(),
            commit_sha: COMMIT_A.into(), sha256_total: "a".repeat(64),
            primera_confirmacion: true, segunda_confirmacion: true,
            confirmacion_texto: "ACTIVAR".into(),
        }, 1234);
        envia.send(resultado).unwrap();
    });
    // Sin el arreglo devuelve NO_ENCONTRADO antes de tomar el cerrojo.
    let antes_de_liberar = recibe.recv_timeout(std::time::Duration::from_millis(100));
    drop(candado);
    hilo.join().unwrap();
    assert!(matches!(antes_de_liberar, Err(std::sync::mpsc::RecvTimeoutError::Timeout)));
    assert!(recibe.recv().unwrap().unwrap_err().starts_with("BIBLIOTECA_NO_ENCONTRADO:"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn urls_numericas_ambiguas_y_metadatos_mapeados_se_rechazan_sin_red() {
    for host in ["2852039166", "0xa9fea9fe", "0251.0376.0251.0376", "169.254.169.254",
        "169.254.1.2", "127.1", "0177.0.0.1", "0x7f000001", "[::ffff:a9fe:a9fe]",
        "[0:0:0:0:0:ffff:169.254.169.254]", "[0:0:0:0:0:0:0:0]"] {
        assert!(validar_url_mcp_remota(&format!("https://{host}/")).is_err(), "{host}");
    }
    for url in ["https://api.example/v1", "https://192.168.1.2/mcp", "http://127.0.0.1:3000/",
        "http://localhost/", "http://[::1]/"] {
        assert!(validar_url_mcp_remota(url).is_ok(), "{url}");
    }
}
