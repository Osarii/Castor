use fiber_rs::fases_git::{listar_fases, FaseWorktree};
use fiber_rs::fases_reconciliar::reconciliar;
use fiber_rs::fases_reconciliar::recuperar_fases_muertas;
use fiber_rs::objetivo_reinicio::recuperar;
use fiber_rs::objetivo_resultado::guardar_resultado;
use fiber_rs::objetivos::EstadoTarea;
use fiber_rs::objetivos_store::ObjetivosStore;
use uuid::Uuid;

use super::ayuda::*;

#[test]
fn presupuesto_agotado_deja_la_fase_fallida_y_el_usuario_puede_ampliarlo() {
    use fiber_rs::autonomia::{comando, paso_objetivo};
    use fiber_rs::misiones_activas::MisionesActivas;
    use fiber_rs::objetivos::{UsoIntento, UsoObservado};
    use serde_json::json;

    for limite in [1, 2] {
        let e = Entorno::nuevo();
        let id = e.objetivo(limite, vec![e.tarea("a", "src/a.rs", &[])]);
        let ejecutor = EjecutorFases::con_pausa(0);
        let mut store = e.store();
        store.cambiar(&id, "agotar", &mut |o| {
            o.invocaciones_reservadas = 90;
            o.tareas[0].uso_intentos.push(UsoIntento {
                mision: Uuid::new_v4().to_string(), agente: "codex".into(), reservadas: 90,
                reservadas_por_proveedor: Default::default(),
                uso_observado: Some(UsoObservado {
                    invocaciones_por_proveedor: [("codex".into(), 90)].into(), duracion_ms: None,
                    rtk_tokens_ahorrados: None,
                }),
            });
            Ok(())
        }).unwrap();
        let misiones = MisionesActivas::nueva(2);
        let costo = store.obtener(&id).unwrap().costo_intento(0);
        assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap());
        let agotado = store.obtener(&id).unwrap();
        assert!(!agotado.pausado);
        assert_eq!(agotado.tareas[0].estado, EstadoTarea::Fallida);
        assert!(agotado.tareas[0].motivo.contains("Reintentar fase"));

        let datos = json!({"id": id, "tarea": "a", "confirmado": true});
        comando(&e.data, ejecutor.clone(), "reintentar_fase", datos).unwrap();
        assert_eq!(store.obtener(&id).unwrap().politica.max_invocaciones, Some(90 + costo));
        let eventos = store.eventos(&id).unwrap();
        let concesion = eventos.as_array().unwrap().last().unwrap();
        assert_eq!(concesion["tipo"], "intento_concedido_usuario");
        assert_eq!(concesion["documento"]["detalle"]["concedido_por"], "usuario");
        assert_eq!(concesion["documento"]["detalle"]["nuevo_tope"], 90 + costo);
        assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap());
        assert_eq!(e.tarea_de(&id, "a").estado, EstadoTarea::Verificada);
        assert_eq!(store.obtener(&id).unwrap().invocaciones_reservadas, 91);
    }
}

#[test]
fn revision_no_limpia_manifiesto_invalido_ni_base_sin_integrar() {
    use fiber_rs::autonomia::comando;
    use serde_json::json;

    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(0);
    let datos = json!({"id": id, "tarea": "a", "confirmado": true});
    for caso in ["manifiesto", "base"] {
        e.store().cambiar(&id, "bloquear", &mut |o| {
            let t = &mut o.tareas[0];
            t.estado = EstadoTarea::EsperandoAprobacion;
            t.motivo = "BLOQUEO: requiere diagnóstico".into();
            t.entrada.variantes[0].manifiesto = e.manifiesto("a", "src/a.rs");
            if caso == "manifiesto" {
                t.entrada.variantes[0].manifiesto["authorized_files"] = json!(["../fuera"]);
            } else {
                t.entrada.depende_de = vec!["previa".into()];
            }
            Ok(())
        }).unwrap();
        let antes = e.tarea_de(&id, "a");
        assert!(comando(&e.data, ejecutor.clone(), "revisar_recuperacion", datos.clone()).is_err());
        assert_eq!(e.tarea_de(&id, "a"), antes);
    }
}

#[test]
fn fallo_de_worktree_se_puede_revisar_y_reintentar_sin_gastar_antes() {
    use fiber_rs::autonomia::{comando, paso_objetivo};
    use fiber_rs::misiones_activas::MisionesActivas;
    use serde_json::json;

    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(0);
    let mut store = e.store();
    let obstaculo = e.data.join("fases-worktrees");
    std::fs::write(&obstaculo, "impide crear el directorio").unwrap();
    assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap());
    let bloqueada = e.tarea_de(&id, "a");
    assert!(bloqueada.motivo.starts_with("BLOQUEO:"));
    assert!(bloqueada.motivo.contains("worktree"));
    assert_eq!(bloqueada.intentos, 0);
    assert_eq!(store.obtener(&id).unwrap().invocaciones_reservadas, 0);
    std::fs::remove_file(obstaculo).unwrap();
    let datos = json!({"id": id, "tarea": "a", "confirmado": true});
    comando(&e.data, ejecutor.clone(), "revisar_recuperacion", datos.clone()).unwrap();
    assert!(!paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap());
    comando(&e.data, ejecutor.clone(), "aprobar_tarea", datos).unwrap();
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap());
    assert_eq!(e.tarea_de(&id, "a").estado, EstadoTarea::Verificada);
}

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
