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
                for (j, tarea) in o.tareas.iter_mut().enumerate() {
                    if tarea.integrada_en.is_some() || tarea.estado == EstadoTarea::EnCurso { continue; }
                    // El trabajo guardado o por integrar de otra fase sigue sobre su propia base.
                    if j != i && (tarea.checkpoint.is_some() || tarea.rama_fase.is_some()) { continue; }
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

#[cfg(test)]
mod tests {
    use super::*;
    use fiber_rs::objetivos::{CheckpointTarea, NuevoObjetivo};
    use instalador_rs::{ComandoInstalacion, EjecutorComando, SalidaComando};

    struct Gestor;
    impl EjecutorComando for Gestor {
        fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String> {
            std::fs::write(comando.repo.join("bun.lock"), "{}\n").map_err(|e| e.to_string())?;
            Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() })
        }
    }

    #[test]
    fn instalar_una_dependencia_no_mueve_la_base_del_trabajo_guardado_de_otras_fases() {
        let raiz = std::env::temp_dir().join(format!("quimera-faltante-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo");
        fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
        std::fs::write(repo.join("package.json"), "{\"name\":\"app\",\"version\":\"0.1.0\"}\n").unwrap();
        for args in [&["add", "-A"][..], &["commit", "-m", "app"][..]] { fiber_rs::safe_git::git_seguro(&repo, args).unwrap(); }
        let base = head_sha(&repo).unwrap();
        let tareas: Vec<_> = ["pide", "guardada", "por_integrar", "nueva"].map(|id| json!({"id":id,"criterio":id,
            "variantes":[{"agente":"codex","manifiesto":{"schema":"orchestor.mission/v1","objective":id,
                "project":{"id":"p","repo":repo,"base_commit":base},"authorized_files":["src/a.ts"],
                "assignments":[{"id":"a","agent":"codex","write_scope":["src/a.ts"]}]}}]})).into();
        let entrada: NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4(),"titulo":"App","tareas":tareas})).unwrap();
        let mut o = entrada.construir();
        o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
        o.tareas[0].motivo = "NECESITA_DEPENDENCIA: zod".into();
        o.tareas[1].checkpoint = Some(CheckpointTarea { run_id: uuid::Uuid::new_v4().to_string(), base_commit: base.clone(),
            base_rama: None, archivos_tocados: vec!["src/a.ts".into()] });
        o.tareas[2].estado = EstadoTarea::Verificada;
        o.tareas[2].rama_fase = Some("castor/fase/x".into());
        let mut store = fiber_rs::objetivos_store::JsonObjetivosStore::abrir(&raiz.join("data")).unwrap();
        store.crear(&o).unwrap();
        let o = resolver_con_opciones(&mut store, &o, &OpcionesInstalacion::con_ejecutor(Gestor)).unwrap();
        assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente, "{}", o.tareas[0].motivo);
        let nueva = head_sha(&repo).unwrap();
        assert_ne!(nueva, base);
        let bases: Vec<_> = o.tareas.iter().map(|t| t.entrada.variantes[0].manifiesto["project"]["base_commit"].as_str().unwrap()).collect();
        assert_eq!(bases, [&nueva, &base, &base, &nueva]);
        std::fs::remove_dir_all(raiz).unwrap();
    }
}
