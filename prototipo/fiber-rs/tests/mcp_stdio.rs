use std::{
    io::Write,
    process::{Command, Stdio},
};
use uuid::Uuid;

fn enviar(
    data: &std::path::Path,
    permitir: bool,
    mensajes: &[serde_json::Value],
) -> Vec<serde_json::Value> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_castor-mcp"))
        .env("CASTOR_DATA_DIR", data)
        .env("HOME", data)
        .env(
            "CASTOR_MCP_PERMITIR_ESCRITURA",
            if permitir { "1" } else { "0" },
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
        .contains("Castor tiene la carpeta de datos abierta"));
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
    let _ = std::fs::remove_dir_all(dir);
}
