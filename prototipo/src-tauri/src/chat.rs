//! Comando Tauri del chat de orquestación.
use fiber_rs::chat::{clasificar, plan_por_fases, ContextoChat, Intencion};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Arc};
use tauri::Manager;

#[derive(Deserialize)]
pub struct EntradaChat {
    proyecto_id: String,
    repo: String,
    base_commit: String,
    test_command: Option<String>,
    #[serde(default)]
    archivos_codigo: Vec<String>,
    #[serde(default)]
    archivos_pruebas: Vec<String>,
    carpeta_docs: Option<String>,
    objetivo_id: Option<String>,
}

#[tauri::command]
pub async fn chat_quimera(
    app: tauri::AppHandle,
    mensaje: String,
    contexto: EntradaChat,
) -> Result<Value, String> {
    let intencion = clasificar(&mensaje);
    if intencion == Intencion::Construir {
        let repo_preparacion = contexto.repo.clone();
        let prompt_preparacion = mensaje.clone();
        let data_preparacion = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from)
            .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
            .unwrap_or_else(|| app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("/tmp/castor")).join("fiber"));
        super::vista_fases::preparar_en_segundo_plano(data_preparacion, prompt_preparacion, repo_preparacion);
        let contexto_plan = ContextoChat {
                proyecto_id: contexto.proyecto_id,
                repo: contexto.repo,
                base_commit: contexto.base_commit,
                test_command: contexto.test_command,
                archivos_codigo: contexto.archivos_codigo,
                archivos_pruebas: contexto.archivos_pruebas,
                carpeta_docs: contexto.carpeta_docs,
                agente_primario: "codex".into(),
                agente_reemplazo: "antigravity".into(),
            };
        let mensaje_plan = mensaje.clone();
        let plan = tauri::async_runtime::spawn_blocking(move || {
            plan_por_fases(&mensaje_plan, &contexto_plan)
        })
        .await
        .map_err(|e| format!("Fallo interno del hilo de planificación: {e}"))??;
        return Ok(
            json!({"intencion":"construir","respuesta":"Plan de seis fases listo para revisar.","plan":plan,"objetivo_id":null}),
        );
    }
    if intencion == Intencion::Ayuda {
        return Ok(
            json!({"intencion":"ayuda","respuesta":"Describe un objetivo o escribe estado, informe, pausa, sigue o cancela.","plan":null,"objetivo_id":null}),
        );
    }
    let nombre = match intencion {
        Intencion::Estado => "estado",
        Intencion::Informe => "informe",
        Intencion::Pausar => "pausar",
        Intencion::Continuar => "continuar",
        Intencion::Cancelar => "cancelar",
        _ => unreachable!(),
    };
    let Some(id) = contexto.objetivo_id.filter(|s| !s.trim().is_empty()) else {
        return Ok(
            json!({"intencion":nombre,"respuesta":"No hay un objetivo seleccionado.","plan":null,"objetivo_id":null}),
        );
    };
    if requiere_confirmacion(intencion) {
        let respuesta = if intencion == Intencion::Continuar {
            "Confirma en la interfaz para continuar el objetivo. Esto puede ejecutar agentes y consumir cuota."
        } else {
            "Confirma en la interfaz para cancelar el objetivo."
        };
        return Ok(json!({"intencion":nombre,"respuesta":respuesta,"plan":null,"objetivo_id":id}));
    }
    let data_dir = std::env::var_os("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or_else(|| {
            app.path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("/tmp/castor"))
                .join("fiber")
        });
    tauri::async_runtime::spawn_blocking(move || {
        let _turno = super::objetivos::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let ejecutor: Arc<dyn fiber_rs::runner::EjecutorMision> = Arc::new(super::objetivos::despacho::EjecutorPorManifiesto::nuevo(data_dir.clone()));
        let accion = match intencion {
            Intencion::Estado => "listar", Intencion::Informe => "reporte",
            Intencion::Pausar => "pausar", _ => unreachable!(),
        };
        let datos = if accion == "listar" { json!({}) } else { json!({"id":id}) };
        let mut resultado = fiber_rs::autonomia::comando(&data_dir, ejecutor, accion, datos)?;
        if accion == "listar" {
            resultado = resultado.as_array().and_then(|a| a.iter().find(|o| o["id"] == id)).cloned()
                .ok_or_else(|| format!("No se encontró el objetivo {id}"))?;
        }
        let estado = resultado["estado"].as_str().unwrap_or("desconocido");
        let titulo = resultado["titulo"].as_str().unwrap_or("");
        let respuesta = if accion == "reporte" {
            let m = &resultado["metricas"];
            format!("Informe de {titulo}: estado {estado}; {} de {} fases verificadas, {} fallidas y {} bloqueadas.",
                m["verificadas"], m["total_tareas"], m["fallidas"], m["bloqueadas"])
        } else { format!("Objetivo {titulo}: estado {estado}.") };
        Ok(json!({"intencion":nombre,"respuesta":respuesta,"plan":null,"objetivo_id":id}))
    }).await.map_err(|e| format!("Fallo interno del hilo de chat: {e}"))?
}

fn requiere_confirmacion(intencion: Intencion) -> bool {
    matches!(intencion, Intencion::Continuar | Intencion::Cancelar)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_sigue_solo_solicita_confirmacion() {
        assert!(requiere_confirmacion(clasificar("sigue")));
        assert!(requiere_confirmacion(clasificar("cancela")));
    }
}
