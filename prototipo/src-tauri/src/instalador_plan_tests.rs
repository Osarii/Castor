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
    assert_eq!(estado_de(None, repo.to_string_lossy().into_owned()).estado, "fallida");
    let guardado = leer_plan(&data, "prueba").unwrap().unwrap();
    instalar_con_opciones(&repo, &guardado, &OpcionesInstalacion::con_ejecutor(Gestor { falla:false })).unwrap();
    assert_eq!(estado_de(None, repo.to_string_lossy().into_owned()).estado, "listo");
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

#[test]
fn fallo_de_instalacion_conserva_las_fases_tras_reiniciar_y_solo_reinstala() {
    let raiz = std::env::temp_dir().join(format!("fallo-guardado-{}", uuid::Uuid::new_v4()));
    let repo = raiz.join("repo"); let data = raiz.join("data");
    inicializar_repo_desechable(&repo).unwrap();
    let dep = |nombre: &str| instalador_rs::Dependencia { nombre:nombre.into(), version:"1".into(), desarrollo:false, ecosistema:String::new() };
    let fase = fiber_rs::planificacion_fases::FasePrevista { id:"1".into(), titulo:"Base".into(), ..Default::default() };
    let plan = PlanProyecto { fases:vec![fase], dependencias:vec![dep("zod"), dep("tempfile")] };
    instalar_y_guardar_con_opciones(&data, "clave", &repo, &plan, &OpcionesInstalacion::con_ejecutor(Gestor { falla:true })).unwrap_err();
    // Como tras reiniciar: sin estado en memoria.
    ESTADOS.get_or_init(Default::default).lock().unwrap().remove(repo.to_string_lossy().as_ref());
    let estado = estado_de(Some(&data), repo.to_string_lossy().into_owned());
    assert_eq!(estado.estado, "fallida");
    assert_eq!(estado.fases, ["Base"]);
    assert_eq!(estado.omitidas, ["tempfile"]);
    let guardado = leer_plan(&data, "clave").unwrap().unwrap();
    instalar_y_guardar_con_opciones(&data, "clave", &repo, &guardado, &OpcionesInstalacion::con_ejecutor(Gestor { falla:false })).unwrap();
    assert!(!ruta_fallo(&data, &repo).exists());
    assert!(!fs::read_to_string(repo.join("package.json")).unwrap().contains("tempfile"));
    fs::remove_dir_all(raiz).unwrap();
}
