use super::{
    aportes::comprobar_integridad_proyecto,
    esquema::parsear_catalogo,
    instalacion::{aprobar_propuesta, preparar_propuesta, ArchivoDescargado, CommitRemoto, SolicitudAprobacion},
    instalacion_disco::{ruta_carpeta_proyecto, ruta_manifiesto_proyecto},
    reforzado::{aprobar_propuesta_reforzada, preparar_propuesta_reforzada, ruta_manifiesto_reforzados},
    reforzado_tipos::SolicitudAprobacionReforzada,
};
use serde_json::json;
use std::{fs, path::PathBuf, sync::{Arc, Barrier}};

const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";
struct Entorno(PathBuf);
impl Entorno {
    fn nuevo() -> Self {
        let ruta = std::env::temp_dir().join(format!("biblioteca-disco-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }
    fn propuesta(&self, nombre: &str, reforzado: bool) -> serde_json::Value {
        let (tipo, ruta, contenido) = if reforzado {
            ("mcps", "servidor.json", r#"{"mcpServers":{"local":{"command":"servidor-local","args":[]}}}"#)
        } else { ("commands", "guia.md", "# Guía de prueba") };
        let c = parsear_catalogo(&serde_json::to_vec(&json!({tipo:[{
            "name":nombre, "path":format!("pruebas/{nombre}"), "category":"pruebas"
        }]})).unwrap()).unwrap();
        let archivo = ArchivoDescargado {
            nombre:ruta.into(), ruta_relativa:ruta.into(),
            ruta_repo:format!("cli-tool/components/{tipo}/pruebas/{nombre}/{ruta}"),
            bytes:contenido.as_bytes().to_vec(),
        };
        let commit = CommitRemoto { sha:COMMIT.into(), fecha:None, fuente:"prueba-local".into() };
        if reforzado {
            let p = preparar_propuesta_reforzada(&self.0, "p", None, &c.elementos[0], &commit, &[archivo], 1000).unwrap();
            json!(SolicitudAprobacionReforzada {
                proyecto_id:"p".into(), propuesta_id:p.propuesta_id, commit_sha:p.commit_sha,
                sha256_total:p.sha256_total, archivos_revisados:vec![ruta.into()],
                acepto_precaucion:true, acepto_riesgos_ejecucion_red:true, aprobado:true,
            })
        } else {
            let p = preparar_propuesta(&self.0, "p", None, &c.elementos[0], &commit, &[archivo], 1000).unwrap();
            json!(SolicitudAprobacion {
                proyecto_id:"p".into(), propuesta_id:p.propuesta_id, commit_sha:p.commit_sha,
                sha256_total:p.sha256_total, archivos_revisados:vec![ruta.into()],
                acepto_precaucion:true, aprobado:true,
            })
        }
    }
    fn aprobar(&self, solicitud: serde_json::Value, reforzado: bool) -> Result<(), String> {
        if reforzado {
            aprobar_propuesta_reforzada(&self.0, &serde_json::from_value(solicitud).unwrap(), 1010).map(|_| ())
        } else {
            aprobar_propuesta(&self.0, &serde_json::from_value(solicitud).unwrap(), 1010).map(|_| ())
        }
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[test]
fn aprobaciones_concurrentes_no_pierden_elementos_y_propuesta_es_de_un_solo_uso() {
    for reforzado in [false, true] {
        let e = Entorno::nuevo();
        let solicitudes: Vec<_> = (0..8).map(|i| e.propuesta(&format!("elemento-{i}"), reforzado)).collect();
        let barrera = Arc::new(Barrier::new(solicitudes.len()));
        std::thread::scope(|s| {
            let tareas: Vec<_> = solicitudes.into_iter().map(|v| {
                let b = barrera.clone(); let e = &e;
                s.spawn(move || { b.wait(); e.aprobar(v, reforzado).unwrap(); })
            }).collect();
            for t in tareas { t.join().unwrap(); }
        });
        let ruta = if reforzado { ruta_manifiesto_reforzados(&e.0, "p") } else { ruta_manifiesto_proyecto(&e.0, "p") };
        let m: serde_json::Value = serde_json::from_slice(&fs::read(&ruta).unwrap()).unwrap();
        assert_eq!(m["elementos"].as_array().unwrap().len(), 8);

        let solicitud = e.propuesta("unica", reforzado);
        let barrera = Barrier::new(2);
        std::thread::scope(|s| {
            let a = s.spawn(|| { barrera.wait(); e.aprobar(solicitud.clone(), reforzado) });
            let b = s.spawn(|| { barrera.wait(); e.aprobar(solicitud.clone(), reforzado) });
            assert_ne!(a.join().unwrap().is_ok(), b.join().unwrap().is_ok());
        });
    }
}

#[test]
fn manifiesto_danado_no_se_confunde_con_proyecto_vacio_ni_se_sobrescribe() {
    for reforzado in [false, true] {
        let e = Entorno::nuevo();
        let solicitud = e.propuesta("nuevo", reforzado);
        let carpeta = ruta_carpeta_proyecto(&e.0, "p");
        fs::create_dir_all(&carpeta).unwrap();
        let ruta = if reforzado { ruta_manifiesto_reforzados(&e.0, "p") } else { ruta_manifiesto_proyecto(&e.0, "p") };
        for contenido in ["{dañado", r#"{"version":99,"proyectoId":"p","elementos":[]}"#] {
            fs::write(&ruta, contenido).unwrap();
            assert!(e.aprobar(solicitud.clone(), reforzado).is_err());
            let h = comprobar_integridad_proyecto(&e.0, "p");
            assert_eq!(crate::contratos::veredicto(&h), crate::contratos::Nivel::Revisar);
            assert_eq!(fs::read_to_string(&ruta).unwrap(), contenido);
            assert!(!carpeta.join("contenido").exists());
            assert!(!carpeta.join("contenido-reforzado").exists());
        }
    }
}

#[test]
fn bloqueo_de_otra_instancia_impide_aprobar_sin_consumir_propuesta() {
    for reforzado in [false, true] {
        let e = Entorno::nuevo();
        let solicitud = e.propuesta("nuevo", reforzado);
        let ruta = ruta_carpeta_proyecto(&e.0, "p").join("instalacion.lock");
        let bloqueo = crate::objetivos_store::BloqueoArchivo::adquirir(&ruta).unwrap();
        assert!(e.aprobar(solicitud.clone(), reforzado).unwrap_err().starts_with("BIBLIOTECA_OCUPADA:"));
        drop(bloqueo);
        e.aprobar(solicitud, reforzado).unwrap();
    }
}

#[test]
fn integracion_no_materializa_comprobaciones_para_proyectos_sin_instalados() {
    let e = Entorno::nuevo();
    let contexto = |proyecto: &str| Some(crate::contratos::motor::ContextoModulo {
        proyecto_id:Some(proyecto.into()), datos_dir:Some(e.0.clone()),
    });
    let activa = |proyecto| crate::contratos::motor::con_contexto(contexto(proyecto), super::comprobaciones_activas);
    assert!(!activa("p"));
    assert!(!e.0.join("proyectos").exists());
    let solicitud = e.propuesta("nuevo", false);
    e.aprobar(solicitud, false).unwrap();
    assert!(activa("p"));
    assert!(!activa("otro"));
    fs::write(ruta_manifiesto_proyecto(&e.0, "p"), "{dañado").unwrap();
    assert!(activa("p"));
}
