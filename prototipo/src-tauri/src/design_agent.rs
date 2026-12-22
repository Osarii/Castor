//! Runs the existing Fiber executor, preserving its isolation and verification rules.
use quimera_design_mode::{history::scoped_file, source::project_root, store::Store};
use fiber_rs::{
    agents::ejecutor_desde_env,
    mission::{ManifiestoMision, validar_manifiesto},
    runner::EjecutorMision,
};
use serde_json::{Value, json};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};
use tauri::Emitter;
pub struct AgentRun {
    pub id: String,
    pub operation_id: String,
    pub cancel: Arc<AtomicBool>,
    pub result: Arc<Mutex<Value>>,
    executor: Arc<dyn EjecutorMision>,
}
impl AgentRun {
    pub fn status(&self) -> Value {
        let mut value = self
            .result
            .lock()
            .map(|v| v.clone())
            .unwrap_or(json!({"status":"unknown"}));
        value["run_id"] = json!(self.id);
        value["operation_id"] = json!(self.operation_id);
        value["progress"] = self.executor.progreso(&self.id).unwrap_or(Value::Null);
        value
    }
    pub fn stop(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }
}
impl Drop for AgentRun {
    fn drop(&mut self) {
        self.stop();
    }
}
pub fn start(
    app: tauri::AppHandle,
    project: &str,
    root: &Path,
    directory: PathBuf,
    mut manifest: ManifiestoMision,
    annotations: Vec<String>,
    before_capture: Option<String>,
) -> Result<AgentRun, String> {
    if crate::prueba_ui::activa() {
        return Err("El agente de diseño está desactivado en el modo de prueba de interfaz".into());
    }
    if project_root(Path::new(&manifest.project.repo))? != project_root(root)? {
        return Err("El manifiesto apunta a otro repositorio".into());
    }
    for file in &manifest.authorized_files {
        scoped_file(root, file)?;
    }
    manifest.project.id = project.into();
    validar_manifiesto(&manifest)?;
    let _turno = crate::objetivos::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
    let data_dir = crate::rutas_datos::directorio_datos(&app)?;
    let id = uuid::Uuid::new_v4().to_string();
    let reserva = crate::objetivos::despacho::misiones()
        .reservar_en_almacen(project, &data_dir, &id)?;
    let environment = crate::objetivos::despacho::EjecutorPorManifiesto::nuevo(data_dir).entorno();
    let executor = ejecutor_desde_env(manifest.clone(), &environment)?;
    fiber_rs::datos_locales::crear_directorio(&directory).map_err(|e| e.to_string())?;
    let store = Store::open(&directory.join("annotations.sqlite"))?;
    let operation = store.begin_operation(
        project,
        root,
        &manifest.authorized_files,
        annotations.clone(),
    )?;
    if let Some(before) = before_capture {
        store.link_before_capture(project, &operation.id, &before)?;
    }
    store.set_status(project, &annotations, "running")?;
    let cancel = reserva.cancelar.clone();
    let result = Arc::new(Mutex::new(json!({"status":"running"})));
    let run = AgentRun {
        id: id.clone(),
        operation_id: operation.id.clone(),
        cancel: cancel.clone(),
        result: result.clone(),
        executor: executor.clone(),
    };
    let project = project.to_owned();
    let root = root.to_owned();
    let archivos = manifest.authorized_files.clone();
    let antes = crate::design::guardado::pendientes(&root);
    std::thread::spawn(move || {
        let _reserva = reserva;
        let _ = app.emit(
            "agent:started",
            json!({"project_id":project,"run_id":id,"operation_id":operation.id}),
        );
        let evidence = executor.ejecutar(&id, &project, &manifest.objective, &cancel);
        let value = match evidence {
            Ok(e) => serde_json::to_value(e)
                .unwrap_or(json!({"status":"failed","error":"No se pudo serializar la evidencia"})),
            Err(e) => {
                json!({"status":if cancel.load(Ordering::SeqCst){"cancelled"}else{"failed"},"error":e})
            }
        };
        let annotation_status = if cancel.load(Ordering::SeqCst) {
            "cancelled"
        } else if value["status"] == "VERIFIED" {
            "completed"
        } else {
            "failed"
        };
        let persist = Store::open(&directory.join("annotations.sqlite")).and_then(|store| {
            let _ = store.set_status(&project, &annotations, annotation_status);
            store.finish_operation(&project, &operation.id, value.clone())
        });
        let mut value = value;
        if annotation_status == "completed" {
            let tocados: Vec<String> = crate::design::guardado::pendientes(&root)
                .into_iter().filter(|a| archivos.contains(a)).collect();
            value["saved"] = json!(crate::design::guardado::guardar(&root, &antes, &tocados, "Diseño: cambio pedido desde la página"));
        }
        if let Err(e) = persist {
            value["persistence_error"] = json!(e);
        }
        if let Ok(mut r) = result.lock() {
            *r = value.clone();
        }
        let _ = app.emit(
            "agent:completed",
            json!({"project_id":project,"run_id":id,"result":value}),
        );
    });
    Ok(run)
}
