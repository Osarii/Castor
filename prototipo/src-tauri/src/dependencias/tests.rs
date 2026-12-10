use super::*;
use fiber_rs::safe_git::{archivos_modificados, inicializar_repo_desechable};

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repo() -> (Temporal, PathBuf, PathBuf) {
    let tmp =
        Temporal(std::env::temp_dir().join(format!("quimera-plan-deps-{}", uuid::Uuid::new_v4())));
    let repo = tmp.0.join("repo");
    let data = tmp.0.join("datos");
    fs::create_dir_all(&data).unwrap();
    inicializar_repo_desechable(&repo).unwrap();
    (tmp, repo, data)
}

fn agregar(repo: &Path, archivo: &str, texto: &str) -> String {
    fs::write(repo.join(archivo), texto).unwrap();
    git_seguro(repo, &["add", "--", archivo]).unwrap();
    git_seguro(
        repo,
        &[
            "-c",
            "user.name=Prueba",
            "-c",
            "user.email=test@local.invalid",
            "commit",
            "-m",
            archivo,
        ],
    )
    .unwrap();
    head_sha(repo).unwrap()
}

#[test]
fn la_preparacion_generada_es_valida_para_fiber_y_se_aprueba_una_vez() {
    let (_tmp, repo, data) = repo();
    let base = agregar(&repo, "Cargo.lock", "");
    let ruta = ruta_permiso(&repo, &data).unwrap();
    let mut permiso = Permiso::default();
    let mut propuesta = oferta(&repo, &base, &data, &permiso).unwrap().unwrap();
    // Esta prueba valida el contrato y no depende de qué incluya PATH.
    propuesta.plan.faltantes.clear();
    assert!(!propuesta.aprobado && propuesta.red && !propuesta.requiere_revision);
    let commit = aplicar(&repo, &data, &propuesta, &mut permiso, &ruta).unwrap();
    assert_eq!(head_sha(&repo).unwrap(), commit);
    assert!(archivos_modificados(&repo).unwrap().is_empty());
    assert_eq!(
        padre_preparacion(&repo, &commit, &data).unwrap().as_deref(),
        Some(base.as_str())
    );
    assert_eq!(
        git_seguro(&repo, &["diff", "--name-only", &base, &commit]).unwrap(),
        ".gitignore\ncastor.json"
    );
    let plan = preparacion::plan_aprobado(&repo, &commit, Some(&data))
        .unwrap()
        .unwrap();
    assert_eq!(plan.preparacion, propuesta.comandos);
    assert!(plan.preparacion[0].contains("cargo fetch --locked"));
    let propuesta = oferta(&repo, &commit, &data, &permiso).unwrap().unwrap();
    assert!(propuesta.aprobado);
    assert_eq!(
        aplicar(&repo, &data, &propuesta, &mut permiso, &ruta).unwrap(),
        commit
    );
    let otro = agregar(&repo, "castor.json", r#"{"preparacion":["echo distinto"]}"#);
    assert!(
        !preparacion::estado(&repo, &otro, Some(&data))
            .unwrap()
            .aprobado
    );
    assert!(
        oferta(&repo, &otro, &data, &permiso)
            .unwrap()
            .unwrap()
            .personalizado
    );
}

#[test]
fn el_permiso_automatico_pide_revision_para_codigo_de_instalacion() {
    let (_tmp, repo, data) = repo();
    let ruta = ruta_permiso(&repo, &data).unwrap();
    guardar_permiso(
        &ruta,
        &Permiso {
            automatico: true,
            hash_generado: None,
        },
    )
    .unwrap();
    al_integrar(&repo, &data).unwrap();
    let base = agregar(
        &repo,
        "castor.json",
        r#"{"preparacion":["echo personalizado"]}"#,
    );
    let error = al_integrar(&repo, &data).unwrap_err();
    assert!(error.contains("Permitir instalar dependencias"), "{error}");
    assert_eq!(head_sha(&repo).unwrap(), base);
    assert!(
        !preparacion::estado(&repo, &base, Some(&data))
            .unwrap()
            .aprobado
    );
}

#[test]
fn guardar_el_plan_no_incluye_cambios_del_usuario() {
    let (_tmp, repo, data) = repo();
    let base = agregar(&repo, "Cargo.lock", "");
    fs::write(repo.join("cambio.txt"), "del usuario").unwrap();
    let ruta = ruta_permiso(&repo, &data).unwrap();
    let mut permiso = Permiso::default();
    let mut propuesta = oferta(&repo, &base, &data, &permiso).unwrap().unwrap();
    propuesta.plan.faltantes.clear();
    assert!(
        aplicar(&repo, &data, &propuesta, &mut permiso, &ruta)
            .unwrap_err()
            .contains("Guarda tus cambios")
    );
    assert_eq!(head_sha(&repo).unwrap(), base);
    assert_eq!(
        fs::read_to_string(repo.join("cambio.txt")).unwrap(),
        "del usuario"
    );
    assert!(!repo.join("castor.json").exists());
}

#[test]
fn autoriza_un_plan_seguro_al_detectarlo_despues_de_la_primera_fase() {
    let (_tmp, repo, data) = repo();
    let ruta = ruta_permiso(&repo, &data).unwrap();
    guardar_permiso(
        &ruta,
        &Permiso {
            automatico: true,
            hash_generado: None,
        },
    )
    .unwrap();
    al_integrar(&repo, &data).unwrap();
    assert!(!repo.join("castor.json").exists());
    let base = agregar(&repo, "Cargo.lock", "");
    al_integrar(&repo, &data).unwrap();
    let preparado = head_sha(&repo).unwrap();
    assert_ne!(preparado, base);
    assert!(
        preparacion::estado(&repo, &preparado, Some(&data))
            .unwrap()
            .aprobado
    );
    al_integrar(&repo, &data).unwrap();
    assert_eq!(head_sha(&repo).unwrap(), preparado);
    revocar(&repo, &data).unwrap();
    al_integrar(&repo, &data).unwrap();
    assert!(
        !preparacion::estado(&repo, &preparado, Some(&data))
            .unwrap()
            .aprobado
    );
}
