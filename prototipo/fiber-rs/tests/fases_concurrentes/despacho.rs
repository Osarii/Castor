use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use fiber_rs::autonomia::paso_objetivo;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::EstadoTarea;
use fiber_rs::safe_git::{archivos_modificados, head_sha};

use super::ayuda::*;
use fiber_rs::objetivos_store::ObjetivosStore;

#[test]
fn notas_concurrentes_se_reservan_una_vez_y_respetan_fase() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("f0", "src/a.rs", &[]), e.tarea("f1", "src/b.rs", &[])]);
    let mut store = e.store();
    store.cambiar(&id, "notas", &mut |o| {
        fiber_rs::mensajes_cola::encolar(o, "global", None, 0)?;
        fiber_rs::mensajes_cola::encolar(o, "solo f1", Some("f1"), 0)
    }).unwrap();
    let ejecutor = EjecutorFases::con_cita(2);
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap());
    let turnos = ejecutor.turnos.lock().unwrap();
    let globales = turnos.iter().flat_map(|(_, notas)| notas).filter(|nota| *nota == "global").count();
    assert_eq!(globales, 1);
    assert!(turnos.iter().any(|(fase, notas)| fase == "f1" && notas.contains(&"solo f1".to_string())));
    assert!(turnos.iter().all(|(fase, notas)| fase == "f1" || !notas.contains(&"solo f1".to_string())));
}

fn verificar_aisladas(e: &Entorno, id: &str, ids: &[&str], ejecutor: &EjecutorFases) {
    for tid in ids {
        let t = e.tarea_de(id, tid);
        assert_eq!(t.estado, EstadoTarea::Verificada, "{tid}: {}", t.motivo);
        let rama = t.rama_fase.clone().expect("la fase deja su rama");
        assert!(rama.starts_with("castor/fase/"));
        assert!(e.rama_existe(&rama));
        assert!(t.commit_fase.is_some());
        let run = t.mision.unwrap();
        assert!(!e.data.join("fases-worktrees").join(&run).exists(), "el worktree se quita al terminar");
    }
    verificar_worktrees(e, ejecutor);
    assert_eq!(head_sha(&e.repo).unwrap(), e.base);
    assert!(archivos_modificados(&e.repo).unwrap().is_empty(), "el checkout principal queda intacto");
}

fn verificar_worktrees(e: &Entorno, ejecutor: &EjecutorFases) {
    let repos = ejecutor.repos.lock().unwrap();
    assert!(repos.iter().all(|r| std::path::Path::new(r) != e.repo), "ninguna fase usa el checkout principal");
    let mut unicos = repos.clone();
    unicos.sort();
    unicos.dedup();
    assert_eq!(unicos.len(), repos.len(), "cada fase usa su propio worktree");
}

fn correr(n_tareas: usize, limite: u8, global: usize, cita: usize) -> (Entorno, String, Arc<EjecutorFases>) {
    let e = Entorno::nuevo();
    let tareas = (0..n_tareas).map(|i| e.tarea(&format!("f{i}"), &format!("src/m{i}/lib.rs"), &[])).collect();
    let id = e.objetivo(limite, tareas);
    let ejecutor = EjecutorFases::con_cita(cita);
    let misiones = MisionesActivas::nueva(global);
    let mut store = e.store();
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap());
    (e, id, ejecutor)
}

#[test]
fn dos_fases_disjuntas_corren_a_la_vez_en_worktrees_propios() {
    let (e, id, ejecutor) = correr(2, 2, 4, 2);
    assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 2);
    verificar_aisladas(&e, &id, &["f0", "f1"], &ejecutor);
}

#[test]
fn crear_con_permisos_conserva_alcances_y_despacha_dos_fases() {
    use fiber_rs::objetivos::{NuevoObjetivo, Politica};
    use fiber_rs::permisos::ModoPermisos;
    use serde_json::json;

    for modo in [None, Some(ModoPermisos::Completo), Some(ModoPermisos::Medio)] {
        let e = Entorno::nuevo();
        let entrada = NuevoObjetivo {
            solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Dos fases".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
            politica: Politica { modo: fiber_rs::objetivos::Modo::AutonomoControlado,
                permisos: modo, concurrencia_maxima_fases: 2, ..Default::default() },
            tareas: vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])],
        };
        let id = entrada.solicitud_id.clone();
        let ejecutor = EjecutorFases::con_cita(2);
        let mut datos = serde_json::to_value(entrada).unwrap();
        datos["permisos_confirmados"] = json!(true);
        fiber_rs::autonomia::comando(&e.data, ejecutor.clone(), "crear", datos).unwrap();
        fiber_rs::autonomia::comando(&e.data, ejecutor.clone(), "continuar", json!({"id": id})).unwrap();
        let mut store = e.store();
        assert!(fiber_rs::fase_concurrencia::concurrentes(&store.obtener(&id).unwrap(), 0, 1));
        assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap());
        assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 2);
        verificar_worktrees(&e, &ejecutor);
        for tid in ["a", "b"] {
            let fase = e.tarea_de(&id, tid);
            assert_eq!(fase.estado, EstadoTarea::Verificada);
            assert!(fase.integrada_en.is_some() && fase.rama_fase.is_none());
            assert!(e.repo.join(format!("src/{tid}.rs")).is_file());
        }
        assert!(archivos_modificados(&e.repo).unwrap().is_empty());
    }
}

