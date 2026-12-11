use fiber_rs::{
    contexto_proyecto::comando_pruebas,
    isolation::{ModoAislamiento, SolicitudAislada, aislamiento_nativo},
    trusted_runner::{argv_pruebas, validar_pruebas_planificador},
};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Deserialize, Serialize)]
pub(super) struct PruebasBase {
    comando: Option<String>,
    resultado: String,
    evidencia: Option<String>,
}

pub(super) fn comprobar(repo: &Path) -> PruebasBase {
    let omitidas = |comando, motivo: &str| PruebasBase {
        comando,
        resultado: motivo.into(),
        evidencia: None,
    };
    if ["package.json", "Makefile", "tests"].iter().any(|p| {
        repo.join(p)
            .symlink_metadata()
            .is_ok_and(|m| m.file_type().is_symlink())
    }) {
        return omitidas(
            None,
            "No se ejecutaron pruebas porque el manifiesto o la carpeta de pruebas es un enlace.",
        );
    }
    let Some(comando) = comando_pruebas(repo) else {
        return omitidas(None, "No se detectó un comando de pruebas.");
    };
    if validar_pruebas_planificador(&comando).is_err() {
        return omitidas(
            Some(comando),
            "El comando detectado no se puede ejecutar en el entorno de pruebas de este análisis.",
        );
    }
    let Ok(argv) = argv_pruebas(&comando) else {
        return omitidas(
            Some(comando),
            "No se pudo interpretar el comando de pruebas.",
        );
    };
    let Some((programa, args)) = argv.split_first() else {
        return omitidas(Some(comando), "No hay un ejecutable de pruebas.");
    };
    let tmp = std::env::temp_dir().join(format!(
        "quimera-pruebas-importacion-{}",
        uuid::Uuid::new_v4()
    ));
    if fiber_rs::datos_locales::crear_directorio(&tmp).is_err() {
        return omitidas(
            Some(comando),
            "No se pudo preparar el espacio temporal de pruebas.",
        );
    }
    let tmp = tmp.canonicalize().unwrap_or(tmp);
    let ruta_tmp = tmp.to_string_lossy().into_owned();
    let solicitud = SolicitudAislada {
        limpiar_descendientes: false,
        programa: programa.clone(),
        args: args.to_vec(),
        cwd: repo.to_owned(),
        lectura_rx: vec![repo.to_owned()],
        escritura_rw: vec![tmp.clone()],
        denegadas: vec![repo.join(".git")],
        permitir_red: false,
        modo: ModoAislamiento::ContenedorEstricto,
        permitir_llavero_agy: false,
        env: vec![
            ("LANG".into(), "C".into()),
            ("TMPDIR".into(), ruta_tmp.clone()),
            ("TEMP".into(), ruta_tmp.clone()),
            ("TMP".into(), ruta_tmp.clone()),
            ("CARGO_TARGET_DIR".into(), ruta_tmp),
        ],
        timeout_ms: Some(90_000),
        silence_timeout_ms: None,
    };
    let salida = aislamiento_nativo().ejecutar(&solicitud);
    let _ = fs::remove_dir_all(tmp);
    match salida {
        Ok(salida) => {
            let salida_texto = format!("{}\n{}", salida.stdout, salida.stderr);
            let lineas: Vec<_> = salida_texto
                .lines()
                .filter(|l| !l.trim().is_empty())
                .collect();
            let evidencia = lineas[lineas.len().saturating_sub(12)..].join("\n");
            PruebasBase {
                comando: Some(comando),
                resultado: if salida.exit_code == 0 {
                    "El comando de pruebas terminó con código 0.".into()
                } else {
                    format!(
                        "El comando de pruebas terminó con código {} en el entorno de solo lectura y sin red.",
                        salida.exit_code
                    )
                },
                evidencia: (!evidencia.is_empty())
                    .then(|| fiber_rs::entrega_pr::sanear_error(&evidencia)),
            }
        }
        Err(e) => PruebasBase {
            comando: Some(comando),
            resultado: "No se pudo completar la ejecución aislada de las pruebas.".into(),
            evidencia: Some(fiber_rs::entrega_pr::sanear_error(&e)),
        },
    }
}
