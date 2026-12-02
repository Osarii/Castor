//! Prueba real de L5: comprueba el flujo reforzado de un servidor MCP local por stdio,
//! su ejecución real en Claude implementador dentro del aislamiento (`--strict-mcp-config`
//! y `--mcp-config`) y la exclusión de MCP en Codex y Gravity.
//!
//! No se ejecuta en `cargo test`. Para correrla manualmente:
//! `QUIMERA_PRUEBA_REAL=1 cargo run --offline --example biblioteca_mcp_real`

use std::collections::HashMap;
use std::time::Instant;

use fiber_rs::agents::{verificar_agentes_instalados, ConfigAgentes};
use fiber_rs::biblioteca::prueba_mcp_real::{
    construir_informe_mcp_real, ejecutar_flujo_reforzado, evaluar_resultado_claude_mcp,
    formatear_tabla_mcp_real, preparar_entorno_mcp_real, preparar_tarea_claude_mcp,
    verificar_exclusion_mcp_agente, VerificacionMcpReal, PALABRA_CLAVE_MCP_REAL,
};
use fiber_rs::biblioteca::prueba_real::{prueba_real_habilitada, ENV_PRUEBA_REAL};
use fiber_rs::isolation::{aislamiento_disponible, aislamiento_nativo};

fn main() {
    if !prueba_real_habilitada() {
        println!(
            "Prueba real omitida: define {ENV_PRUEBA_REAL}=1 para ejecutar la prueba real de MCP reforzado con Claude."
        );
        return;
    }

    match ejecutar() {
        Ok(todos_pasaron) => {
            if !todos_pasaron {
                std::process::exit(1);
            }
        }
        Err(err) => {
            eprintln!("Prueba real de MCP reforzado interrumpida: {err}");
            std::process::exit(1);
        }
    }
}

fn ejecutar() -> Result<bool, String> {
    let (disponible, motivo_aislamiento) = aislamiento_disponible();
    if !disponible {
        return Err(motivo_aislamiento
            .unwrap_or_else(|| "El aislamiento nativo no está disponible en este sistema.".into()));
    }

    let entorno = preparar_entorno_mcp_real(PALABRA_CLAVE_MCP_REAL)?;
    let inicio_flujo = Instant::now();
    let flujo = ejecutar_flujo_reforzado(&entorno)?;
    let duracion_flujo_ms = inicio_flujo.elapsed().as_millis() as u64;

    let mut verificaciones = vec![VerificacionMcpReal {
        id: "flujo_reforzado".into(),
        etiqueta: "Flujo reforzado".into(),
        resultado: "PASS".into(),
        paso: true,
        duracion_ms: duracion_flujo_ms,
        codigo_salida: None,
        motivo: "Analizó ejecución/conexiones, guardó apagado por defecto y activó con doble confirmación.".into(),
        detalle: Some(flujo.resumen.ejecuciones.join("; ")),
    }];

    let env: HashMap<String, String> = std::env::vars().collect();
    let cfg_base = ConfigAgentes::desde_env(&env, entorno.repo.clone())?;
    let tarea_claude = preparar_tarea_claude_mcp(&entorno, &cfg_base)?;

    // Comprobación sin invocar modelos: Codex y Gravity nunca reciben MCP y el informe/interfaz lo dicen.
    let codex = verificar_exclusion_mcp_agente(
        &entorno,
        &tarea_claude.copia,
        &cfg_base,
        "codex",
        "Codex",
        "codex",
    );
    let gravity = verificar_exclusion_mcp_agente(
        &entorno,
        &tarea_claude.copia,
        &cfg_base,
        "antigravity",
        "Gravity",
        "agy",
    );

    // Invocación única de Claude implementador real dentro del aislamiento (tope 180 s).
    let aislamiento = aislamiento_nativo();
    let inicio_claude = Instant::now();
    let ejecucion_claude = verificar_agentes_instalados(&cfg_base, &["claude".to_string()])
        .and_then(|()| aislamiento.ejecutar(&tarea_claude.solicitud));
    let duracion_claude_ms = inicio_claude.elapsed().as_millis() as u64;
    let claude = evaluar_resultado_claude_mcp(
        &entorno.palabra_clave,
        duracion_claude_ms,
        ejecucion_claude,
    );

    verificaciones.push(claude);
    verificaciones.push(codex);
    verificaciones.push(gravity);

    let informe = construir_informe_mcp_real(&entorno.palabra_clave, flujo.resumen, verificaciones);
    println!("{}", formatear_tabla_mcp_real(&informe));
    let json = serde_json::to_string_pretty(&informe)
        .map_err(|e| format!("No se pudo serializar el informe JSON: {e}"))?;
    println!("{json}");

    Ok(informe.todos_pasaron)
}
