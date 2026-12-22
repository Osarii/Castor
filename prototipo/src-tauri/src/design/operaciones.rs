use super::*;
use super::guardado;
use quimera_design_mode::{edicion::Cambio, inspection::Element};

fn elegido(session: &Session, data: &Value) -> Result<Element, String> {
    let page = session.page.as_ref().ok_or("Carga una página primero")?;
    if data["session_id"].as_str() != Some(&page.session_id) {
        return Err("La selección pertenece a otra navegación".into());
    }
    let node = data["node"].as_u64().ok_or("Nodo requerido")?;
    page.elements.iter().find(|e| u64::from(e.node) == node).cloned()
        .ok_or_else(|| "Elemento no encontrado".into())
}

pub(super) fn ejecutar(app_handle: tauri::AppHandle, directory: PathBuf, project: String, session: Session, action: String, data: Value) -> Result<Value, String> {
        let open_store = || -> Result<Store, String> {
            fiber_rs::datos_locales::crear_directorio(&directory).map_err(|e| e.to_string())?;
            Store::open(&directory.join("annotations.sqlite"))
        };
        let id = data["id"].as_str().unwrap_or("");
        let comment = data["comment"].as_str().unwrap_or("");
        match action.as_str() {
            "starter_page" => Ok(json!({"path":source::create_starter_page(&session.root)?})),
            "files" => {
                serde_json::to_value(source::explore(&session.root)?).map_err(|e| e.to_string())
            }
            "read_file" => Ok(json!(source::read_source(
                &session.root,
                data["path"].as_str().ok_or("Archivo requerido")?
            )?)),
            // Escribe un texto o un estilo en su archivo, sin agente.
            "edit_apply" => {
                let element = elegido(&session, &data)?;
                let cambio: Cambio = serde_json::from_value(data["edit"].clone()).map_err(|e| e.to_string())?;
                let antes = guardado::pendientes(&session.root);
                let operacion = open_store()?.edit_directly(&project, &session.root, &element, &cambio)?;
                let archivos: Vec<String> = operacion.files.iter().map(|f| f.path.clone()).collect();
                let guardada = guardado::guardar(&session.root, &antes, &archivos, "Diseño: cambio desde la página");
                Ok(json!({"id":operacion.id,"files":archivos,"saved":guardada}))
            }
            // Lo que un agente necesita para cambiar estas anotaciones, leído del proyecto.
            "mission_scope" => {
                let ids: Vec<String> = serde_json::from_value(data["annotation_ids"].clone()).map_err(|e| e.to_string())?;
                let mut files: Vec<String> = Vec::new();
                for a in open_store()?.list(&project)?.iter().filter(|a| ids.contains(&a.id)) {
                    for c in source::locate(&session.root, &a.element)? {
                        let prueba = c.file.contains(".test.") || c.file.split('/').any(|p| matches!(p, "tests" | "pruebas" | "docs"));
                        if !prueba && !c.file.ends_with(".map") && !files.contains(&c.file) && files.len() < 12 {
                            files.push(c.file);
                        }
                    }
                }
                Ok(json!({"base_commit":fiber_rs::safe_git::head_sha(&session.root)?,"files":files}))
            }
            "prepare_context" => {
                let annotations: Vec<String> =
                    serde_json::from_value(data["annotation_ids"].clone())
                        .map_err(|e| e.to_string())?;
                let captures: Vec<String> = serde_json::from_value(data["capture_ids"].clone())
                    .map_err(|e| e.to_string())?;
                open_store()?.prepare_context(&project, &session.root, &annotations, &captures)
            }
            "agent_start" => {
                if data["confirmed"] != true {
                    return Err("Confirma el consumo de cuota para ejecutar Fiber".into());
                }
                let mut active = session.agent.lock().map_err(|e| e.to_string())?;
                if active
                    .as_ref()
                    .is_some_and(|r| r.status()["status"] == "running")
                {
                    return Err("Ya hay una misión en curso".into());
                }
                let manifest =
                    serde_json::from_value(data["manifest"].clone()).map_err(|e| e.to_string())?;
                let annotations = serde_json::from_value(data["annotation_ids"].clone())
                    .map_err(|e| e.to_string())?;
                let run = crate::design_agent::start(
                    app_handle,
                    &project,
                    &session.root,
                    directory,
                    manifest,
                    annotations,
                    data["before_capture_id"].as_str().map(str::to_owned),
                )?;
                let value = run.status();
                *active = Some(run);
                Ok(value)
            }
            "agent_status" => Ok(session
                .agent
                .lock()
                .map_err(|e| e.to_string())?
                .as_ref()
                .map(|r| r.status())
                .unwrap_or(json!({"status":"idle"}))),
            "agent_cancel" => {
                if let Some(r) = session.agent.lock().map_err(|e| e.to_string())?.as_ref() {
                    r.stop();
                }
                Ok(json!(true))
            }
            "server_start" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                if let Some(process) = server.as_mut()
                    && process.running()?
                {
                    return Err("El servidor ya está iniciado".into());
                }
                server.take();
                fiber_rs::datos_locales::crear_directorio(&directory).map_err(|e| e.to_string())?;
                let log = directory.join(format!("dev-{}.log", uuid::Uuid::new_v4()));
                let process = DevServer::start(&session.root, &log)?;
                let url = process.url();
                *server = Some(process);
                Ok(json!({"started":true,"log":log,"url":url}))
            }
            "server_status" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                let running = match server.as_mut() {
                    Some(process) => process.running()?,
                    None => false,
                };
                let process = server.as_ref();
                Ok(json!({"running":running,"url":process.and_then(DevServer::url),"output":process.map(DevServer::output).unwrap_or_default()}))
            }
            "server_stop" => {
                let mut server = session.server.lock().map_err(|e| e.to_string())?;
                if let Some(mut process) = server.take() {
                    process.stop()?;
                }
                Ok(json!(true))
            }
            "captures" => {
                serde_json::to_value(open_store()?.captures(&project)?).map_err(|e| e.to_string())
            }
            "capture_save" => {
                let page = session
                    .pending_capture
                    .clone()
                    .filter(|p| data["session_id"].as_str() == Some(p.session_id.as_str()))
                    .or_else(|| session.page.clone())
                    .ok_or("Carga una página primero")?;
                if data["session_id"].as_str() != Some(page.session_id.as_str()) {
                    return Err("Captura de otra navegación".into());
                }
                let mut page = (*page).clone();
                // La vista propia no manda imágenes: la foto se toma al guardar.
                if page.screenshot.is_none()
                    && let Some(browser) = &session.browser
                    && let Motor::Nativa(v) = &mut *browser.lock().map_err(|e| e.to_string())?
                {
                    page = Snapshot { session_id: page.session_id, elements: page.elements, ..v.foto()? };
                }
                let drawings =
                    serde_json::from_value(data["drawings"].clone()).map_err(|e| e.to_string())?;
                serde_json::to_value(open_store()?.save_capture(
                    &project,
                    page,
                    drawings,
                    comment.into(),
                )?)
                .map_err(|e| e.to_string())
            }
            "capture_delete" => {
                open_store()?.delete_capture(&project, id)?;
                Ok(json!(true))
            }
            "operations" => {
                serde_json::to_value(open_store()?.operations(&project)?).map_err(|e| e.to_string())
            }
            "operation_begin" => {
                let paths: Vec<String> =
                    serde_json::from_value(data["paths"].clone()).map_err(|e| e.to_string())?;
                let annotations: Vec<String> =
                    serde_json::from_value(data["annotation_ids"].clone())
                        .map_err(|e| e.to_string())?;
                serde_json::to_value(open_store()?.begin_operation(
                    &project,
                    &session.root,
                    &paths,
                    annotations,
                )?)
                .map_err(|e| e.to_string())
            }
            "operation_capture_after" => {
                let store = open_store()?;
                let operation = store
                    .operations(&project)?
                    .into_iter()
                    .find(|o| o.id == id)
                    .ok_or("Operación no encontrada")?;
                if operation.root != session.root {
                    return Err("Operación de otro repositorio".into());
                }
                let annotations = store.list(&project)?;
                let mut checks = Vec::new();
                for a in annotations
                    .iter()
                    .filter(|a| operation.annotation_ids.contains(&a.id))
                {
                    let result = if let Some(browser) = &session.browser {
                        browser
                            .lock()
                            .map_err(|e| e.to_string())?
                            .inspect(json!({"selector":a.element.selector}))
                    } else {
                        session
                            .page
                            .as_ref()
                            .and_then(|p| {
                                p.elements.iter().find(|e| e.selector == a.element.selector)
                            })
                            .map(|e| json!({"element":e}))
                            .ok_or("Elemento no encontrado".into())
                    };
                    checks.push(match result {
                        Ok(value) => {
                            json!({"selector":a.element.selector,"exists":true,"observed":value})
                        }
                        Err(error) => {
                            json!({"selector":a.element.selector,"exists":false,"error":error})
                        }
                    });
                }
                serde_json::to_value(store.record_visual(
                    &project,
                    id,
                    data["capture_id"].as_str().ok_or("Captura requerida")?,
                    json!(checks),
                )?)
                .map_err(|e| e.to_string())
            }
            "operation_finish" => serde_json::to_value(open_store()?.finish_operation(
                &project,
                id,
                data["verification"].clone(),
            )?)
            .map_err(|e| e.to_string()),
            "operation_diff" => Ok(json!(open_store()?.operation_diff(&project, id)?)),
            "operation_revert" => {
                let antes = guardado::pendientes(&session.root);
                let operacion = open_store()?.revert_operation(&project, id, &session.root)?;
                let archivos: Vec<String> = operacion.files.iter().map(|f| f.path.clone()).collect();
                guardado::guardar(&session.root, &antes, &archivos, "Diseño: deshace un cambio");
                serde_json::to_value(operacion).map_err(|e| e.to_string())
            }
            "annotations" => {
                serde_json::to_value(open_store()?.list(&project)?).map_err(|e| e.to_string())
            }
            "delete" => {
                open_store()?.delete(&project, id)?;
                Ok(json!(true))
            }
            "update" => serde_json::to_value(open_store()?.update(&project, id, comment)?)
                .map_err(|e| e.to_string()),
            "annotate" | "locate" => {
                let page = session.page.ok_or("Carga una página primero")?;
                if data["session_id"].as_str() != Some(&page.session_id) {
                    return Err("La selección pertenece a otra navegación".into());
                }
                let node = data["node"].as_u64().ok_or("Nodo requerido")?;
                let e = page
                    .elements
                    .iter()
                    .find(|e| u64::from(e.node) == node)
                    .cloned()
                    .ok_or("Elemento no encontrado")?;
                if action == "locate" {
                    return serde_json::to_value(source::locate(&session.root, &e)?)
                        .map_err(|e| e.to_string());
                }
                serde_json::to_value(open_store()?.create(
                    &project,
                    &page.session_id,
                    &page.url,
                    e,
                    comment,
                )?)
                .map_err(|e| e.to_string())
            }
            _ => Err("Operación de Design Mode desconocida".into()),
        }
}
