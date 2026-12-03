use super::ayuda::*;
use fiber_rs::{autonomia::{comando, paso_objetivo}, fases_git::listar_fases,
    misiones_activas::MisionesActivas, objetivos::EstadoTarea,
    objetivos_store::ObjetivosStore, runner::EjecutorMision, mission::ManifiestoMision, evidence::EvidenciaCorrida};
use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}};
use serde_json::json;

struct EjecutorSilencio(AtomicUsize);
impl EjecutorMision for EjecutorSilencio {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!()
    }
    fn ejecutar_manifiesto_con_cuenta(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>,
        _: [Option<&str>; 3], _: &std::path::Path) -> Result<EvidenciaCorrida, String> {
        let archivo = std::path::Path::new(&m.project.repo).join("parcial.txt");
        assert_eq!(fiber_rs::safe_git::git_seguro(std::path::Path::new(&m.project.repo), &["branch", "--show-current"]).unwrap(), fiber_rs::fases_git::nombre_rama(run));
        if self.0.fetch_add(1, Ordering::SeqCst) == 0 {
            std::fs::write(archivo, "trabajo conservado").unwrap();
            Err("SILENCIO: El agente dejó de responder hace 20 min [desde_ms=1234]".into())
        } else {
            assert_eq!(std::fs::read_to_string(archivo).unwrap(), "trabajo conservado");
            Ok(evidencia(run, &m.project.id, &m.objective, "VERIFIED", &["parcial.txt".into()]))
        }
    }
}

struct EjecutorReanudacion {
    id: String,
    misiones: Arc<MisionesActivas>,
    intentos: AtomicUsize,
    terminacion_incierta: bool,
}

impl EjecutorMision for EjecutorReanudacion {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { unreachable!() }
    fn ejecutar_manifiesto_con_cuenta(&self, m: &ManifiestoMision, run: &str, cancelado: &Arc<AtomicBool>,
        _: [Option<&str>; 3], data: &std::path::Path) -> Result<EvidenciaCorrida, String> {
        if self.intentos.fetch_add(1, Ordering::SeqCst) > 0 {
            assert_eq!(std::fs::read_to_string(std::path::Path::new(&m.project.repo).join("parcial.txt")).unwrap(), "trabajo conservado");
            return Ok(evidencia(run, &m.project.id, &m.objective, "VERIFIED", &["parcial.txt".into()]));
        }
        std::fs::write(std::path::Path::new(&m.project.repo).join("parcial.txt"), "trabajo conservado").unwrap();
        fiber_rs::despacho_real::solicitar_reanudacion(&self.misiones, data, &self.id, "parcial").unwrap();
        assert!(cancelado.load(Ordering::SeqCst));
        Err(if self.terminacion_incierta { "TERMINATION_UNCONFIRMED: quedan descendientes" } else { "RUN_CANCELLED: corrida cancelada por el operador" }.into())
    }
}

#[test]
fn reanudar_explicito_tras_despertar_conserva_el_parcial_serial_y_concurrente() {
    for (concurrencia, terminacion_incierta) in [(1, false), (2, false), (2, true)] {
        let e = Entorno::nuevo();
        let id = e.objetivo(concurrencia, vec![e.tarea("parcial", "parcial.txt", &[])]);
        let misiones = Arc::new(MisionesActivas::nueva(2));
        let ejecutor = Arc::new(EjecutorReanudacion { id: id.clone(), misiones: misiones.clone(), intentos: AtomicUsize::new(0), terminacion_incierta });
        let mut store = e.store();
        paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap();
        let tarea = e.tarea_de(&id, "parcial");
        assert_eq!(tarea.estado, if terminacion_incierta { EstadoTarea::Bloqueada } else { EstadoTarea::Parcial }, "{}", tarea.motivo);
        assert!(tarea.checkpoint.is_some());
        assert!(store.obtener(&id).unwrap().pausado);
        if terminacion_incierta {
            assert!(listar_fases(&e.data).pop().unwrap().ruta().join("parcial.txt").is_file());
            continue;
        }
        comando(&e.data, ejecutor.clone(), "aprobar_tarea", json!({"id":id,"tarea":"parcial","confirmado":true})).unwrap();
        paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap();
        assert_eq!(e.tarea_de(&id, "parcial").estado, EstadoTarea::Verificada);
    }
}

#[test]
fn silencio_concurrente_conserva_worktree_incluso_al_recuperar_y_reanuda_su_contenido() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("parcial", "parcial.txt", &[])]);
    let ejecutor = Arc::new(EjecutorSilencio(AtomicUsize::new(0)));
    let misiones = MisionesActivas::nueva(2);
    let mut store = e.store();
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap();
    let t = e.tarea_de(&id, "parcial");
    assert_eq!(t.estado, EstadoTarea::Parcial);
    let anterior = listar_fases(&e.data).pop().unwrap();
    assert!(anterior.ruta().join("parcial.txt").is_file());
    fiber_rs::fases_reconciliar::reconciliar(&mut store, &e.data).unwrap();
    assert!(anterior.ruta().join("parcial.txt").is_file());
    assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap());
    assert_eq!(ejecutor.0.load(Ordering::SeqCst), 1);
    comando(&e.data, ejecutor.clone(), "aprobar_tarea", json!({"id":id,"tarea":"parcial","confirmado":true})).unwrap();
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap();
    let t = e.tarea_de(&id, "parcial");
    assert_eq!(t.estado, EstadoTarea::Verificada, "{}", t.motivo);
    assert!(t.checkpoint.is_none());
    assert_eq!(ejecutor.0.load(Ordering::SeqCst), 2);
    assert!(!anterior.ruta().exists());
    assert_eq!(listar_fases(&e.data).len(), 1);
    assert_eq!(std::fs::read_to_string(e.repo.join("LEEME.md")).unwrap(), "base\n");
    assert_eq!(store.obtener(&id).unwrap().tareas[0].historial_misiones.len(), 2);
}
