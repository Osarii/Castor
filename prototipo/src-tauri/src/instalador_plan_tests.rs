use super::*;
use fiber_rs::safe_git::{git_seguro, inicializar_repo_desechable};
use instalador_rs::{ComandoInstalacion, EjecutorComando, SalidaComando};
use std::fs;

struct Gestor { falla: bool }
impl EjecutorComando for Gestor {
    fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
        if !self.falla && c.ecosistema == "Bun" { fs::write(c.repo.join("bun.lock"), "dependencias resueltas").unwrap(); }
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
    let plan = PlanProyecto { fases:vec![fase], dependencias:vec![dep("zod"), instalador_rs::Dependencia { ecosistema: "cargo".into(), ..dep("tauri-cli") }] };
    instalar_y_guardar_con_opciones(&data, "clave", &repo, &plan, &OpcionesInstalacion::con_ejecutor(Gestor { falla:true })).unwrap_err();
    // Como tras reiniciar: sin estado en memoria.
    ESTADOS.get_or_init(Default::default).lock().unwrap().remove(repo.to_string_lossy().as_ref());
    let estado = estado_de(Some(&data), repo.to_string_lossy().into_owned());
    assert_eq!(estado.estado, "fallida");
    assert_eq!(estado.fases, ["Base"]);
    assert_eq!(estado.omitidas, ["tauri-cli"]);
    let guardado = leer_plan(&data, "clave").unwrap().unwrap();
    instalar_y_guardar_con_opciones(&data, "clave", &repo, &guardado, &OpcionesInstalacion::con_ejecutor(Gestor { falla:false })).unwrap();
    assert!(!ruta_fallo(&data, &repo).exists());
    assert!(!fs::read_to_string(repo.join("package.json")).unwrap().contains("tauri-cli"));
    fs::remove_dir_all(raiz).unwrap();
}

fn vigilia_legado() -> PlanProyecto {
    use fiber_rs::planificacion_fases::FasePrevista;
    let fases = [
        ("F1", "Datos locales y alineación de palabras en Rust", "backend",
            &["src-tauri/src/lib.rs", "src-tauri/tests/alineacion.rs", "Cargo.toml", "src-tauri/Cargo.toml"][..], &[][..], "cargo test --offline"),
        ("F2", "Biblioteca y tema editorial de Noches blancas", "frontend",
            &["src/App.svelte", "src/App.test.ts"][..], &["F1"][..], "bun test"),
        ("F3", "Reproductor karaoke y pulido de la sincronización", "integracion",
            &["src-tauri/build.rs", "src-tauri/tauri.conf.json", "src-tauri/src/main.rs", "src/App.svelte", "src/App.test.ts"][..], &["F1", "F2"][..], "cargo test --offline"),
        ("F4", "Servidor de libros y reproducción remota", "integracion",
            &["servidor/src/lib.rs", "servidor/tests/http_real.rs", "src/App.svelte", "src/App.test.ts", "Cargo.toml", "servidor/Cargo.toml"][..], &["F1", "F2", "F3"][..], "cargo test --offline"),
    ].into_iter().map(|(id, titulo, area, archivos, deps, cmd)| FasePrevista {
        id: id.into(), titulo: titulo.into(), area: area.into(),
        objetivo: titulo.into(), detalle: titulo.into(), pasos: vec!["Implementar el objetivo".into()],
        criterios: vec!["Pasan las pruebas de la fase".into()], pruebas: vec!["Ejecutar las pruebas".into()],
        archivos: archivos.iter().map(|p| (*p).into()).collect(),
        depende_de: Some(deps.iter().map(|p| (*p).into()).collect()),
        ruta_captura: (area != "backend").then(|| "/".into()),
        comando_pruebas: Some(cmd.into()), ..Default::default()
    }).collect();
    let dependencias = ["tauri-build", "tauri-cli"].map(|nombre| instalador_rs::Dependencia {
        nombre: nombre.into(), version: "2".into(), desarrollo: true, ecosistema: "cargo".into(),
    }).to_vec();
    PlanProyecto { fases, dependencias }
}

fn plantilla_vigilia(repo: &Path, base: &str) -> fiber_rs::objetivos::NuevoObjetivo {
    serde_json::from_value(serde_json::json!({
        "solicitud_id": uuid::Uuid::new_v4(), "titulo": "Vigilia libros", "politica": fiber_rs::objetivos::Politica::default(),
        "tareas": [{"id": "base", "criterio": "Crear Vigilia", "variantes": [{
            "agente": "codex", "manifiesto": {
                "schema": "orchestor.mission/v1",
                "project": {"id": "vigilia", "repo": repo, "base_commit": base, "test_command": "cargo test --offline"},
                "objective": "Crear Vigilia", "authorized_files": ["**"],
                "assignments": [{"id": "codex-1", "agent": "codex", "write_scope": ["**"]}]
            }
        }]}]
    })).unwrap()
}

