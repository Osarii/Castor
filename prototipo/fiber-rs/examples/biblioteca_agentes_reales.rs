//! Prueba real de L4: comprueba que Claude, Codex y Gravity lean una skill instalada
//! localmente por Quimera (`.quimera/aportes/biblioteca/` + bloques de contexto).
//!
//! No se ejecuta en `cargo test`. Para correrla manualmente:
//! `QUIMERA_PRUEBA_REAL=1 cargo run --offline --example biblioteca_agentes_reales`

use std::collections::HashMap;
use std::time::Instant;

use fiber_rs::agents::{verificar_agentes_instalados, ConfigAgentes};
use fiber_rs::biblioteca::prueba_real::{
    construir_informe, evaluar_resultado_agente, formatear_tabla, preparar_entorno_prueba,
    preparar_tarea_implementador, prueba_real_habilitada, AGENTES_REALES, ENV_PRUEBA_REAL,
    PALABRA_CLAVE_PRUEBA,
};
use fiber_rs::isolation::{aislamiento_disponible, aislamiento_nativo};

fn main() {
    if !prueba_real_habilitada() {
        println!(
            "Prueba real omitida: define {ENV_PRUEBA_REAL}=1 para ejecutar con claude, codex y agy."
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
            eprintln!("Prueba real de biblioteca interrumpida: {err}");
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

    let entorno = preparar_entorno_prueba(PALABRA_CLAVE_PRUEBA)?;
    let env: HashMap<String, String> = std::env::vars().collect();
    let cfg_base = ConfigAgentes::desde_env(&env, entorno.repo.clone())?;
    let aislamiento = aislamiento_nativo();

    let mut resultados = Vec::with_capacity(AGENTES_REALES.len());
    for &agente in AGENTES_REALES {
        let inicio = Instant::now();
        let ejecucion = verificar_agentes_instalados(&cfg_base, &[agente.cli.to_string()])
            .and_then(|()| preparar_tarea_implementador(&entorno, agente, &cfg_base))
            .and_then(|tarea| aislamiento.ejecutar(&tarea.solicitud));
        let duracion_ms = inicio.elapsed().as_millis() as u64;
        resultados.push(evaluar_resultado_agente(
            agente,
            &entorno.palabra_clave,
            duracion_ms,
            ejecucion,
        ));
    }

    let informe = construir_informe(&entorno.palabra_clave, resultados);
    println!("{}", formatear_tabla(&informe));
    let json = serde_json::to_string_pretty(&informe)
        .map_err(|e| format!("No se pudo serializar el informe JSON: {e}"))?;
    println!("{json}");

    Ok(informe.todos_pasaron)
}
