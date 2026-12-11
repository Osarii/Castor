use super::*;
use fiber_rs::safe_git::{archivos_modificados, inicializar_repo_desechable};

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn repo() -> (Temporal, PathBuf, PathBuf) {
    let mut tmp =
        Temporal(std::env::temp_dir().join(format!("quimera-plan-deps-{}", uuid::Uuid::new_v4())));
    let repo = tmp.0.join("repo");
    let data = tmp.0.join("datos");
    fs::create_dir_all(&data).unwrap();
    inicializar_repo_desechable(&repo).unwrap();
    tmp.0 = tmp.0.canonicalize().unwrap();
    (
        tmp,
        repo.canonicalize().unwrap(),
        data.canonicalize().unwrap(),
    )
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

#[test]
fn la_copia_canonica_usa_el_permiso_automatico_del_proyecto() {
    let (_tmp, repo, data) = repo();
    let base = head_sha(&repo).unwrap();
    let ruta = ruta_permiso(&repo, &data).unwrap();
    guardar_permiso(
        &ruta,
        &Permiso {
            automatico: true,
            hash_generado: None,
        },
    )
    .unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = fiber_rs::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let copia = fase.ruta().canonicalize().unwrap();
    assert!(copia.starts_with(&data));
    assert_eq!(ruta_permiso(&copia, &data).unwrap(), ruta);
    assert!(instalacion::usar_preparador(&copia, &base, &data).unwrap());
    revocar(&copia, &data).unwrap();
    assert!(!instalacion::usar_preparador(&repo, &base, &data).unwrap());
    assert!(!instalacion::usar_preparador(&copia, &base, &data).unwrap());
    fase.eliminar_todo(&data);
}

#[test]
fn el_plan_aprobado_y_su_hash_se_comparten_con_la_copia_canonica() {
    let (_tmp, repo, data) = repo();
    let base = agregar(&repo, "Cargo.lock", "");
    let ruta = ruta_permiso(&repo, &data).unwrap();
    let mut permiso = Permiso {
        automatico: true,
        hash_generado: None,
    };
    let mut propuesta = oferta(&repo, &base, &data, &permiso).unwrap().unwrap();
    propuesta.plan.faltantes.clear();
    let commit = aplicar(&repo, &data, &propuesta, &mut permiso, &ruta).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = fiber_rs::fases_git::FaseWorktree::crear(&data, &repo, &run, &commit).unwrap();
    let copia = fase.ruta().canonicalize().unwrap();
    assert!(
        pruebas::plan_aprobado(&copia, &commit, &data)
            .unwrap()
            .is_some()
    );
    assert_eq!(
        padre_preparacion(&copia, &commit, &data).unwrap(),
        Some(base)
    );
    assert!(instalacion::usar_preparador(&copia, &commit, &data).unwrap());
    revocar(&copia, &data).unwrap();
    assert!(
        pruebas::plan_aprobado(&copia, &commit, &data)
            .unwrap()
            .is_none()
    );
    fase.eliminar_todo(&data);
}

#[test]
fn ni_el_proyecto_ni_los_datos_pueden_contener_al_otro_incluso_desde_una_fase() {
    for repo_en_datos in [true, false] {
        let (tmp, _, _) = repo();
        let (repo, data) = if repo_en_datos {
            (tmp.0.join("datos/proyecto"), tmp.0.join("datos"))
        } else {
            (tmp.0.join("proyecto"), tmp.0.join("proyecto/datos"))
        };
        let base = inicializar_repo_desechable(&repo).unwrap();
        fs::create_dir_all(&data).unwrap();
        let repo = repo.canonicalize().unwrap();
        let data = data.canonicalize().unwrap();
        assert!(ruta_permiso(&repo, &data).unwrap_err().contains("separado"));
        let run = uuid::Uuid::new_v4().to_string();
        let fase = fiber_rs::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        assert!(
            ruta_permiso(&fase.ruta().canonicalize().unwrap(), &data)
                .unwrap_err()
                .contains("separado")
        );
        fase.eliminar_todo(&data);
    }
}

#[test]
fn copia_de_fase_exige_metadato_presente_valido_y_correspondiente() {
    let (_tmp, repo, data) = repo();
    let base = head_sha(&repo).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = fiber_rs::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let copia = fase.ruta().canonicalize().unwrap();
    let meta = data.join("fases-meta").join(format!("{run}.json"));
    let original = fs::read(&meta).unwrap();
    assert!(es_copia_fase(&copia, &data, &run).unwrap());
    fs::remove_file(&meta).unwrap();
    assert!(ruta_permiso(&copia, &data).is_err());
    fs::write(&meta, "inválido").unwrap();
    assert!(ruta_permiso(&copia, &data).is_err());
    let mut ajena = fase.clone();
    ajena.run_id = uuid::Uuid::new_v4().to_string();
    fs::write(&meta, serde_json::to_vec(&ajena).unwrap()).unwrap();
    assert!(!es_copia_fase(&copia, &data, &run).unwrap());
    ajena.run_id = run.clone();
    ajena.ruta = repo.to_string_lossy().into_owned();
    fs::write(&meta, serde_json::to_vec(&ajena).unwrap()).unwrap();
    assert!(!es_copia_fase(&copia, &data, &run).unwrap());
    fs::write(&meta, original).unwrap();
    assert!(es_copia_fase(&copia, &data, &run).unwrap());
    fase.eliminar_todo(&data);
}

#[test]
fn una_rama_o_ubicacion_ajena_no_es_una_copia_de_fase_autorizada() {
    let (_tmp, repo, data) = repo();
    let base = head_sha(&repo).unwrap();
    let run = uuid::Uuid::new_v4().to_string();
    let fase = fiber_rs::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
    let copia = fase.ruta().canonicalize().unwrap();
    assert!(!es_copia_fase(&copia, &data, &uuid::Uuid::new_v4().to_string()).unwrap());
    git_seguro(&copia, &["switch", "-c", "ajena"]).unwrap();
    assert!(
        ruta_permiso(&copia, &data)
            .unwrap_err()
            .contains("separado")
    );
    git_seguro(&copia, &["switch", &fase.rama]).unwrap();
    let ajena = data.join("ajena");
    git_seguro(
        &repo,
        &[
            "worktree",
            "move",
            copia.to_str().unwrap(),
            ajena.to_str().unwrap(),
        ],
    )
    .unwrap();
    assert!(
        ruta_permiso(&ajena, &data)
            .unwrap_err()
            .contains("separado")
    );
    git_seguro(
        &repo,
        &[
            "worktree",
            "move",
            ajena.to_str().unwrap(),
            copia.to_str().unwrap(),
        ],
    )
    .unwrap();
    fase.eliminar_todo(&data);
}
