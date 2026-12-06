use serde_json::{json, Value};

pub(super) fn herramienta(name: &str, description: &str, schema: Value) -> Value {
    json!({"name":name,"description":description,"inputSchema":schema})
}
pub(super) fn obj(props: Value, required: &[&str]) -> Value {
    json!({"type":"object","properties":props,"required":required,"additionalProperties":false})
}
pub(super) fn herramientas() -> Vec<Value> {
    let mut lista = vec![
        herramienta(
            "objetivos_listar",
            "Lista objetivos y estado de tareas.",
            obj(json!({}), &[]),
        ),
        herramienta(
            "objetivo_estado",
            "Lee el estado completo de un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta("objetivo_esperar", "Espera un cambio de estado o hasta timeout_s (1..=120; predeterminado 30).", obj(json!({"id":{"type":"string"},"timeout_s":{"type":"integer","minimum":1,"maximum":120}}), &["id"])),
        herramienta(
            "fase_resultado",
            "Lee resultado de una corrida por UUID.",
            obj(json!({"run_id":{"type":"string"}}), &["run_id"]),
        ),
        herramienta(
            "actividad_corrida",
            "Lee actividad JSONL de una corrida.",
            obj(
                json!({"mision":{"type":"string"},"desde":{"type":"integer","minimum":0}}),
                &["mision"],
            ),
        ),
        herramienta(
            "objetivo_crear",
            "Crea objetivo pausado (contrato NuevoObjetivo). Completo es el modo predeterminado y exige permisos_confirmados: true tras aprobación explícita de la persona. Ejemplo tras esa aprobación: {\"solicitud_id\":\"<uuid v4>\",\"titulo\":\"T\",\"permisos_confirmados\":true,\"tareas\":[{\"id\":\"principal\",\"criterio\":\"texto\",\"revision_manual\":true,\"variantes\":[{\"agente\":\"codex\",\"manifiesto\":{\"schema\":\"orchestor.mission/v1\",\"project\":{\"id\":\"p\",\"repo\":\"/ruta/abs/repo\",\"base_commit\":\"<sha HEAD de 40 hex>\",\"test_command\":\"python3 -m unittest\"},\"objective\":\"texto\",\"assignments\":[{\"id\":\"a\",\"agent\":\"codex\",\"write_scope\":[\"src/saludo.py\"]}],\"authorized_files\":[\"src/saludo.py\"],\"budget\":{\"max_provider_invocations\":3,\"max_repairs\":0}}}]}]}. El patrón ** autoriza todo el proyecto excepto rutas protegidas; también se admiten rutas relativas y dir/**. El repo debe ser git y base_commit su HEAD.",
            obj(
                json!({
                    "solicitud_id":{"type":"string","format":"uuid"},
                    "titulo":{"type":"string"},
                    "politica":{"type":"object"},
                    "permisos_confirmados":{"type":"boolean","description":"Debe ser true solo tras aprobación explícita de la persona para Completo (modo predeterminado)."},
                    "tareas":{"type":"array","items":{"type":"object"}},
                    "cuenta_codex":{"type":["string","null"]}
                }),
                &["solicitud_id", "titulo", "tareas"],
            ),
        ),
        herramienta(
            "objetivo_continuar",
            "Reanuda un objetivo; requiere confirmación explícita.",
            obj(
                json!({"id":{"type":"string"},"confirmado":{"type":"boolean"}}),
                &["id", "confirmado"],
            ),
        ),
        herramienta(
            "objetivo_pausar",
            "Pausa un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta(
            "objetivo_cancelar",
            "Cancela un objetivo.",
            obj(json!({"id":{"type":"string"}}), &["id"]),
        ),
        herramienta(
            "fase_cancelar",
            "Cancela solo una fase en curso de un objetivo y elimina su worktree.",
            obj(json!({"id":{"type":"string"},"tarea":{"type":"string"}}), &["id", "tarea"]),
        ),
        herramienta(
            "fase_reejecutar",
            "Tras un conflicto de integración, descarta la rama de la fase y la ejecuta de nuevo sobre el HEAD actual; consume cuota y requiere confirmación.",
            obj(json!({"id":{"type":"string"},"tarea":{"type":"string"},"confirmado":{"type":"boolean"}}), &["id", "tarea", "confirmado"]),
        ),
        herramienta(
            "tarea_volver_a_auditar",
            "Audita nuevamente el candidato original sin volver a implementar. Requiere confirmación.",
            obj(json!({"id":{"type":"string"},"tarea":{"type":"string"},"confirmado":{"const":true}}), &["id", "tarea", "confirmado"]),
        ),
        herramienta(
            "tarea_aprobar",
            "Aprueba tarea y autoriza consumo; requiere confirmación.",
            obj(
                json!({"id":{"type":"string"},"tarea":{"type":"string"},"confirmado":{"type":"boolean"}}),
                &["id", "tarea", "confirmado"],
            ),
        ),
        herramienta(
            "integracion_confirmar",
            "Integra la rama de una fase concurrente verificada (sin base_commit) o confirma el SHA base integrado a mano.",
            obj(
                json!({"id":{"type":"string"},"tarea":{"type":"string"},"base_commit":{"type":"string"}}),
                &["id", "tarea"],
            ),
        ),
        herramienta(
            "tarea_recuperar_ultima",
            "Recupera una entrega parcial verificando el checkpoint; requiere escritura habilitada y confirmación explícita.",
            obj(json!({"id":{"type":"string"},"tarea":{"type":"string"},"confirmado":{"const":true}}), &["id", "tarea", "confirmado"]),
        ),
        herramienta(
            "captura_pantalla",
            "Captura exclusivamente una ventana de Quimera en macOS; la captura por URL está deshabilitada; requiere CASTOR_MCP_PERMITIR_CAPTURA=1.",
            obj(json!({
                "objetivo":{"type":"object","properties":{"tipo":{"const":"ventana"},"app":{"const":"Quimera"}},"required":["tipo","app"],"additionalProperties":false},
                "espera_ms":{"type":"integer","minimum":0,"maximum":10000},
                "etiqueta":{"type":"string","pattern":"^[a-z0-9_-]{1,40}$"}
            }), &["objetivo"]),
        ),
        herramienta("ui_snapshot", "Lee título, URL y elementos interactivos visibles de la ventana de Quimera; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({}), &[])),
        herramienta("ui_click", "Activa un elemento del último ui_snapshot; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"ref":{"type":"string","minLength":1,"maxLength":32}}), &["ref"])),
        herramienta("ui_escribir", "Escribe en un campo por referencia; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"ref":{"type":"string","minLength":1,"maxLength":32},"texto":{"type":"string","maxLength":10000},"enviar":{"type":"boolean"}}), &["ref","texto"])),
        herramienta("ui_tecla", "Envía una tecla o combinación de hasta cuatro modificadores (Control/Ctrl, Meta/Cmd/⌘, Shift, Alt) y una tecla permitida; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"tecla":{"type":"string","minLength":1,"maxLength":32}}), &["tecla"])),
        herramienta("ui_esperar", "Espera texto visible hasta timeout_ms (1..=30000); requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({"texto":{"type":"string","minLength":1,"maxLength":1000},"timeout_ms":{"type":"integer","minimum":1,"maximum":30000}}), &["texto"])),
        herramienta("ui_texto", "Lee el texto visible de la ventana; requiere CASTOR_MCP_PERMITIR_UI=1.", obj(json!({}), &[])),
    ];
    lista.extend(crate::contratos::mcp::herramientas());
    lista
}

