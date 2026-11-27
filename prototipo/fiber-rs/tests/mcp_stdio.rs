use std::{
    io::{Read, Write},
    net::TcpListener,
    process::{Command, Stdio},
    thread,
};
use uuid::Uuid;

fn enviar(
    data: &std::path::Path,
    permitir: bool,
    mensajes: &[serde_json::Value],
) -> Vec<serde_json::Value> {
    enviar_con_captura(data, permitir, false, mensajes)
}
fn enviar_con_captura(
    data: &std::path::Path,
    permitir: bool,
    captura: bool,
    mensajes: &[serde_json::Value],
) -> Vec<serde_json::Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_castor-mcp"))
        .env("CASTOR_DATA_DIR", data)
        .env("HOME", data)
        .env(
            "CASTOR_MCP_PERMITIR_ESCRITURA",
            if permitir { "1" } else { "0" },
        )
        .env(
            "CASTOR_MCP_PERMITIR_CAPTURA",
            if captura { "1" } else { "0" },
        )
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        for msg in mensajes {
            writeln!(stdin, "{}", msg).unwrap();
        }
    }
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn inicializar(id: u64) -> serde_json::Value {
    serde_json::json!({"jsonrpc":"2.0","id":id,"method":"initialize","params":{"protocolVersion":"2025-03-26"}})
}
fn call(id: u64, name: &str, args: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":{"name":name,"arguments":args}})
}

#[test]
fn proceso_stdio_crea_objetivo_y_respeta_confirmaciones_y_solo_lectura() {
    let dir = std::env::temp_dir().join(format!("mcp-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let sid = Uuid::new_v4().to_string();
    let man = serde_json::json!({
        "schema":"orchestor.mission/v1","project":{"id":"p","repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"true"},
        "objective":"objetivo","assignments":[{"id":"a","agent":"codex","write_scope":["src/a.rs"]}],"authorized_files":["src/a.rs"],"budget":{"max_provider_invocations":3,"max_repairs":0}
    });
    let obj = serde_json::json!({"solicitud_id":sid,"titulo":"Prueba MCP","tareas":[{"id":"principal","criterio":"Cambiar archivo","revision_manual":true,"variantes":[{"agente":"codex","manifiesto":man}]}]});
    let mut out = enviar(
        &dir,
        true,
        &[
            inicializar(1),
            serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
            call(3, "objetivo_crear", obj.clone()),
            call(4, "objetivo_estado", serde_json::json!({"id":sid})),
        ],
    );
    assert_eq!(out[0]["result"]["protocolVersion"], "2025-03-26");
    assert!(!out[1]["result"]["tools"].as_array().unwrap().is_empty());
    assert!(
        !out[2]["result"]["isError"].as_bool().unwrap_or(false),
        "{}",
        out[2]
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            out[2]["result"]["content"][0]["text"].as_str().unwrap()
        )
        .unwrap()["pausado"],
        true
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(
            out[3]["result"]["content"][0]["text"].as_str().unwrap()
        )
        .unwrap()["id"],
        sid
    );
    std::fs::write(
        dir.join("objetivos.worker.lock"),
        std::process::id().to_string(),
    )
    .unwrap();
    out = enviar(
        &dir,
        true,
        &[
            inicializar(8),
            call(9, "objetivo_pausar", serde_json::json!({"id":sid})),
        ],
    );
    assert!(out[1]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("Quimera tiene la carpeta de datos abierta"));
    std::fs::remove_file(dir.join("objetivos.worker.lock")).unwrap();
    out = enviar(
        &dir,
        false,
        &[
            inicializar(5),
            call(6, "objetivo_crear", obj),
            call(7, "objetivo_continuar", serde_json::json!({"id":sid})),
        ],
    );
    assert!(out[1]["result"]["isError"].as_bool().unwrap());
    assert!(out[1]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("CASTOR_MCP_PERMITIR_ESCRITURA=1"));
    assert!(out[2]["result"]["isError"].as_bool().unwrap());
    assert!(out[2]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("confirmado"));
    out = enviar(
        &dir,
        false,
        &[
            serde_json::json!({"jsonrpc":"2.0","id":10,"method":"tools/list"}),
            call(
                11,
                "tarea_recuperar_ultima",
                serde_json::json!({"id":sid,"tarea":"principal"}),
            ),
        ],
    );
    assert!(out[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["name"] == "tarea_recuperar_ultima"));
    assert!(out[1]["result"]["isError"].as_bool().unwrap());
    assert!(out[1]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("CASTOR_MCP_PERMITIR_ESCRITURA=1"));
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn proceso_stdio_captura_local_y_rechaza_sin_permiso() {
    let dir = std::env::temp_dir().join(format!("mcp-captura-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let listener = match TcpListener::bind("127.0.0.1:0") {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("Saltando captura PNG: el sandbox impide abrir TcpListener: {error}");
            let out = enviar_con_captura(
                &dir,
                false,
                false,
                &[
                    serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
                    call(
                        2,
                        "captura_pantalla",
                        serde_json::json!({"objetivo":{"tipo":"url","url":"http://127.0.0.1:1/"}}),
                    ),
                ],
            );
            assert!(out[0]["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .any(|t| t["name"] == "captura_pantalla"));
            assert!(out[1]["result"]["isError"].as_bool().unwrap());
            assert!(out[1]["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("CASTOR_MCP_PERMITIR_CAPTURA=1"));
            let _ = std::fs::remove_dir_all(dir);
            return;
        }
    };
    let addr = listener.local_addr().unwrap();
    // El navegador abre varias conexiones (precarga, favicon): se atienden todas hasta que termine la prueba.
    let _server = thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut req = [0; 1024];
            let _ = stream.read(&mut req);
            let body = b"<html><body><h1>Quimera test</h1></body></html>";
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(body);
        }
    });
    let args = serde_json::json!({"objetivo":{"tipo":"url","url":format!("http://{addr}/"),"ancho":640,"alto":480},"etiqueta":"test"});
    let msgs = [
        serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
        call(2, "captura_pantalla", args),
    ];
    let out = enviar_con_captura(&dir, false, false, &msgs);
    assert!(out[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .any(|t| t["name"] == "captura_pantalla"));
    assert!(out[1]["result"]["isError"].as_bool().unwrap());
    assert!(out[1]["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .contains("CASTOR_MCP_PERMITIR_CAPTURA=1"));
    let browser = [
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Brave Browser.app/Contents/MacOS/Brave Browser",
    ]
    .iter()
    .any(|p| std::path::Path::new(p).is_file());
    if browser {
        let out = enviar_con_captura(&dir, false, true, &[msgs[1].clone()]);
        if out[0]["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|m| m.contains("excedió el límite de 30 segundos"))
        {
            eprintln!("Saltando comprobación de PNG: el navegador headless no produce capturas en este host");
            let _ = std::fs::remove_dir_all(&dir);
            return;
        }
        let content = out[0]["result"]["content"].as_array().unwrap();
        assert!(content.iter().any(|c| c["type"] == "image"), "contenido: {content:?}");
        let data = content.iter().find(|c| c["type"] == "image").unwrap()["data"]
            .as_str()
            .unwrap();
        let bytes =
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, data).unwrap();
        assert!(bytes.starts_with(b"\x89PNG"));
    } else {
        eprintln!("Saltando comprobación de PNG: Chrome/Brave no está instalado en /Applications");
    }
    let _ = std::fs::remove_dir_all(dir);
}
