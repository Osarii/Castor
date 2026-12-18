#[allow(dead_code)]
mod ayuda;

use ayuda::{evidencia, Entorno};
use crate::autonomia::{comando, paso_objetivo};
use crate::evidence::EvidenciaCorrida;
use crate::misiones_activas::MisionesActivas;
use crate::mission::{AsignacionMision, ManifiestoMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    ejecutar_mision_s0, PlanSupervisor, ProveedorMision, RespuestaAuditor,
    ResultadoPruebasAisladas, SalidaImplementador,
};
use crate::objetivos::EstadoTarea;
use crate::objetivos_store::ObjetivosStore;
use crate::runner::EjecutorMision;
use crate::safe_git::{archivos_modificados, git_seguro, head_sha};
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::{atomic::AtomicBool, Arc};

pub(crate) fn abortar_en(punto: &str) {
    if std::env::var_os("BANCO_CAIDAS_HIJO").is_some()
        && std::env::var("FIBER_FALLA_EN").ok().as_deref() == Some(punto)
    {
        eprintln!("BANCO_ABORT {punto}");
        std::process::abort();
    }
}

struct Proveedor<'a> { m: &'a ManifiestoMision }

impl ProveedorMision for Proveedor<'_> {
    fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        Ok(PlanSupervisor {
            instrucciones_por_agente: [("a".into(), "Escribir la entrega de la fase".into())].into(),
        })
    }
    fn implementar(&self, _: &AsignacionMision, objetivo: &str, prompt: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
        assert_eq!(ciclo, 0);
        if objetivo == "relevo" {
            assert!(prompt.contains("Hallazgo de la sesión A"));
            abortar_en("implementador_sin_notas");
        }
        let archivo = &self.m.authorized_files[0];
        std::fs::write(Path::new(&self.m.project.repo).join(archivo), format!("{objetivo}\n")).unwrap();
        Ok(SalidaImplementador { archivos_modificados: vec![archivo.clone()], exit_code: 0 })
    }
    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        let contenido = std::fs::read_to_string(Path::new(&self.m.project.repo).join(&archivos[0])).unwrap();
        assert_eq!(contenido, format!("{}\n", self.m.objective));
        Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 prueba pasó".into() })
    }
    fn auditar(&self, _: &[String], pruebas: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
        assert!(pruebas.ok);
        Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
    }
}

struct Ejecutor;

impl EjecutorMision for Ejecutor {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!("El banco requiere un manifiesto")
    }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        let r = ejecutar_mision_s0(m, &Proveedor { m });
        assert_eq!(r.status, "VERIFIED", "{r:?}");
        Ok(evidencia(run, &m.project.id, &m.objective, &r.status, &r.changed_files))
    }
}

fn paso(e: &Entorno, id: &str) -> bool {
    paso_objetivo(&mut e.store(), &Ejecutor, &e.data, &MisionesActivas::nueva(1), id).unwrap()
}

#[test]
#[ignore = "Proceso hijo del banco de caídas; se invoca desde recuperar_cinco_momentos"]
fn hijo() {
    let datos = PathBuf::from(std::env::var_os("BANCO_CAIDAS_HIJO").expect("Falta el directorio del banco"));
    let repo = datos.parent().unwrap().join("repo");
    let e = Entorno { base: head_sha(&repo).unwrap(), repo, data: datos };
    let id = std::env::var("BANCO_CAIDAS_OBJETIVO").unwrap();
    #[cfg(unix)]
    unsafe { libc::setrlimit(libc::RLIMIT_CORE, &libc::rlimit { rlim_cur: 0, rlim_max: 0 }); }
    paso(&e, &id);
    panic!("No se alcanzó el punto de caída");
}

#[test]
fn recupera_relevo_despues_de_cerrar_durante_el_implementador() {
    use crate::relevo_fase::{guardar_cierre, Relevo, ARCHIVO};

    let e = Entorno::nuevo();
    let mut tarea = e.tarea("relevo", "relevo.txt", &[]);
    tarea.variantes[0].manifiesto["datos_proyecto"] = json!({
        "plan_fase": crate::planificacion_fases::FasePrevista {
            id: "relevo".into(), titulo: "Relevo".into(), area: "otro".into(),
            archivos: vec!["relevo.txt".into()], ..Default::default()
        }
    });
    let id = e.objetivo(1, vec![tarea]);
    let a = uuid::Uuid::new_v4().to_string();
    let repo_a = e.repo.parent().unwrap().join("sesion-a");
    std::fs::create_dir_all(repo_a.join(".quimera")).unwrap();
    std::fs::write(repo_a.join(ARCHIVO), "Hallazgo de la sesión A").unwrap();
    guardar_cierre(&e.data, &a, &repo_a, &[], Some("CUOTA_AGOTADA"));
    let mut store = e.store();
    store.cambiar(&id, "registrar_intento_anterior", &mut |obj| {
        obj.tareas[0].historial_misiones.push(a.clone());
        Ok(())
    }).unwrap();

    let salida = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["banco_caidas::hijo", "--ignored", "--exact", "--nocapture"])
        .env("BANCO_CAIDAS_HIJO", &e.data).env("BANCO_CAIDAS_OBJETIVO", &id)
        .env("FIBER_FALLA_EN", "implementador_sin_notas").output().unwrap();
    assert!(!salida.status.success());
    let stderr = String::from_utf8_lossy(&salida.stderr);
    assert!(stderr.contains("BANCO_ABORT implementador_sin_notas"), "{stderr}");
    let b = e.tarea_de(&id, "relevo").mision.unwrap();
    let copia = Relevo::leer(&e.data, &b).unwrap().para_prompt().unwrap();
    assert!(copia.contains("Hallazgo de la sesión A") && copia.contains("\"notas_heredadas\": true"));

    crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
    let copia = Relevo::leer(&e.data, &b).unwrap().para_prompt().unwrap();
    assert!(copia.contains("Hallazgo de la sesión A") && copia.contains("INTENTO_INTERRUMPIDO"));
    comando(&e.data, Arc::new(Ejecutor), "aprobar_tarea",
        json!({"id": id, "tarea": "relevo", "confirmado": true})).unwrap();
    assert!(paso(&e, &id));
    let c = e.tarea_de(&id, "relevo");
    assert_eq!(c.estado, EstadoTarea::Verificada);
    assert_eq!(c.historial_misiones.len(), 3);
    std::fs::remove_dir_all(e.repo.parent().unwrap()).unwrap();
}

