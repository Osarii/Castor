//! Comando Tauri `objetivos` para trabajo persistente en Quimera.

use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use fiber_rs::evidence::EvidenciaCorrida;
use quimera_design_mode::store::Store;

pub(crate) mod despacho;

/// Comando unificado de objetivos persistentes según el contrato.
///
/// Recibe `accion` y `datos`, delegando en el motor de autonomía de `fiber_rs`.
#[tauri::command]
pub async fn objetivos(
    app: tauri::AppHandle,
    accion: String,
    datos: Value,
) -> Result<Value, String> {
    if crate::prueba_ui::activa() && !matches!(
        accion.as_str(),
        "listar" | "listar_si_cambio" | "listar_plantillas" | "eventos" | "historial" | "reporte" | "trabajando" | "estado_carpeta"
    ) {
        return Err("Los objetivos están en modo de consulta durante la prueba de interfaz".into());
    }
    validar_confirmacion(&accion, &datos)?;
    if accion == "crear" && datos["tareas"].as_array().is_some_and(|t| t.len() == 1) {
        return Err("Revisa el plan de fases antes de empezar. Una fase única requiere justificación del planificador.".into());
    }
    let data_dir = crate::rutas_datos::directorio_datos_o_temporal(&app);

    let ejecutor: Arc<dyn fiber_rs::runner::EjecutorMision> = if crate::prueba_ui::activa() {
        Arc::new(fiber_rs::runner::EjecutorFailClosed)
    } else {
        Arc::new(despacho::EjecutorPorManifiesto::nuevo(data_dir.clone()))
    };

    // Un comando síncrono bloquea la ventana (hilo principal): se ejecuta en un hilo aparte.
    // El almacén usa un bloqueo exclusivo, así que las acciones que lo abren se serializan;
    // el diagnóstico de proveedores no lo usa y corre sin esperar.
    tauri::async_runtime::spawn_blocking(move || {
        if matches!(accion.as_str(), "comprobar_proveedores" | "listar_si_cambio" | "eventos" | "historial") {
            return fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos);
        }
        if accion == "cancelar_fase" {
            return despacho::cancelar_fase(&data_dir, &datos);
        }
        if accion == "volver_a_auditar" {
            return fiber_rs::autonomia::comando(&data_dir, ejecutor, &accion, datos);
        }
        let id = datos.get("id").and_then(Value::as_str).map(str::to_owned);
        if accion == "trabajando" {
            return Ok(serde_json::json!({ "trabajando": despacho::trabajando(id.as_deref().ok_or("Falta parámetro 'id'")?) }));
        }
        esperar_recuperacion();
        let _turno = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        if accion == "recuperar_interrumpida" {
            despacho::recuperar_interrumpida(&data_dir, id.as_deref().ok_or("Falta parámetro 'id'")?)?;
            return Ok(serde_json::json!({ "ok": true }));
        }
        if accion == "reanudar_fase" {
            let id = id.as_deref().ok_or("Falta parámetro 'id'")?;
            if !despacho::trabajando(id) {
                let o = fiber_rs::objetivos_store::JsonObjetivosStore::listar_solo_lectura(&data_dir)?
                    .into_iter().find(|o| o.id == id).ok_or("Objetivo desconocido")?;
                if o.tareas.iter().any(|t| Some(t.entrada.id.as_str()) == datos["tarea"].as_str()
                    && t.estado == fiber_rs::objetivos::EstadoTarea::EnCurso) {
                    despacho::recuperar_interrumpida(&data_dir, id)?;
                }
            }
        }
        if accion == "continuar" {
            despacho::prevalidar_inicio(&data_dir, id.as_deref().ok_or("Falta parámetro 'id'")?, datos["plan_aprobado"] == true)?;
        }
        let mut resultado = comando_con_reintento(&data_dir, ejecutor, &accion, datos)?;
        // Aprobar en la tarjeta también reanuda el objetivo: hay que despachar igual que con «continuar».
        let reanudado = matches!(accion.as_str(), "aprobar_tarea" | "reanudar_fase" | "reejecutar_fase" | "reintentar_fase") && resultado.get("pausado") == Some(&Value::Bool(false));
        if accion == "confirmar_integracion" {
            if let Some(id) = id {
                let mut store = fiber_rs::objetivos_store::StorePorOperacion::nuevo(data_dir.clone());
                if let Ok(objetivo) = fiber_rs::objetivos_store::ObjetivosStore::obtener(&store, &id) {
                    let actualizado = crate::dependencias::fases::despues_de_integrar(&mut store, &data_dir, &objetivo, true)?;
                    if actualizado.revision_plan != objetivo.revision_plan || actualizado.pausado != objetivo.pausado
                        || actualizado.avisos != objetivo.avisos
                    {
                        resultado = serde_json::to_value(actualizado).map_err(|e| e.to_string())?;
                    }
                }
                despacho::despertar_cierre(&data_dir, &id);
            }
        } else if accion == "continuar" || reanudado {
            if let Err(e) = despacho::despertar(data_dir.clone(), id.unwrap_or_default()) {
                let _ = comando_con_reintento(&data_dir, Arc::new(despacho::EjecutorPorManifiesto::nuevo(data_dir.clone())), "pausar", serde_json::json!({"id":resultado["id"]}));
                return Err(e);
            }
        } else if accion == "pausar" || accion == "cancelar" {
            despacho::cancelar_misiones_del_objetivo(&resultado);
        }
        Ok(resultado)
    })
    .await
    .map_err(|e| format!("Fallo interno del hilo de objetivos: {e}"))?
}