#[test]
fn vigilia_reproduce_el_error_de_alcance_del_plan_guardado() {
    let repo = std::env::temp_dir().join(format!("vigilia-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&repo).unwrap();
    fs::write(repo.join("package.json"), "{}").unwrap();
    let fases = vigilia_legado().fases;
    fiber_rs::planificacion_fases::validar_detalle_con_contexto(&fases, Some(&repo), None).unwrap();
    for ruta in fases.iter().flat_map(|f| &f.archivos) {
        crate::coordinador_alcance::validar(repo.to_str().unwrap(), ruta).unwrap();
    }
    let objetivo = plantilla_vigilia(&repo, "0123456789abcdef0123456789abcdef01234567");
    let error = fiber_rs::objetivo_fases::crear_por_fases(objetivo, &fases).unwrap_err();
    assert_eq!(error, "«Datos locales y alineación de palabras en Rust» propone Cargo.toml fuera del alcance autorizado.");
    fs::remove_dir_all(repo).unwrap();
}


#[test]
fn crear_proyecto_vigilia_prepara_el_workspace_antes_de_la_fase_uno() {
    use serde_json::json;
    struct CargoLocal;
    impl EjecutorComando for CargoLocal {
        fn ejecutar(&self, c: &ComandoInstalacion) -> Result<SalidaComando, String> {
            if c.ecosistema != "Cargo" || c.comando.starts_with("cargo add ") {
                if c.ecosistema == "Cargo" {
                    assert_eq!(c.comando, "cargo add --manifest-path src-tauri/Cargo.toml tauri-build@2 --build");
                    assert!(!c.repo.join("src-tauri/build.rs").exists());
                }
                return Ok(SalidaComando { exito: true, codigo: Some(0), stdout: String::new(), stderr: String::new() });
            }
            assert_eq!(c.comando, "cargo fetch");
            let salida = std::process::Command::new(env!("CARGO")).args(["fetch", "--offline"])
                .current_dir(&c.repo).output().map_err(|e| e.to_string())?;
            Ok(SalidaComando {
                exito: salida.status.success(), codigo: salida.status.code(),
                stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
            })
        }
    }

    let repo = std::env::temp_dir().join(format!("vigilia-cargo-{}", uuid::Uuid::new_v4()));
    inicializar_repo_desechable(&repo).unwrap();
    fs::write(repo.join("package.json"), "{}").unwrap();
    git_seguro(&repo, &["add", "package.json"]).unwrap();
    git_seguro(&repo, &["-c", "user.name=Pruebas", "-c", "user.email=pruebas@local", "commit", "-m", "Base Bun"]).unwrap();
    let base = head_sha(&repo).unwrap();
    let legado = vigilia_legado();
    let plan = crate::vista_fases::preparar_plan_para_crear(
        repo.to_str().unwrap(), &legado.fases, None, legado.dependencias, None,
    ).unwrap();
    let objetivo = fiber_rs::objetivo_fases::crear_por_fases(plantilla_vigilia(&repo, &base), &plan.fases).unwrap();
    crate::coordinador_alcance::validar_plan(&objetivo).unwrap();
    for variante in objetivo.tareas.iter().flat_map(|t| &t.variantes) {
        for ruta in ["Cargo.toml", "src-tauri/Cargo.toml", "servidor/Cargo.toml", "Cargo.lock"] {
            assert!(!variante.manifiesto["authorized_files"].as_array().unwrap().contains(&json!(ruta)));
            assert!(!variante.manifiesto["assignments"][0]["write_scope"].as_array().unwrap().contains(&json!(ruta)));
        }
    }
    let opciones = OpcionesInstalacion::con_ejecutor(CargoLocal);
    let instalada = completar_cargo_pendiente_con_opciones(&repo, &plan, &opciones).unwrap().unwrap();
    assert_eq!(instalada, head_sha(&repo).unwrap());
    assert_eq!(estado_de(None, repo.to_string_lossy().into_owned()).omitidas, ["tauri-cli"]);
    assert!(completar_cargo_pendiente_con_opciones(&repo, &plan, &opciones).unwrap().is_none());
    assert_eq!(git_seguro(&repo, &["log", "-1", "--format=%s"]).unwrap(), "Dependencias del proyecto");
    assert_eq!(git_seguro(&repo, &["rev-parse", "HEAD^"]).unwrap(), base);
    assert_eq!(fs::read_to_string(repo.join("Cargo.toml")).unwrap(),
        "[workspace]\nresolver = \"2\"\nmembers = [\"servidor\",\"src-tauri\"]\n");
    for crate_dir in ["src-tauri", "servidor"] {
        assert!(git_seguro(&repo, &["show", &format!("HEAD:{crate_dir}/Cargo.toml")]).unwrap()
            .contains(&format!("name = {crate_dir:?}")));
        assert_eq!(fs::read(repo.join(crate_dir).join("src/lib.rs")).unwrap(), b"");
    }
    assert!(!repo.join("src-tauri/build.rs").exists());
    assert!(repo.join("Cargo.lock").is_file());
    let salida = std::process::Command::new(env!("CARGO")).args(["test", "--offline", "--locked"])
        .current_dir(&repo).output().unwrap();
    assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    fs::remove_dir_all(repo).unwrap();
}