#[test]
#[ignore = "Banco manual que aborta cinco procesos de prueba desechables"]
fn recuperar_cinco_momentos() {
    for punto in ["implementando", "pruebas", "auditando", "persistiendo", "transicion"] {
        let inicio = std::time::Instant::now();
        let e = Entorno::nuevo();
        let id = e.objetivo(1, vec![e.tarea("confirmada", "confirmada.txt", &[]), e.tarea("incompleta", "incompleta.txt", &[])]);
        assert!(paso(&e, &id));
        let previa = e.tarea_de(&id, "confirmada");
        assert_eq!(previa.estado, EstadoTarea::Verificada);
        let corrida_previa = previa.mision.unwrap();
        let ruta_previa = e.data.join("objetivos-resultados").join(format!("{corrida_previa}.json"));
        let resultado_previo = std::fs::read(&ruta_previa).unwrap();

        let salida = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["banco_caidas::hijo", "--ignored", "--exact", "--nocapture"])
            .env("BANCO_CAIDAS_HIJO", &e.data).env("BANCO_CAIDAS_OBJETIVO", &id)
            .env("FIBER_FALLA_EN", punto).output().unwrap();
        assert!(!salida.status.success());
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            assert_eq!(salida.status.signal(), Some(libc::SIGABRT), "{}", String::from_utf8_lossy(&salida.stderr));
        }
        assert!(String::from_utf8_lossy(&salida.stderr).contains(&format!("BANCO_ABORT {punto}")));
        let previo_reinicio = e.tarea_de(&id, "incompleta");
        assert_eq!(previo_reinicio.estado, EstadoTarea::EnCurso);
        let run = previo_reinicio.mision.unwrap();
        let ruta = e.data.join("objetivos-resultados").join(format!("{run}.json"));
        assert_eq!(ruta.exists(), punto == "transicion");

        let mut store = e.store();
        crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
        let recuperada = e.tarea_de(&id, "incompleta");
        let instantanea = std::fs::read(e.data.join("objetivos.json")).unwrap();
        crate::objetivo_reinicio::recuperar(&mut store, &e.data).unwrap();
        assert_eq!(instantanea, std::fs::read(e.data.join("objetivos.json")).unwrap());
        assert_eq!(recuperada.historial_misiones, vec![run.clone()]);
        if punto == "transicion" {
            assert_eq!(recuperada.estado, EstadoTarea::Verificada);
        } else {
            assert_eq!(recuperada.estado, EstadoTarea::EsperandoAprobacion);
            assert!(recuperada.motivo.contains("interrumpida"), "{}", recuperada.motivo);
            comando(&e.data, Arc::new(Ejecutor), "aprobar_tarea",
                json!({"id": id, "tarea": "incompleta", "confirmado": true})).unwrap();
            assert!(paso(&e, &id));
            let reanudada = e.tarea_de(&id, "incompleta");
            assert_eq!(reanudada.estado, EstadoTarea::Verificada);
            assert_eq!(reanudada.historial_misiones.len(), 2);
            assert_ne!(reanudada.mision.as_deref(), Some(run.as_str()));
        }
        assert!(!paso(&e, &id));
        assert_eq!(std::fs::read(ruta_previa).unwrap(), resultado_previo);
        assert_eq!(e.tarea_de(&id, "confirmada").historial_misiones, vec![corrida_previa]);
        assert_eq!(std::fs::read_to_string(e.repo.join("confirmada.txt")).unwrap(), "confirmada\n");
        assert_eq!(std::fs::read_to_string(e.repo.join("incompleta.txt")).unwrap(), "incompleta\n");
        assert_eq!(head_sha(&e.repo).unwrap(), e.base);
        assert_eq!(archivos_modificados(&e.repo).unwrap().len(), 2);
        git_seguro(&e.repo, &["fsck", "--no-dangling"]).unwrap();
        let _: serde_json::Value = serde_json::from_slice(&std::fs::read(e.data.join("objetivos.json")).unwrap()).unwrap();
        println!("BANCO_CAIDA {}", json!({
            "punto": punto, "recuperada": true, "ms": inicio.elapsed().as_millis(),
            "resultado_reconciliado": punto == "transicion", "sin_perdida": true, "sin_duplicados": true,
            "reanudacion_aprobada": punto != "transicion"
        }));
        std::fs::remove_dir_all(e.repo.parent().unwrap()).unwrap();
    }
}