fn validar_confirmacion(accion: &str, datos: &Value) -> Result<(), String> {
    if accion == "reintentar_fase" && datos["confirmado"] != true {
        return Err("Reintentar una fase requiere confirmación explícita del usuario".into());
    }
    if matches!(accion, "continuar" | "aprobar_tarea" | "reanudar_fase" | "recuperar_ultima" | "reejecutar_fase" | "recuperar_interrumpida") && datos.get("confirmado") != Some(&Value::Bool(true)) {
        return Err(match accion { "continuar" => "Continuar requiere confirmación explícita del operador", "aprobar_tarea" => "Aprobar una tarea requiere confirmación explícita del operador", "reanudar_fase" => "Reanudar una fase requiere confirmación explícita", "reejecutar_fase" => "Reejecutar una fase requiere confirmación explícita del operador", "recuperar_interrumpida" => "Recuperar una fase interrumpida requiere confirmación explícita del operador", _ => "Recuperar una entrega requiere confirmación explícita del operador" }.into());
    }
    Ok(())
}

pub(crate) fn reintentar_si_bloqueado<T, F>(mut op: F) -> Result<T, String>
where
    F: FnMut() -> Result<T, String>,
{
    for _ in 0..20 {
        match op() {
            Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(20)),
            resultado => return resultado,
        }
    }
    op()
}

