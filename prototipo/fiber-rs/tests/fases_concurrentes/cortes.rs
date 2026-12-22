//! Cortes a mitad de camino (cierre forzado, apagón) y datos dañados: el trabajo no se pierde ni se traba.
use super::ayuda::*;
use fiber_rs::fases_git::FaseWorktree;
use fiber_rs::fases_reconciliar::reconciliar;
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::{CheckpointTarea, EstadoTarea};
use fiber_rs::objetivos_store::ObjetivosStore;
use fiber_rs::safe_git::git_seguro;
use uuid::Uuid;

/// Deja la fase como la deja un corte: en curso, con el checkpoint que anota la reserva del intento.
fn cortar(e: &Entorno, id: &str, tid: &str, archivo: &str, verificada: bool) -> FaseWorktree {
    let run = Uuid::new_v4().to_string();
    let fase = FaseWorktree::crear(&e.data, &e.repo, &run, &e.base).unwrap();
    std::fs::create_dir_all(fase.ruta().join(archivo).parent().unwrap()).unwrap();
    std::fs::write(fase.ruta().join(archivo), "trabajo\n").unwrap();
    if verificada {
        guardar_resultado(&e.data, &evidencia(&run, PROYECTO, tid, "VERIFIED", &[archivo.into()])).unwrap();
    }
    e.store().cambiar(id, "simular_corte", &mut |o| {
        let t = o.tareas.iter_mut().find(|t| t.entrada.id == tid).unwrap();
        t.estado = EstadoTarea::EnCurso;
        t.mision = Some(run.clone());
        t.historial_misiones.push(run.clone());
        t.intentos = 1;
        t.checkpoint = Some(CheckpointTarea {
            run_id: run.clone(), archivos_tocados: vec![], base_commit: e.base.clone(),
            base_rama: Some(format!("refs/heads/{}", fase.rama)),
        });
        Ok(())
    }).unwrap();
    fase
}

fn reiniciar(e: &Entorno) {
    let mut store = e.store();
    recuperar(&mut store, &e.data).unwrap();
    reconciliar(&mut store, &e.data).unwrap();
}

fn entregado(e: &Entorno, fase: &FaseWorktree, archivo: &str) -> Option<String> {
    git_seguro(&e.repo, &["show", &format!("{}:{archivo}", fase.rama)]).ok()
}

#[test]
fn una_fase_verificada_antes_del_corte_queda_lista_para_integrar() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let fase = cortar(&e, &id, "a", "a.txt", true);
    reiniciar(&e);
    let t = e.tarea_de(&id, "a");
    assert_eq!(t.estado, EstadoTarea::Verificada);
    assert_eq!(t.rama_fase.as_deref(), Some(fase.rama.as_str()), "sin rama nunca se integra");
    assert!(t.commit_fase.is_some() && t.checkpoint.is_none());
    assert_eq!(entregado(&e, &fase, "a.txt").as_deref(), Some("trabajo"));
}

#[test]
fn recuperar_un_solo_objetivo_tambien_entrega_su_fase_verificada() {
    use fiber_rs::{fases_reconciliar::reconciliar_objetivo, objetivo_reinicio::recuperar_objetivo};
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let otro = e.objetivo(2, vec![e.tarea("b", "b.txt", &[])]);
    let fase = cortar(&e, &id, "a", "a.txt", true);
    let ajena = cortar(&e, &otro, "b", "b.txt", true);
    let mut store = e.store();
    recuperar_objetivo(&mut store, &e.data, &id).unwrap();
    reconciliar_objetivo(&mut store, &e.data, &id).unwrap();
    assert_eq!(e.tarea_de(&id, "a").rama_fase.as_deref(), Some(fase.rama.as_str()));
    assert_eq!(e.tarea_de(&otro, "b").estado, EstadoTarea::EnCurso);
    assert!(ajena.ruta().join("b.txt").is_file());
}
