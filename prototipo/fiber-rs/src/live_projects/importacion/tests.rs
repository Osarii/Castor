use super::{
    clonado::{comando_clon, informar_progreso},
    *,
};

#[test]
fn url_solo_github_https_y_dos_segmentos() {
    for entrada in [
        "https://github.com/dueno/repo",
        " https://github.com/dueno/repo.git ",
    ] {
        assert_eq!(
            url_github(entrada).unwrap(),
            "https://github.com/dueno/repo"
        );
    }
    for entrada in [
        "file:///tmp/repo",
        "/tmp/repo",
        "--upload-pack=sh",
        "git@github.com:u/r",
        "https://github.com.ejemplo.net/u/r",
        "https://github.com@otro.net/u/r",
        "https://github.com/u/r?x=y",
        "https://github.com/u/r#fragmento",
        "https://github.com/u/r/",
        "https://github.com/u/%2e%2e",
        "https://github.com/u/..",
        "https://github.com/-u/r",
        "https://github.com/u/-r",
        "https://github.com/u/r\\s",
        "https://github.com/u/r/s",
        "https://github.com:443/u/r",
    ] {
        assert!(url_github(entrada).is_err(), "{entrada}");
    }
}

#[test]
fn argumentos_de_clon_y_credencial_efimera() {
    let fuente = url_github("https://github.com/octocat/Hello-World.git").unwrap();
    let cmd = comando_clon(
        Path::new("/tmp"),
        &Origen::Github(fuente),
        Path::new("/tmp/una carpeta; argumento"),
        Some("secreto"),
    );
    let args = cmd
        .get_args()
        .map(|a| a.to_str().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        &args[args.len() - 3..],
        &[
            "--",
            "https://github.com/octocat/Hello-World.git",
            "/tmp/una carpeta; argumento"
        ]
    );
    assert!(!args.iter().any(|a| a.contains("secreto")));
    assert_eq!(
        cmd.get_envs()
            .find(|(k, _)| *k == "GIT_CONFIG_KEY_0")
            .unwrap()
            .1
            .unwrap(),
        "http.https://github.com/.extraHeader"
    );
    assert!(args.contains(&"http.followRedirects=false"));
}

#[test]
fn nombre_de_rama_en_utc() {
    assert_eq!(rama_en(0), "quimera/mejoras-1970-01-01");
    assert_eq!(rama_en(1_709_164_800), "quimera/mejoras-2024-02-29");
    assert_eq!(rama_en(1_735_689_599), "quimera/mejoras-2024-12-31");
    assert_eq!(rama_en(1_735_689_600), "quimera/mejoras-2025-01-01");
}

#[test]
fn carpeta_importada_conserva_original_y_detecta_copia() {
    let raiz = std::env::temp_dir().join(format!("quimera-importacion-{}", Uuid::new_v4()));
    let fuente = raiz.join("proyecto local");
    let base = raiz.join("live-projects/importados");
    crate::safe_git::inicializar_repo_desechable(&fuente).unwrap();
    let head = head_sha(&fuente).unwrap();
    fs::write(fuente.join("pendiente.txt"), "Cambio local").unwrap();
    let origen = Origen::Carpeta(fuente.to_string_lossy().into_owned());
    let Resultado::Importado { proyecto } = importar(
        &base,
        origen.clone(),
        Destino::Predeterminado,
        None,
        || false,
        |_| {},
    )
    .unwrap() else {
        panic!("Se esperaba una copia");
    };
    assert_eq!(proyecto.proyecto.head, head);
    assert!(proyecto.nota.is_some());
    assert!(!Path::new(&proyecto.proyecto.repo_root)
        .join("pendiente.txt")
        .exists());
    assert_eq!(
        git_seguro(&fuente, &["branch", "--show-current"]).unwrap(),
        "main"
    );
    assert_eq!(
        git_seguro(
            Path::new(&proyecto.proyecto.repo_root),
            &["branch", "--show-current"]
        )
        .unwrap(),
        proyecto.rama
    );
    assert!(matches!(
        importar(
            &base,
            origen.clone(),
            Destino::Predeterminado,
            None,
            || false,
            |_| {}
        )
        .unwrap(),
        Resultado::Existe {
            utilizable: true,
            ..
        }
    ));
    let Resultado::Importado { proyecto: reusado } =
        importar(&base, origen, Destino::Existente, None, || false, |_| {}).unwrap()
    else {
        panic!("Se esperaba la copia existente");
    };
    assert_eq!(reusado.proyecto.repo_root, proyecto.proyecto.repo_root);
    let copia = Path::new(&reusado.proyecto.repo_root);
    assert!(comprobar_rama(copia).is_ok());
    git_seguro(copia, &["switch", "main"]).unwrap();
    assert!(comprobar_rama(copia).unwrap_err().contains(&proyecto.rama));
    assert!(crate::safe_git::comprobar_bloqueo_host(copia).is_err());
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn carpeta_sin_git_y_cancelacion_limpia() {
    let raiz = std::env::temp_dir().join(format!("quimera-carpeta-{}", Uuid::new_v4()));
    let fuente = raiz.join("origen");
    fs::create_dir_all(&fuente).unwrap();
    fs::write(fuente.join("archivo.txt"), "Contenido local").unwrap();
    let base = raiz.join("importaciones");
    let origen = Origen::Carpeta(fuente.to_string_lossy().into_owned());
    assert!(importar(
        &base,
        origen.clone(),
        Destino::Predeterminado,
        None,
        || true,
        |_| {}
    )
    .is_err());
    assert_eq!(fs::read_dir(&base).unwrap().count(), 0);
    let Resultado::Importado { proyecto } = importar(
        &base,
        origen,
        Destino::Predeterminado,
        None,
        || false,
        |_| {},
    )
    .unwrap() else {
        panic!("Se esperaba la copia");
    };
    assert!(Path::new(&proyecto.proyecto.repo_root)
        .join("archivo.txt")
        .is_file());
    assert!(!fuente.join(".git").exists());
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn progreso_emite_solo_etapas_y_porcentajes_de_git() {
    let eventos = std::cell::RefCell::new(Vec::new());
    let ev = |texto: &str| eventos.borrow_mut().push(texto.to_owned());
    informar_progreso(b"remote: Counting objects:  27% (9/30)", &ev);
    informar_progreso(b"Receiving objects: 100% (30/30)", &ev);
    informar_progreso(b"fatal: https://x-access-token:secreto@github.com/u/r", &ev);
    assert_eq!(
        *eventos.borrow(),
        ["Contando objetos · 27 %", "Recibiendo objetos · 100 %"]
    );
}
