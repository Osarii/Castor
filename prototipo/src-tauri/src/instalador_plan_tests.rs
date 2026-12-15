use super::*;
use fiber_rs::safe_git::{git_seguro, inicializar_repo_desechable};
use instalador_rs::{ComandoInstalacion, EjecutorComando, SalidaComando};
use std::fs;

struct Gestor { falla: bool }
impl EjecutorComando for Gestor {
    fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
        if !self.falla { fs::write(c.repo.join("bun.lock"), "dependencias resueltas").unwrap(); }
        Ok(SalidaComando { exito: !self.falla, codigo:Some(if self.falla { 1 } else { 0 }), stdout:String::new(), stderr:if self.falla { "El registro no está disponible".into() } else { String::new() } })
    }
}

#[test]
fn fallo_y_reintento_reutilizan_el_plan_y_guardan_una_causa_clara() {
    let raiz = std::env::temp_dir().join(format!("plan-stack-{}", uuid::Uuid::new_v4()));
    let repo = raiz.join("repo"); let data = raiz.join("data");
    let base = inicializar_repo_desechable(&repo).unwrap();
    let plan = PlanProyecto { fases:vec![], dependencias:vec![instalador_rs::Dependencia { nombre:"zod".into(), version:"^3".into(), desarrollo:false, ecosistema:String::new() }] };
    guardar_plan(&data, "prueba", &plan).unwrap();
    let error = instalar_con_opciones(&repo, &plan, &OpcionesInstalacion::con_ejecutor(Gestor { falla:true })).unwrap_err();
    assert!(error.contains("registro no está disponible"));
    assert_eq!(head_sha(&repo).unwrap(), base);
    assert!(!repo.join("package.json").exists());
    assert_eq!(instalacion_stack_estado(repo.to_string_lossy().into_owned()).estado, "fallida");
    let guardado = leer_plan(&data, "prueba").unwrap().unwrap();
    instalar_con_opciones(&repo, &guardado, &OpcionesInstalacion::con_ejecutor(Gestor { falla:false })).unwrap();
    assert_eq!(instalacion_stack_estado(repo.to_string_lossy().into_owned()).estado, "listo");
    assert_eq!(git_seguro(&repo, &["rev-list", "--count", "HEAD"]).unwrap(), "2");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn sin_manifiesto_ni_dependencias_no_cambia_el_proyecto() {
    let repo = std::env::temp_dir().join(format!("sin-stack-{}", uuid::Uuid::new_v4()));
    let base = inicializar_repo_desechable(&repo).unwrap();
    let plan = PlanProyecto { fases:vec![], dependencias:vec![] };
    instalar_con_opciones(&repo, &plan, &OpcionesInstalacion::con_ejecutor(Gestor { falla:true })).unwrap();
    assert_eq!(head_sha(&repo).unwrap(), base);
    assert!(!repo.join("package.json").exists());
    assert!(git_seguro(&repo, &["status", "--porcelain"]).unwrap().is_empty());
    fs::remove_dir_all(repo).unwrap();
}
