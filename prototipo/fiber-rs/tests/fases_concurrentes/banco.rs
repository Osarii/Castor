#[allow(dead_code)]
mod ayuda;

use crate::autonomia::paso_objetivo;
use crate::fases_integracion::{integrar_fase, ESPERA_INTEGRACION_US};
use crate::misiones_activas::MisionesActivas;
use crate::objetivos::EstadoTarea;
use crate::objetivos_store::ObjetivosStore;
use crate::safe_git::{archivos_modificados, git_seguro};
use ayuda::{EjecutorFases, Entorno};
use serde_json::json;
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::sync::{Arc, Barrier};
use std::time::{Duration, Instant};

#[cfg(unix)]
fn recursos(quien: libc::c_int) -> (f64, i64) {
    let mut uso = unsafe { std::mem::zeroed::<libc::rusage>() };
    assert_eq!(unsafe { libc::getrusage(quien, &mut uso) }, 0);
    let segundos = |t: libc::timeval| t.tv_sec as f64 + t.tv_usec as f64 / 1e6;
    let rss = uso.ru_maxrss as i64;
    (segundos(uso.ru_utime) + segundos(uso.ru_stime), if cfg!(target_os = "macos") { rss } else { rss * 1024 })
}

#[cfg(not(unix))]
fn recursos(_: libc::c_int) -> (f64, i64) { (0.0, 0) }

pub(crate) static SUMA_WORKTREES_US: AtomicU64 = AtomicU64::new(0);
pub(crate) static REINTENTOS_STORE: AtomicU64 = AtomicU64::new(0);

