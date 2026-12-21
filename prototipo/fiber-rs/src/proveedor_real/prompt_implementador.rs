use crate::mission::AsignacionMision;

/// En modo sin ventana, un comando negado corta el turno de Antigravity sin guardar nada.
pub(super) const CONSIGNA_AGY: &str = "\nPara crear o modificar archivos usa solo write_to_file, replace_file_content o multi_replace_file_content (crean las carpetas que falten). Para listar, buscar y leer usa list_dir, find_by_name, grep_search y view_file; no uses la terminal para eso. Con run_command solo puedes correr `bun test`, `bun run build`, `cargo test`, `cargo check` o `cargo build`. En Rust agrega --offline: no hay internet. Cualquier otro comando (find, mkdir, node, npm, rm o varios encadenados) se niega y tu turno termina ahí sin guardar nada. No uses run_workflow ni scripts.";

/// Marca del error de la fase; el reintento la reconoce para repetir la advertencia.
pub(crate) const MARCA_COMANDO_NEGADO: &str = "intentó un comando que no tiene permitido";

/// Comando que Antigravity pidió y se le negó, según su salida `stream-json`.
pub(super) fn comando_negado(stdout: &str) -> Option<String> {
    let eventos: Vec<serde_json::Value> = stdout.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    eventos.iter().find(|e| e["result"]["denied_actions"].as_array()
        .is_some_and(|negadas| negadas.iter().any(|n| n["action"] == "command")))?;
    let pedido = eventos.iter().rev().map(|e| &e["step_update"])
        .find(|p| p["tool_name"] == "run_command" && p["state"] == "ERROR")
        .and_then(|p| p["tool_info"]["parameters"]["CommandLine"].as_str());
    Some(pedido.unwrap_or("(comando sin registrar)").chars().take(200).collect())
}

pub(super) fn prompt_implementador(
    asignacion: &AsignacionMision,
    objetivo: &str,
    instrucciones: &str,
) -> String {
    let restriccion = if matches!(asignacion.agent.as_str(), "agy" | "antigravity") {
        CONSIGNA_AGY
    } else {
        ""
    };
    let dependencias = if crate::dependencias_stack::instalacion_en_fase() { "" } else { crate::dependencias_stack::CONSIGNA };
    format!(
        "Objetivo: {}\nAsignación: {} ({})\nAlcance exacto autorizado: {}\nInstrucciones: {}{}\nLas pruebas corren sin internet; pueden abrir puertos solo en 127.0.0.1. No toques otros archivos ni hagas commit. Si necesitas un navegador para probar, usa solo el de la variable de entorno QUIMERA_NAVEGADOR (executablePath en Playwright o Puppeteer, sin interfaz). Si existe QUIMERA_NAVEGADOR_ARGS, separa su valor por espacios y pasa cada argumento al lanzar el navegador (args en Playwright o Puppeteer). No uses channel 'chrome' ni descargues navegadores, y si QUIMERA_NAVEGADOR no existe no abras navegadores. Al finalizar, no hagas nada más.\n{dependencias}",
        objetivo,
        asignacion.id,
        asignacion.agent,
        asignacion.write_scope.join(", "),
        instrucciones,
        restriccion
    )
    + super::REGLAS_SALIDA_HERRAMIENTAS
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORTADA: &str = concat!(
        r#"{"event":"step_update","step_update":{"state":"ERROR","step_type":"tool","tool_name":"run_command","tool_info":{"parameters":{"CommandLine":"find . -maxdepth 3"}}}}"#, "\n",
        "jetski: no output produced\n",
        r#"{"event":"result","result":{"status":"SUCCESS","denied_actions":[{"action":"command","display_name":"Bash"}]}}"#,
    );

    #[test]
    fn reconoce_el_comando_negado_de_antigravity() {
        assert_eq!(comando_negado(CORTADA).as_deref(), Some("find . -maxdepth 3"));
        assert!(comando_negado(r#"{"event":"result","result":{"status":"SUCCESS"}}"#).is_none());
        // Un comando que falló por su cuenta no es un permiso negado.
        assert!(comando_negado(CORTADA.lines().next().unwrap()).is_none());
    }
}
