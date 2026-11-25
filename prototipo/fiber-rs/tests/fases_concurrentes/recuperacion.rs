use fiber_rs::fases_git::{listar_fases, FaseWorktree};
use fiber_rs::fases_reconciliar::reconciliar;
use fiber_rs::fases_reconciliar::recuperar_fases_muertas;
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::EstadoTarea;
use fiber_rs::objetivos_store::ObjetivosStore;
use uuid::Uuid;

use super::ayuda::*;

fn en_curso(e: &Entorno, id: &str, tid: &str, run: &str) {
    e.store().cambiar(id, "simular_arranque", &mut |o| {
        let t = o.tareas.iter_mut().find(|t| t.entrada.id == tid).unwrap();
        t.estado = EstadoTarea::EnCurso;
        t.mision = Some(run.to_string());
        t.historial_misiones.push(run.to_string());
        t.intentos = 1;
        Ok(())
    }).unwrap();
}

#[test]
fn al_iniciar_se_reconcilian_intentos_huerfanos_y_worktrees_sobrantes() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("hecha", "src/hecha.rs", &[]), e.tarea("perdida", "src/perdida.rs", &[])]);

    // Fase que terminó bien (resultado guardado) pero el proceso murió antes del commit.
    let run_ok = Uuid::new_v4().to_string();
    let fase_ok = FaseWorktree::crear(&e.data, &e.repo, &run_ok, &e.base).unwrap();
    std::fs::create_dir_all(fase_ok.ruta().join("src")).unwrap();
    std::fs::write(fase_ok.ruta().join("src/hecha.rs"), "listo\n").unwrap();
    guardar_resultado(&e.data, &evidencia(&run_ok, PROYECTO, "hecha", "VERIFIED", &["src/hecha.rs".into()])).unwrap();
    en_curso(&e, &id, "hecha", &run_ok);

    // Fase sin resultado: intento huérfano que requiere revisión humana.
    let run_perdida = Uuid::new_v4().to_string();
    let fase_perdida = FaseWorktree::crear(&e.data, &e.repo, &run_perdida, &e.base).unwrap();
    en_curso(&e, &id, "perdida", &run_perdida);

    // Fase de ninguna tarea y carpeta suelta sin metadato.
    let run_nadie = Uuid::new_v4().to_string();
    let fase_nadie = FaseWorktree::crear(&e.data, &e.repo, &run_nadie, &e.base).unwrap();
    let suelta = e.data.join("fases-worktrees").join("resto-sin-meta");
    std::fs::create_dir_all(&suelta).unwrap();

    let mut store = e.store();
    recuperar(&mut store, &e.data).unwrap();
    let informe = reconciliar(&mut store, &e.data).unwrap();

    assert_eq!(informe.confirmadas, vec![run_ok.clone()]);
    assert_eq!(informe.carpetas_sobrantes, 1);
    assert!(informe.eliminadas.contains(&run_perdida) && informe.eliminadas.contains(&run_nadie));

    let hecha = e.tarea_de(&id, "hecha");
    assert_eq!(hecha.estado, EstadoTarea::Verificada);
    assert_eq!(hecha.rama_fase.as_deref(), Some(fase_ok.rama.as_str()));
    assert!(e.rama_existe(&fase_ok.rama) && !fase_ok.ruta().exists());
    let contenido = fiber_rs::safe_git::git_seguro(&e.repo, &["show", &format!("{}:src/hecha.rs", fase_ok.rama)]).unwrap();
    assert_eq!(contenido, "listo");

    let perdida = e.tarea_de(&id, "perdida");
    assert_eq!(perdida.estado, EstadoTarea::EsperandoAprobacion);
    for f in [&fase_perdida, &fase_nadie] {
        assert!(!f.ruta().exists() && !e.rama_existe(&f.rama));
    }
    assert!(!suelta.exists());
    assert_eq!(listar_fases(&e.data).len(), 1, "solo queda el metadato de la fase pendiente de integrar");
    assert_eq!(reconciliar(&mut store, &e.data).unwrap(), Default::default(), "es idempotente");
}

#[cfg(unix)]
#[test]
fn recuperacion_mcp_solo_toca_fases_con_pid_muerto() {
    use std::process::Command;
    let e = Entorno::nuevo();
    let id = e.objetivo(3, vec![e.tarea("muerta", "src/muerta.rs", &[]), e.tarea("viva", "src/viva.rs", &[]), e.tarea("antigua", "src/antigua.rs", &[])]);
    let crear = |tid: &str| {
        let run = Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&e.data, &e.repo, &run, &e.base).unwrap();
        en_curso(&e, &id, tid, &run);
        (run, fase)
    };
    let (_run_muerta, fase_muerta) = crear("muerta");
    let (run_viva, fase_viva) = crear("viva");
    let (run_antigua, fase_antigua) = crear("antigua");

    let hijo = Command::new("sh").arg("-c").arg("exit 0").spawn().unwrap();
    let pid_muerto = hijo.id();
    assert!(hijo.wait_with_output().unwrap().status.success());
    for (fase, pid) in [(&fase_muerta, Some(pid_muerto)), (&fase_viva, Some(std::process::id())), (&fase_antigua, None)] {
        let ruta = e.data.join("fases-meta").join(format!("{}.json", fase.run_id));
        let mut meta: serde_json::Value = serde_json::from_slice(&std::fs::read(&ruta).unwrap()).unwrap();
        if let Some(pid) = pid { meta["pid"] = pid.into(); } else { meta.as_object_mut().unwrap().remove("pid"); }
        std::fs::write(ruta, serde_json::to_vec(&meta).unwrap()).unwrap();
    }

    recuperar_fases_muertas(&mut e.store(), &e.data).unwrap();
    assert_eq!(e.tarea_de(&id, "muerta").estado, EstadoTarea::EsperandoAprobacion);
    assert!(!fase_muerta.ruta().exists() && !e.rama_existe(&fase_muerta.rama));
    for (run, fase, tid) in [(run_viva, fase_viva, "viva"), (run_antigua, fase_antigua, "antigua")] {
        assert_eq!(e.tarea_de(&id, tid).estado, EstadoTarea::EnCurso);
        assert_eq!(e.tarea_de(&id, tid).mision.as_deref(), Some(run.as_str()));
        assert!(fase.ruta().exists() && e.rama_existe(&fase.rama));
    }
}
