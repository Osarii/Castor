//! Cortes a mitad de camino (cierre forzado, apagón) y datos dañados: el trabajo no se pierde ni se traba.
use super::ayuda::*;
use fiber_rs::autonomia::{comando, paso_objetivo};
use fiber_rs::fases_git::{listar_fases, FaseWorktree};
use fiber_rs::fases_reconciliar::reconciliar;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::{CheckpointTarea, EstadoTarea};
use fiber_rs::objetivos_store::ObjetivosStore;
use fiber_rs::safe_git::git_seguro;
use serde_json::json;
use std::path::PathBuf;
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

fn meta(e: &Entorno, run: &str) -> PathBuf { e.data.join("fases-meta").join(format!("{run}.json")) }

fn candado_git(fase: &FaseWorktree) -> PathBuf {
    PathBuf::from(git_seguro(fase.ruta(), &["rev-parse", "--absolute-git-dir"]).unwrap()).join("index.lock")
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

#[test]
fn si_git_no_puede_guardar_la_fase_verificada_el_trabajo_se_conserva_y_se_reintenta() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let fase = cortar(&e, &id, "a", "a.txt", true);
    e.store().cambiar(&id, "sin_checkpoint", &mut |o| { o.tareas[0].checkpoint = None; Ok(()) }).unwrap();
    let candado = candado_git(&fase);
    std::fs::write(&candado, "").unwrap();
    for _ in 0..2 {
        reiniciar(&e);
        assert_eq!(std::fs::read_to_string(fase.ruta().join("a.txt")).ok().as_deref(), Some("trabajo\n"));
        assert!(e.rama_existe(&fase.rama));
        let t = e.tarea_de(&id, "a");
        assert_eq!(t.estado, EstadoTarea::EsperandoAprobacion);
        assert!(t.motivo.contains("index.lock"), "{}", t.motivo);
    }
    std::fs::remove_file(candado).unwrap();
    reiniciar(&e);
    let t = e.tarea_de(&id, "a");
    assert_eq!(t.estado, EstadoTarea::Verificada, "{}", t.motivo);
    assert_eq!(entregado(&e, &fase, "a.txt").as_deref(), Some("trabajo"));
}

#[test]
fn si_git_solo_tenia_un_candado_viejo_la_fase_verificada_se_entrega_sola() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let fase = cortar(&e, &id, "a", "a.txt", true);
    let candado = candado_git(&fase);
    std::fs::write(&candado, "").unwrap();
    let hace_rato = std::time::SystemTime::now() - std::time::Duration::from_secs(600);
    std::fs::File::options().write(true).open(&candado).unwrap().set_modified(hace_rato).unwrap();
    reiniciar(&e);
    assert_eq!(entregado(&e, &fase, "a.txt").as_deref(), Some("trabajo"));
    assert_eq!(e.tarea_de(&id, "a").estado, EstadoTarea::Verificada);
}
#[test]
fn un_registro_de_fase_danado_no_esconde_el_trabajo() {
    for (contenido, verificada) in [("", false), ("{", true)] {
        let e = Entorno::nuevo();
        let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
        let fase = cortar(&e, &id, "a", "a.txt", verificada);
        std::fs::write(meta(&e, &fase.run_id), contenido).unwrap();
        reiniciar(&e);
        let t = e.tarea_de(&id, "a");
        assert_eq!(listar_fases(&e.data).len(), 1);
        if verificada {
            assert_eq!(t.rama_fase.as_deref(), Some(fase.rama.as_str()));
            assert_eq!(entregado(&e, &fase, "a.txt").as_deref(), Some("trabajo"));
        } else {
            assert_eq!(t.checkpoint.unwrap().archivos_tocados, ["a.txt"]);
        }
    }
}