#[test]
fn cuatro_fases_corren_a_la_vez() {
    let (e, id, ejecutor) = correr(4, 4, 4, 4);
    assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 4);
    verificar_aisladas(&e, &id, &["f0", "f1", "f2", "f3"], &ejecutor);
}

#[test]
fn el_limite_de_la_politica_y_el_global_acotan_la_concurrencia() {
    let (e, id, ejecutor) = correr(4, 2, 4, 2);
    assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 2);
    verificar_aisladas(&e, &id, &["f0", "f1", "f2", "f3"], &ejecutor);
    // Límite global 1: aunque la política pida 4, se usa el despacho serial de siempre.
    let (_e2, _id2, ejecutor2) = correr(2, 4, 1, 1);
    assert_eq!(ejecutor2.maximo.load(Ordering::SeqCst), 1);
}

#[test]
fn objetivos_seriales_de_repos_distintos_comparten_almacen_sin_bloquearse() {
    let a = Entorno::nuevo();
    let mut b = Entorno::nuevo();
    b.data = a.data.clone();
    let id_a = a.objetivo(1, vec![a.tarea("a", "src/a.rs", &[])]);
    let mut tarea_b = b.tarea("b", "src/b.rs", &[]);
    tarea_b.variantes[0].manifiesto["project"]["id"] = "otro-proyecto".into();
    let id_b = b.objetivo(1, vec![tarea_b]);
    let ejecutor = EjecutorFases::con_cita(2);
    let misiones = MisionesActivas::nueva(2);
    std::thread::scope(|s| {
        let hilo = s.spawn(|| paso_objetivo(&mut a.store(), ejecutor.as_ref(), &a.data, &misiones, &id_a).unwrap());
        ejecutor.esperar_activos(1);
        assert!(paso_objetivo(&mut b.store(), ejecutor.as_ref(), &b.data, &misiones, &id_b).unwrap());
        assert!(hilo.join().unwrap());
    });
    assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 2);
    assert_eq!(a.tarea_de(&id_a, "a").estado, EstadoTarea::Verificada);
    assert_eq!(b.tarea_de(&id_b, "b").estado, EstadoTarea::Verificada);
    assert!(!a.data.join(".castor-mision.lock").exists());
    assert!(!a.repo.join(".castor-mision.lock").exists());
}

#[test]
fn con_concurrencia_uno_no_hay_ramas_ni_worktrees_de_fase() {
    let e = Entorno::nuevo();
    let id = e.objetivo(1, vec![e.tarea("f0", "src/a.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(0);
    let mut store = e.store();
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(4), &id).unwrap());
    let t = e.tarea_de(&id, "f0");
    assert_eq!(t.estado, EstadoTarea::Verificada);
    assert!(t.rama_fase.is_none() && !e.data.join("fases-worktrees").exists());
    // El agente trabajó directamente sobre el checkout, como antes.
    assert_eq!(ejecutor.repos.lock().unwrap()[0], e.repo.to_string_lossy());
}

#[test]
fn alcances_solapados_o_dependencias_no_concurren() {
    let e = Entorno::nuevo();
    let id = e.objetivo(4, vec![
        e.tarea("dir", "src/shared/", &[]),
        e.tarea("archivo", "src/shared/a.rs", &[]),
        e.tarea("otra", "docs/x.md", &["archivo"]),
    ]);
    let ejecutor = EjecutorFases::con_pausa(150);
    let mut store = e.store();
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(4), &id).unwrap();
    assert_eq!(ejecutor.maximo.load(Ordering::SeqCst), 1, "los alcances solapados se serializan");
    assert_eq!(e.tarea_de(&id, "dir").estado, EstadoTarea::Verificada);
    assert_eq!(e.tarea_de(&id, "archivo").estado, EstadoTarea::Verificada);
    // La dependiente espera la integración de su dependencia en la compuerta.
    let otra = e.tarea_de(&id, "otra");
    assert_eq!(otra.estado, EstadoTarea::EsperandoAprobacion);
    assert_eq!(otra.intentos, 0);
}

#[test]
fn una_fase_fallida_conserva_su_trabajo_sin_tocar_a_las_demas() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("ok", "src/ok.rs", &[]), e.tarea("mal", "src/mal.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(100);
    ejecutor.fallar.lock().unwrap().insert("mal".into());
    let mut store = e.store();
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(4), &id).unwrap();
    assert_eq!(e.tarea_de(&id, "ok").estado, EstadoTarea::Verificada);
    let mal = e.tarea_de(&id, "mal");
    assert_ne!(mal.estado, EstadoTarea::Verificada);
    assert!(mal.rama_fase.is_none());
    let rama_mal = format!("castor/fase/{}", mal.mision.unwrap());
    assert!(e.rama_existe(&rama_mal), "la rama fallida conserva el trabajo");
    assert_eq!(mal.checkpoint.unwrap().archivos_tocados, ["src/mal.rs"]);
}