pub(crate) fn comando_con_reintento(data: &std::path::Path, ejecutor: Arc<dyn fiber_rs::runner::EjecutorMision>, accion: &str, datos: Value) -> Result<Value, String> {
    reintentar_si_bloqueado(|| fiber_rs::autonomia::comando(data, ejecutor.clone(), accion, datos.clone()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ruta_fase_rechaza_traversal() {
        let dir = std::env::temp_dir().join(format!("fase-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("objetivos-resultados")).unwrap();
        assert!(ruta_fase(&dir, "../../secreto").is_err());
        let id = "00000000-0000-4000-8000-000000000000";
        std::fs::write(dir.join("objetivos-resultados").join(format!("{id}.json")), "{}").unwrap();
        assert!(ruta_fase(&dir, id).unwrap().starts_with(std::fs::canonicalize(&dir).unwrap()));
        #[cfg(unix)] {
            let fuera = std::env::temp_dir().join(format!("fuera-{}.json", uuid::Uuid::new_v4()));
            std::fs::write(&fuera, "{}").unwrap();
            let enlace = dir.join("objetivos-resultados").join("11111111-1111-4111-8111-111111111111.json");
            std::os::unix::fs::symlink(&fuera, &enlace).unwrap();
            assert!(ruta_fase(&dir, "11111111-1111-4111-8111-111111111111").is_err());
            let _ = std::fs::remove_file(fuera);
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reintentar_si_bloqueado_reintenta_solo_errores_de_bloqueo() {
        let mut intentos = 0;
        let ok = reintentar_si_bloqueado(|| {
            intentos += 1;
            if intentos < 3 { Err("STORE_LOCKED: ocupado".into()) } else { Ok(intentos) }
        });
        assert_eq!(ok, Ok(3));

        let mut fallos = 0;
        let err: Result<(), String> = reintentar_si_bloqueado(|| {
            fallos += 1;
            Err("otro error".into())
        });
        assert_eq!(err, Err("otro error".into()));
        assert_eq!(fallos, 1);
    }

    #[test]
    fn continuar_requiere_confirmacion_explicita() {
        assert!(validar_confirmacion("continuar", &json!({"id":"uno"})).is_err());
        assert!(validar_confirmacion("continuar", &json!({"id":"uno","confirmado":false})).is_err());
        assert!(validar_confirmacion("continuar", &json!({"id":"uno","confirmado":true})).is_ok());
    }

    #[test]
    fn aprobar_tarea_requiere_confirmacion_explicita() {
        assert!(validar_confirmacion("aprobar_tarea", &json!({"id":"uno"})).is_err());
        assert!(validar_confirmacion("aprobar_tarea", &json!({"confirmado":true})).is_ok());
    }

    #[test]
    fn reejecutar_fase_requiere_confirmacion_explicita() {
        assert!(validar_confirmacion("reejecutar_fase", &json!({"id":"uno","tarea":"a"})).is_err());
        assert!(validar_confirmacion("reejecutar_fase", &json!({"id":"uno","tarea":"a","confirmado":true})).is_ok());
    }

    #[test]
    fn recuperar_ultima_requiere_confirmacion_explicita() {
        assert!(validar_confirmacion("recuperar_ultima", &json!({"id":"uno","tarea":"fase-1"})).is_err());
        assert!(validar_confirmacion("recuperar_ultima", &json!({"id":"uno","tarea":"fase-1","confirmado":true})).is_ok());
    }

    #[test]
    fn esperar_recuperacion_coordina_arranque_en_segundo_plano() {
        let (tx, rx) = std::sync::mpsc::channel();
        *RECUPERACION.0.lock().unwrap() = true;
        let fin = FinRecuperacion;
        let hilo = std::thread::spawn(move || {
            esperar_recuperacion();
            tx.send(()).unwrap();
        });
        assert!(rx.recv_timeout(std::time::Duration::from_millis(30)).is_err());
        drop(fin);
        rx.recv_timeout(std::time::Duration::from_secs(1)).expect("debe despertar al terminar la recuperación");
        hilo.join().unwrap();
    }
}

pub(crate) static CERROJO: std::sync::Mutex<()> = std::sync::Mutex::new(());
static RECUPERACION: (std::sync::Mutex<bool>, std::sync::Condvar) =
    (std::sync::Mutex::new(false), std::sync::Condvar::new());

struct FinRecuperacion;
impl Drop for FinRecuperacion {
    fn drop(&mut self) {
        let mut pendiente = RECUPERACION.0.lock().unwrap_or_else(|e| e.into_inner());
        *pendiente = false;
        RECUPERACION.1.notify_all();
    }
}

pub(crate) fn esperar_recuperacion() {
    let mut pendiente = RECUPERACION.0.lock().unwrap_or_else(|e| e.into_inner());
    while *pendiente {
        pendiente = RECUPERACION.1.wait(pendiente).unwrap_or_else(|e| e.into_inner());
    }
}

pub(crate) fn iniciar_recuperacion(data_dir: PathBuf) {
    *RECUPERACION.0.lock().unwrap_or_else(|e| e.into_inner()) = true;
    tauri::async_runtime::spawn_blocking(move || {
        let _fin = FinRecuperacion;
        let _turno = CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let recuperacion = (|| -> Result<(), String> {
            let mut store = fiber_rs::objetivos_store::JsonObjetivosStore::abrir(&data_dir)?;
            fiber_rs::objetivo_reinicio::recuperar(&mut store, &data_dir)?;
            // Después de recuperar los intentos: confirma resultados sin commit y borra worktrees de fase sobrantes.
            fiber_rs::fases_reconciliar::reconciliar(&mut store, &data_dir)?;
            let objetivos = fiber_rs::objetivos_store::ObjetivosStore::listar(&store)?;
            drop(store);
            for o in objetivos.iter().filter(|o| despacho::pendiente_al_arrancar(o)) {
                if let Err(e) = despacho::despertar(data_dir.clone(), o.id.clone()) {
                    log::warn!("No se pudo despertar el objetivo {}: {e}", o.id);
                }
            }
            Ok(())
        })();
        if let Err(error) = recuperacion {
            eprintln!("No se pudieron recuperar misiones pendientes al arrancar: {error}");
        }
    });
}

fn ruta_fase(dir: &std::path::Path, run_id: &str) -> Result<PathBuf, String> {
    uuid::Uuid::parse_str(run_id).map_err(|_| "ID de corrida inválido".to_string())?;
    let root = std::fs::canonicalize(dir).map_err(|e| e.to_string())?;
    let store = std::fs::canonicalize(dir.join("objetivos-resultados")).map_err(|e| e.to_string())?;
    if !store.starts_with(&root) { return Err("Almacén de evidencia fuera del directorio de datos".into()); }
    let path = std::fs::canonicalize(store.join(format!("{run_id}.json"))).map_err(|e| e.to_string())?;
    if path.parent() != Some(store.as_path()) { return Err("Evidencia fuera del almacén".into()); }
    Ok(path)
}

#[tauri::command]
pub async fn fase_evidencia(
    app: tauri::AppHandle,
    run_id: String,
    project_id: String,
    capture_id: Option<String>,
    momento: Option<String>,
    incluir_capturas: Option<bool>,
) -> Result<Value, String> {
    let dir = crate::rutas_datos::directorio_datos(&app)?;
    let design_dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("design-mode");
    let cargar_capturas = incluir_capturas.unwrap_or(false) || capture_id.is_some();
    tauri::async_runtime::spawn_blocking(move || {
        esperar_recuperacion();
        let _guard = if capture_id.is_some() {
            Some(CERROJO.lock().unwrap_or_else(|e| e.into_inner()))
        } else {
            None
        };
        let path = match ruta_fase(&dir, &run_id) {
            Ok(path) => path,
            Err(error) if capture_id.is_none() && uuid::Uuid::parse_str(&run_id).is_ok() => {
                let arranque = fiber_rs::actividad_corrida::leer(&dir, &run_id, 0)?.pasos.into_iter()
                    .find(|p| p.tipo == "arranque_fase").and_then(|p| p.cuerpo);
                if let Some(arranque) = arranque {
                    return Ok(serde_json::json!({"evidence":{"run_id":run_id,"status":"RUNNING","receipts":[],
                        "changed_files":[],"extra":{"arranque_fase":arranque}},"captures":[],"before":null,"after":null}));
                }
                return Err(error);
            }
            Err(error) => return Err(error),
        };
        let mut ev: EvidenciaCorrida = serde_json::from_slice(&std::fs::read(&path).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if !cargar_capturas {
            return Ok(serde_json::json!({"evidence": ev, "captures": [], "before": null, "after": null}));
        }
        fiber_rs::datos_locales::crear_directorio(&design_dir).map_err(|e| e.to_string())?;
        let store = Store::open(&design_dir.join("annotations.sqlite"))?;
        let mut captures = store.captures(&project_id)?;
        if ev.project_id != project_id && (ev.before_capture_id.is_some() || ev.after_capture_id.is_some()) {
            captures.extend(store.captures(&ev.project_id)?.into_iter().filter(|c|
                Some(&c.id) == ev.before_capture_id.as_ref() || Some(&c.id) == ev.after_capture_id.as_ref()));
        }
        if let Some(id) = capture_id {
            let capture = captures.iter().find(|c| c.id == id && c.project_id == project_id).ok_or("Captura no encontrada en este proyecto")?;
            if capture.original.screenshot.is_none() && capture.original.paint.is_empty() { return Err("La captura no contiene una vista visible".into()); }
            match momento.as_deref() {
                Some("antes") => ev.before_capture_id = Some(id),
                Some("despues") => ev.after_capture_id = Some(id),
                _ => return Err("Momento de captura inválido".into()),
            }
            fiber_rs::objetivo_resultado::guardar_resultado(&dir, &ev)?;
        }
        let before = captures.iter().find(|c| Some(c.id.as_str()) == ev.before_capture_id.as_deref());
        let after = captures.iter().find(|c| Some(c.id.as_str()) == ev.after_capture_id.as_deref());
        Ok(serde_json::json!({"evidence":ev,"captures":captures,"before":before,"after":after}))
    }).await.map_err(|e| e.to_string())?
}
