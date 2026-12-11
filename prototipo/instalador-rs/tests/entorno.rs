use instalador_rs::{ComandoInstalacion, EjecutorComando, EjecutorReal};
use std::{collections::BTreeMap, fs, path::PathBuf};

struct CarpetaTemporal {
    ruta: PathBuf,
}

impl CarpetaTemporal {
    fn nueva(nombre: &str) -> Self {
        let base = std::env::temp_dir().join(format!(
            "quimera-instalador-entorno-{}-{nombre}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        Self {
            ruta: base.canonicalize().unwrap(),
        }
    }
}

impl Drop for CarpetaTemporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.ruta);
    }
}

#[cfg(unix)]
#[test]
fn ejecutor_real_filtra_variables_sensibles_y_usa_tmpdir_propio() {
    let dir = CarpetaTemporal::nueva("limpio");

    let sensibles = [
        ("QUIMERA_PRUEBA_TOKEN", "secreto-token"),
        ("SERVICIO_API_KEY", "secreto-key"),
        ("GH_TOKEN", "ghp_secreto"),
        ("GITHUB_TOKEN", "github_secreto"),
        ("OPENAI_API_KEY", "sk-openai-secreto"),
        ("ANTHROPIC_API_KEY", "sk-ant-secreto"),
        ("QUIMERA_VARIABLE_AJENA", "no-debe-heredarse"),
    ];

    // Proceso de prueba aislado (`tests/entorno.rs` corre en su propio binario con un solo test).
    for (k, v) in sensibles {
        unsafe {
            std::env::set_var(k, v);
        }
    }

    let comando = ComandoInstalacion {
        ecosistema: "Go".to_owned(),
        repo: dir.ruta.clone(),
        carpeta: String::new(),
        comando: "env".to_owned(),
    };
    let salida = EjecutorReal::default().ejecutar(&comando).unwrap();
    assert!(salida.exito, "stderr: {}", salida.stderr);

    let mut recibidas: BTreeMap<String, String> = BTreeMap::new();
    for linea in salida.stdout.lines() {
        if let Some((k, v)) = linea.split_once('=') {
            recibidas.insert(k.to_owned(), v.to_owned());
        }
    }

    for (k, _) in sensibles {
        assert!(
            !recibidas.contains_key(k),
            "EjecutorReal heredó la variable prohibida {k}"
        );
    }

    for clave in recibidas.keys() {
        let upper = clave.to_ascii_uppercase();
        assert!(
            !upper.ends_with("_TOKEN")
                && !upper.ends_with("_KEY")
                && !upper.starts_with("GH_")
                && !upper.starts_with("GITHUB_")
                && !upper.starts_with("OPENAI_")
                && !upper.starts_with("ANTHROPIC_"),
            "EjecutorReal recibió una variable sensible inesperada: {clave}"
        );
    }

    let tmp_esperado = dir.ruta.join(".quimera-deps").join("tmp");
    assert!(tmp_esperado.is_dir());
    assert_eq!(
        recibidas.get("TMPDIR").map(String::as_str),
        Some(tmp_esperado.to_string_lossy().as_ref())
    );
    assert!(recibidas.contains_key("PATH"));

    // También verifica que EjecutorReal rechaza un comando de Bun sin --ignore-scripts
    let comando_inseguro = ComandoInstalacion {
        ecosistema: "Bun".to_owned(),
        repo: dir.ruta.clone(),
        carpeta: String::new(),
        comando: "bun install".to_owned(),
    };
    let err = EjecutorReal::default()
        .ejecutar(&comando_inseguro)
        .unwrap_err();
    assert!(err.contains("scripts"));
}