#[test]
#[ignore = "Banco manual con nueve escenarios de hasta 20 fases"]
fn medir_escala() {
    let n: usize = std::env::var("BANCO_FASES").unwrap().parse().unwrap();
    let modo = std::env::var("BANCO_ESCENARIO").unwrap();
    assert!([5, 10, 20].contains(&n));
    assert!(["disjunto", "solapado", "mixto"].contains(&modo.as_str()));
    let e = Entorno::nuevo();
    let ids: Vec<_> = (0..n).map(|i| format!("f{i}")).collect();
    let tareas = ids.iter().enumerate().map(|(i, id)| {
        let ruta = if modo == "solapado" { "src/comun.rs".into() } else { format!("src/f{i}.rs") };
        e.tarea(id, &ruta, &[])
    }).collect();
    let id = e.objetivo(n as u8, tareas);
    let cita = modo != "solapado" && std::env::var("BANCO_CITA").as_deref() == Ok("1");
    let ejecutor = Arc::new(EjecutorFases {
        pausa_ms: 2_000, cita: if cita { n } else { 0 }, ..Default::default()
    });
    let mixto = modo == "mixto";
    if mixto {
        ejecutor.fallar.lock().unwrap().insert(ids[0].clone());
        ejecutor.esperar_cancelacion.lock().unwrap().insert(ids[1].clone());
    }
    let misiones = MisionesActivas::para_banco(n);
    let (cpu_antes, _) = recursos(0); // RUSAGE_SELF
    let (hijos_antes, _) = recursos(-1); // RUSAGE_CHILDREN
    SUMA_WORKTREES_US.store(0, SeqCst);
    REINTENTOS_STORE.store(0, SeqCst);
    let inicio = Instant::now();
    std::thread::scope(|s| {
        let hilo = s.spawn(|| {
            paso_objetivo(&mut e.store(), ejecutor.as_ref(), &e.data, &misiones, &id).unwrap()
        });
        if mixto {
            let limite = Instant::now() + Duration::from_secs(10);
            loop {
                if let Some(run) = e.tarea_de(&id, &ids[1]).mision {
                    assert!(misiones.cancelar(&run));
                    break;
                }
                assert!(Instant::now() < limite, "La fase cancelable no se reservó");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        assert!(hilo.join().unwrap());
    });
    let despacho_ms = inicio.elapsed().as_millis();
    let objetivo = e.store().obtener(&id).unwrap();
    let integrables: Vec<_> = objetivo.tareas.iter().filter(|t| t.estado == EstadoTarea::Verificada)
        .map(|t| t.entrada.id.as_str()).collect();
    assert_eq!(integrables.len(), n - if mixto { 2 } else { 0 });
    assert_eq!(objetivo.tareas.len(), n);
    let intentos = n + usize::from(mixto);
    assert!(objetivo.tareas.iter().all(|t| {
        let esperados = if mixto && t.entrada.id == ids[0] { 2 } else { 1 };
        t.intentos == esperados && t.historial_misiones.len() == esperados as usize
    }));
    assert_eq!(objetivo.tareas.iter().filter_map(|t| t.mision.as_ref()).collect::<HashSet<_>>().len(), n);
    let turnos = ejecutor.turnos.lock().unwrap();
    assert_eq!(turnos.len(), intentos);
    assert_eq!(turnos.iter().map(|t| &t.0).collect::<HashSet<_>>().len(), n);
    if mixto {
        assert!(e.tarea_de(&id, &ids[1]).motivo.contains("cancelada"));
    }
    let worktrees = ejecutor.repos.lock().unwrap().iter().cloned().collect::<HashSet<_>>();
    assert_eq!(worktrees.len(), intentos);
    assert!(worktrees.iter().all(|r| !std::path::Path::new(r).exists()));
    let pico = ejecutor.maximo.load(SeqCst);
    assert!(pico <= n);
    if cita { assert_eq!(pico, n); }
    if modo == "solapado" { assert_eq!(pico, 1); }
    let barrera = Barrier::new(integrables.len());
    let integraciones = std::thread::scope(|s| {
        integrables.iter().map(|tid| {
            s.spawn(|| {
                let mut store = e.store();
                barrera.wait();
                let resultado = integrar_fase(&mut store, &e.data, &id, tid);
                (resultado.err(), ESPERA_INTEGRACION_US.get())
            })
        }).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>()
    });
    let exitos = integraciones.iter().filter(|(error, _)| error.is_none()).count();
    let conflictos = integraciones.iter().filter(|(error, _)| error.as_ref().is_some_and(|e| e.contains("CONFLICTO_INTEGRACION"))).count();
    let fallos = integraciones.len() - exitos;
    assert_eq!(fallos, conflictos, "{integraciones:?}");
    assert_eq!(fallos, if modo == "solapado" { n - 1 } else { 0 });
    let fusiones = git_seguro(&e.repo, &["rev-list", "--merges", "--count", "HEAD"]).unwrap();
    assert_eq!(fusiones.parse::<usize>().unwrap(), exitos);
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());
    let documento: serde_json::Value = serde_json::from_slice(&std::fs::read(e.data.join("objetivos.json")).unwrap()).unwrap();
    assert_eq!(documento["objetivos"][0]["tareas"].as_array().unwrap().len(), n);
    let (cpu, rss) = recursos(0);
    let (cpu_hijos, _) = recursos(-1);
    println!("BANCO_ESCALA {}", json!({
        "fases": n, "escenario": modo, "ms": inicio.elapsed().as_millis(), "despacho_ms": despacho_ms,
        "cpu_proceso_s": if cfg!(unix) { Some(cpu - cpu_antes) } else { None },
        "cpu_hijos_s": if cfg!(unix) { Some(cpu_hijos - hijos_antes) } else { None },
        "rss_proceso_bytes": if cfg!(unix) { Some(rss) } else { None },
        "pico_agentes": pico, "worktrees": worktrees.len(), "integradas": exitos,
        "conflictos_integracion": conflictos, "espera_lock_us": integraciones.iter().map(|x| x.1).sum::<u64>(),
        "max_espera_lock_us": integraciones.iter().map(|x| x.1).max(), "coherente": true,
        "creacion_worktrees_us": SUMA_WORKTREES_US.load(SeqCst),
        "reintentos_store": REINTENTOS_STORE.load(SeqCst), "cita": cita,
        "intentos": intentos, "fallos_agente_programados": 2 * usize::from(mixto), "cancelaciones_programadas": usize::from(mixto)
    }));
    std::fs::remove_dir_all(e.repo.parent().unwrap()).unwrap();
}