#[test]
fn cancelar_una_fase_borra_solo_su_worktree() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(0);
    ejecutor.esperar_cancelacion.lock().unwrap().insert("a".into());
    ejecutor.esperar_liberacion.lock().unwrap().insert("b".into());
    let misiones = MisionesActivas::nueva(4);
    std::thread::scope(|s| {
        let hilo = s.spawn(|| {
            let mut store = e.store();
            paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &misiones, &id).unwrap()
        });
        ejecutor.esperar_activos(2);
        let run_a = e.tarea_de(&id, "a").mision.unwrap();
        let run_b = e.tarea_de(&id, "b").mision.unwrap();
        let wt_a = e.data.join("fases-worktrees").join(&run_a);
        let wt_b = e.data.join("fases-worktrees").join(&run_b);
        assert!(wt_a.exists() && wt_b.exists());
        assert!(misiones.cancelar(&run_a));
        let limite = Instant::now() + Duration::from_secs(10);
        while wt_a.exists() {
            assert!(Instant::now() < limite, "el worktree cancelado debe desaparecer");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(wt_b.exists(), "la otra fase conserva su worktree");
        ejecutor.liberar.store(true, Ordering::SeqCst);
        assert!(hilo.join().unwrap());
    });
    let a = e.tarea_de(&id, "a");
    assert_eq!(a.estado, EstadoTarea::EsperandoAprobacion);
    assert!(a.motivo.contains("cancelada"));
    assert!(!e.rama_existe(&format!("castor/fase/{}", a.mision.unwrap())));
    assert_eq!(e.tarea_de(&id, "b").estado, EstadoTarea::Verificada);
    assert!(e.rama_existe(&e.tarea_de(&id, "b").rama_fase.unwrap()));
}

#[test]
fn cancelar_al_devolver_verified_descarta_la_entrega_concurrente() {
    use fiber_rs::{evidence::EvidenciaCorrida, mission::ManifiestoMision, runner::EjecutorMision};
    use std::sync::atomic::AtomicBool;
    struct CancelarAlTerminar<'a> { entorno: &'a Entorno, id: &'a str, objetivo_entero: bool }
    impl EjecutorMision for CancelarAlTerminar<'_> {
        fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            panic!("Se requiere el manifiesto de la fase")
        }
        fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, cancelar: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
            let evidencia = EjecutorFases::con_pausa(0).ejecutar_manifiesto(m, run, cancelar)?;
            assert_eq!(evidencia.status, "VERIFIED");
            if self.objetivo_entero {
                self.entorno.store().cambiar(self.id, "cancelar", &mut |o| {
                    o.cancelado = true;
                    o.pausado = true;
                    Ok(())
                })?;
            }
            cancelar.store(true, Ordering::SeqCst);
            Ok(evidencia)
        }
    }
    for objetivo_entero in [false, true] {
        let e = Entorno::nuevo();
        let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[])]);
        let ejecutor = CancelarAlTerminar { entorno: &e, id: &id, objetivo_entero };
        paso_objetivo(&mut e.store(), &ejecutor, &e.data, &MisionesActivas::nueva(2), &id).unwrap();
        let t = e.tarea_de(&id, "a");
        assert_eq!(t.estado, if objetivo_entero { EstadoTarea::Descartada } else { EstadoTarea::EsperandoAprobacion });
        assert_eq!(t.repetidos, 0);
        assert!(t.firma_error.is_none());
        assert!(t.rama_fase.is_none() && t.commit_fase.is_none());
        let run = t.mision.unwrap();
        assert!(!e.rama_existe(&format!("castor/fase/{run}")));
        assert!(!e.data.join("fases-worktrees").join(run).exists());
    }
}

#[test]
fn fase_con_clave_en_un_archivo_no_hace_commit_ni_queda_verificada() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("fuga-falsa-fase", "src/a.rs", &[])]);
    // El ejecutor falso escribe «contenido de <objetivo>» y dice VERIFIED.
    fiber_rs::secretos::guardar("CLAVE_FUGA_FASE", "contenido de fuga-falsa-fase").unwrap();
    let mut store = e.store();
    let ejecutor = EjecutorFases::con_pausa(0);
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap();
    let t = e.tarea_de(&id, "fuga-falsa-fase");
    assert_ne!(t.estado, EstadoTarea::Verificada, "{}", t.motivo);
    assert!(t.commit_fase.is_none() && t.rama_fase.is_none());
    assert!(e.rama_existe(&format!("castor/fase/{}", t.mision.unwrap())));
    assert!(t.motivo.contains("El trabajo sigue en la copia"));
    fiber_rs::secretos::borrar("CLAVE_FUGA_FASE");
}
