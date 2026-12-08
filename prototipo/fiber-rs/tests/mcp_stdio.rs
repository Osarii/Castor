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
    let mut obj = serde_json::json!({"solicitud_id":sid,"titulo":"Prueba MCP","tareas":[{"id":"principal","criterio":"Cambiar archivo","revision_manual":true,"variantes":[{"agente":"codex","manifiesto":man}]}],
        "plan_confirmado":true,"pedido_aceptado":"Cambiar src/a.rs",
        "fases":[{"id":"cambio","titulo":"Cambio","area":"backend","detalle":"Cambiar archivo","objetivo":"Cambiar src/a.rs",
            "archivos":["src/a.rs"],"pasos":["Editar"],"criterios":["Compila"],"pruebas":["true"],
            "motivo_fase_unica":"Cambio de un solo archivo"}]});
    let mut rechazos = vec![call(20, "objetivo_crear", obj.clone())];
    for valor in [serde_json::json!(false), serde_json::json!("true")] {
        let mut sin_confirmacion = obj.clone();
        sin_confirmacion["permisos_confirmados"] = valor;
        rechazos.push(call(21, "objetivo_crear", sin_confirmacion));
    }
    let respuestas = enviar(&dir, true, &rechazos);
    assert_eq!(respuestas.len(), rechazos.len());
    for respuesta in respuestas {
        assert_eq!(respuesta["result"]["isError"], true, "{respuesta}");
        assert_eq!(
            respuesta["result"]["content"][0]["text"],
            "El modo Completo requiere confirmación explícita",
            "{respuesta}"
        );
    }
    obj["permisos_confirmados"] = serde_json::json!(true);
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
    let crear = out[1]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "objetivo_crear")
        .unwrap();
    assert_eq!(
        crear["inputSchema"]["properties"]["permisos_confirmados"]["type"],
        "boolean"
    );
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
    let estado: serde_json::Value =
        serde_json::from_str(out[3]["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(estado["politica"]["permisos"], "completo");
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
                serde_json::json!({"id":sid,"tarea":"principal","confirmado":true}),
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
    out = enviar(
        &dir,
        true,
        &[
            call(
                12,
                "tarea_recuperar_ultima",
                serde_json::json!({"id":sid,"tarea":"principal"}),
            ),
            call(
                13,
                "tarea_recuperar_ultima",
                serde_json::json!({"id":sid,"tarea":"principal","confirmado":false}),
            ),
            call(
                14,
                "tarea_recuperar_ultima",
                serde_json::json!({"id":sid,"tarea":"principal","confirmado":"true"}),
            ),
        ],
    );
    assert_eq!(out.len(), 3);
    for respuesta in out {
        assert_eq!(respuesta["result"]["isError"], true, "{respuesta}");
        assert!(
            respuesta["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("confirmarla"),
            "{respuesta}"
        );
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn proceso_stdio_captura_exige_permiso_y_rechaza_urls_y_ventanas_ajenas() {
    let dir = std::env::temp_dir().join(format!("mcp-captura-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let objetivos = [
        serde_json::json!({"tipo":"ventana","app":"Quimera"}),
        serde_json::json!({"tipo":"url","url":"http://127.0.0.1:1/"}),
        serde_json::json!({"tipo":"url","url":"http://localhost:5173/"}),
        serde_json::json!({"tipo":"url","url":"http://[::1]:5173/"}),
        serde_json::json!({"tipo":"url","url":"https://example.invalid/"}),
        serde_json::json!({"tipo":"ventana","app":"Terminal"}),
    ];
    let mensajes: Vec<_> =
        std::iter::once(serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}))
            .chain(objetivos.iter().enumerate().map(|(i, objetivo)| {
                call(
                    i as u64 + 2,
                    "captura_pantalla",
                    serde_json::json!({"objetivo":objetivo}),
                )
            }))
            .collect();
    let out = enviar_con_captura(&dir, false, false, &mensajes);
    let herramienta = out[0]["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["name"] == "captura_pantalla")
        .unwrap();
    let esquema = &herramienta["inputSchema"]["properties"]["objetivo"];
    assert_eq!(esquema["properties"]["tipo"]["const"], "ventana");
    assert_eq!(esquema["properties"]["app"]["const"], "Quimera");
    assert_eq!(out.len(), mensajes.len());
    for respuesta in &out[1..] {
        assert_eq!(respuesta["result"]["isError"], true, "{respuesta}");
        assert!(
            respuesta["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("CASTOR_MCP_PERMITIR_CAPTURA=1"),
            "{respuesta}"
        );
    }
    let out = enviar_con_captura(&dir, false, true, &mensajes[2..]);
    assert_eq!(out.len(), objetivos.len() - 1);
    for (respuesta, objetivo) in out.iter().zip(&objetivos[1..]) {
        assert_eq!(respuesta["result"]["isError"], true, "{respuesta}");
        let contenido = respuesta["result"]["content"].as_array().unwrap();
        assert!(contenido.iter().all(|c| c["type"] == "text"), "{respuesta}");
        let esperado = if objetivo["tipo"] == "url" {
            "Captura por URL deshabilitada: falta aislamiento de red por origen"
        } else {
            "Solo se permite capturar la ventana de Quimera"
        };
        assert_eq!(contenido[0]["text"], esperado);
    }
    assert!(!dir.join("capturas-mcp").exists());
    std::fs::remove_dir_all(dir).unwrap();
}
