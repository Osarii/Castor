//! Una dependencia excepcional se instala en el proyecto después de pausar Fiber.
use fiber_rs::{objetivos::{EstadoTarea, Objetivo}, objetivos_store::ObjetivosStore, safe_git::head_sha};
use instalador_rs::{Dependencia, OpcionesInstalacion};
use serde_json::json;
use std::path::Path;

pub(crate) fn resolver(store: &mut dyn ObjetivosStore, objetivo: &Objetivo) -> Result<Objetivo, String> {
    resolver_con_opciones(store, objetivo, &OpcionesInstalacion::default())
}

pub(crate) fn resolver_con_opciones(store: &mut dyn ObjetivosStore, objetivo: &Objetivo, opciones: &OpcionesInstalacion) -> Result<Objetivo, String> {
    let Some(i) = objetivo.tareas.iter().position(|t| t.estado == EstadoTarea::EsperandoAprobacion && t.motivo.starts_with("NECESITA_DEPENDENCIA:")) else { return Ok(objetivo.clone()); };
    let t = &objetivo.tareas[i];
    let paquete = t.motivo.trim_start_matches("NECESITA_DEPENDENCIA:").trim();
    let m = &t.entrada.variantes[t.variante].manifiesto;
    let repo = m["project"]["repo"].as_str().ok_or("Falta la carpeta del proyecto")?;
    let deps = [Dependencia { nombre: paquete.into(), version: "*".into(), desarrollo: false, ecosistema: String::new() }];
    let resultado = (|| {
        if m.pointer("/datos_proyecto/dependencia_reintentada").and_then(|v| v.as_bool()) == Some(true) {
            return Err("La fase ya pidió una dependencia adicional. Revisa el plan antes de continuar.".to_owned());
        }
        instalador_rs::validar_dependencias(&deps)?;
        instalador_rs::instalar_proyecto(Path::new(repo), &deps, opciones)?;
        head_sha(Path::new(repo))
    })();
    store.cambiar(&objetivo.id, "dependencia_adicional", &mut |o| {
        match &resultado {
            Ok(base) => {
                for tarea in &mut o.tareas {
                    if tarea.integrada_en.is_some() || tarea.estado == EstadoTarea::EnCurso { continue; }
                    for v in &mut tarea.entrada.variantes { v.manifiesto["project"]["base_commit"] = json!(base); }
                    tarea.base_integrada = Some(base.clone());
                }
                let t = &mut o.tareas[i];
                for v in &mut t.entrada.variantes {
                    if v.manifiesto["datos_proyecto"].is_null() { v.manifiesto["datos_proyecto"] = json!({}); }
                    v.manifiesto["datos_proyecto"]["dependencia_reintentada"] = json!(true);
                }
                t.estado = EstadoTarea::Pendiente;
                t.checkpoint = None;
                t.rama_fase = None;
                t.commit_fase = None;
                t.intento_aprobado = true;
                t.motivo = format!("Dependencia {paquete} instalada por Quimera; reintentando la fase una vez.");
            }
            Err(causa) => o.tareas[i].motivo = format!("No se pudo agregar la dependencia: {causa}"),
        }
        Ok(())
    })
}