#[test]
fn un_corte_al_retomar_una_fase_no_pierde_el_trabajo_guardado() {
    // 0: tras mover la carpeta; 1: también renombró la rama.
    for paso in 0..2 {
        let e = Entorno::nuevo();
        let id = e.objetivo(2, vec![e.tarea("a", "partes/", &[])]);
        let fase = cortar(&e, &id, "a", "partes/previo.txt", false);
        reiniciar(&e);
        let nuevo = Uuid::new_v4().to_string();
        let ruta = e.data.join("fases-worktrees").join(&nuevo);
        git_seguro(&e.repo, &["worktree", "move", &fase.ruta, &ruta.to_string_lossy()]).unwrap();
        if paso == 1 { git_seguro(&ruta, &["branch", "-m", &fiber_rs::fases_git::nombre_rama(&nuevo)]).unwrap(); }
        reiniciar(&e);
        let ejecutor = EjecutorFases::con_pausa(0);
        comando(&e.data, ejecutor.clone(), "aprobar_tarea", json!({"id": id, "tarea": "a", "confirmado": true})).unwrap();
        paso_objetivo(&mut e.store(), ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap();
        let t = e.tarea_de(&id, "a");
        assert_eq!(t.estado, EstadoTarea::Verificada, "{}", t.motivo);
        let rama = t.rama_fase.unwrap();
        assert_eq!(git_seguro(&e.repo, &["show", &format!("{rama}:partes/previo.txt")]).unwrap(), "trabajo");
    }
}

#[test]
fn un_candado_de_proyecto_vacio_no_lo_bloquea_para_siempre() {
    let e = Entorno::nuevo();
    let misiones = MisionesActivas::nueva(2);
    drop(misiones.reservar_en_almacen(PROYECTO, &e.data, "uno").unwrap());
    let carpeta = std::fs::read_dir(e.data.join("locks-misiones")).unwrap().next().unwrap().unwrap().path();
    std::fs::write(carpeta.join(".castor-mision.lock"), "").unwrap();
    assert!(misiones.reservar_en_almacen(PROYECTO, &e.data, "dos").is_ok());
}

#[test]
fn un_manifiesto_danado_detiene_solo_su_fase() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("mala", "mala.txt", &[]), e.tarea("buena", "buena.txt", &[])]);
    e.store().cambiar(&id, "danar", &mut |o| {
        o.tareas[0].entrada.variantes[0].manifiesto.as_object_mut().unwrap().remove("objective");
        Ok(())
    }).unwrap();
    let ejecutor = EjecutorFases::con_pausa(0);
    paso_objetivo(&mut e.store(), ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap();
    let mala = e.tarea_de(&id, "mala");
    assert_eq!((mala.estado, mala.intentos), (EstadoTarea::EsperandoAprobacion, 0));
    assert!(mala.motivo.starts_with("BLOQUEO:"));
    assert_eq!(e.tarea_de(&id, "buena").estado, EstadoTarea::Verificada);
}

#[test]
fn un_manifiesto_danado_no_impide_recuperar_los_demas_objetivos() {
    let e = Entorno::nuevo();
    let malo = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let bueno = e.objetivo(2, vec![e.tarea("b", "b.txt", &[])]);
    let copia = cortar(&e, &malo, "a", "a.txt", false);
    let fase = cortar(&e, &bueno, "b", "b.txt", true);
    e.store().cambiar(&malo, "danar", &mut |o| {
        o.tareas[0].entrada.variantes[0].manifiesto.as_object_mut().unwrap().remove("objective");
        o.tareas[0].checkpoint = None;
        Ok(())
    }).unwrap();
    reiniciar(&e);
    assert!(copia.ruta().join("a.txt").is_file(), "el trabajo del plan dañado no se borra");
    assert_eq!(e.tarea_de(&malo, "a").estado, EstadoTarea::EsperandoAprobacion);
    assert!(e.tarea_de(&malo, "a").motivo.starts_with("BLOQUEO:"));
    assert_eq!(entregado(&e, &fase, "b.txt").as_deref(), Some("trabajo"));
}

#[test]
fn al_arrancar_se_borran_los_temporales_de_un_corte_viejo() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "a.txt", &[])]);
    let resultados = e.data.join("objetivos-resultados");
    std::fs::create_dir_all(&resultados).unwrap();
    let viejos = [e.data.join(format!(".tmp.objetivos.json.{}", Uuid::new_v4())), resultados.join(format!(".tmp.{}.{}", Uuid::new_v4(), Uuid::new_v4()))];
    let nuevo = e.data.join(format!(".tmp.objetivos.json.{}", Uuid::new_v4()));
    let respaldo = e.data.join(format!(".respaldo.{}", Uuid::new_v4()));
    for ruta in viejos.iter().chain([&nuevo, &respaldo]) { std::fs::write(ruta, "resto").unwrap(); }
    let ayer = std::time::SystemTime::now() - std::time::Duration::from_secs(90_000);
    for ruta in viejos.iter().chain([&respaldo]) {
        std::fs::File::options().write(true).open(ruta).unwrap().set_modified(ayer).unwrap();
    }
    reiniciar(&e);
    assert!(viejos.iter().all(|r| !r.exists()));
    assert!(nuevo.exists() && respaldo.exists());
    assert!(e.store().obtener(&id).is_ok());
}
