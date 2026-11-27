use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use fiber_rs::agents::ejecutor_desde_env;
use fiber_rs::autonomia::paso_objetivo;
use fiber_rs::fases_integracion::integrar_fase;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::mission::{ConfigModelo, ManifiestoMision};
use fiber_rs::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use fiber_rs::objetivos_store::{ObjetivosStore, StorePorOperacion};
use fiber_rs::safe_git::{git_seguro, head_sha, inicializar_repo_desechable};
use serde_json::{json, Value};
use uuid::Uuid;

fn exigir(ok: bool, mensaje: &str) -> Result<(), String> {
    if ok {
        Ok(())
    } else {
        Err(mensaje.into())
    }
}

struct Limpieza(PathBuf);
impl Drop for Limpieza {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn modelo() -> ConfigModelo {
    ConfigModelo {
        modelo: Some("gpt-6-sol".into()),
        esfuerzo: Some("medium".into()),
    }
}

fn manifiesto(repo: &Path, base: &str, id: &str, archivo: &str) -> Value {
    json!({
        "schema":"orchestor.mission/v1",
        "project":{"id":"prueba-real-fases","repo":repo,"base_commit":base,"test_command":"grep -r 'pub fn uno' src && echo 'PRUEBAS OK'"},
        "objective":format!("{id}: crea solo el archivo {archivo} con exactamente una función pública `pub fn uno() -> u8 {{ 1 }}`. Es un repositorio de prueba sin Cargo: no hacen falta pruebas, módulos, documentación ni otros archivos; si el archivo existe con esa función, el trabajo está completo."),
        "supervisor":"codex", "auditor":"claude",
        "supervisor_config":modelo(), "auditor_config":{"modelo":"sonnet","esfuerzo":"low"},
        "assignments":[{"id":id,"agent":"codex","write_scope":[archivo],"config":modelo()}],
        "authorized_files":[archivo], "budget":{"max_provider_invocations":3,"max_repairs":0,"timeout_per_invocation_ms":600000}
    })
}

fn tarea(repo: &Path, base: &str, id: &str, archivo: &str) -> TareaInput {
    TareaInput {
        id: id.into(),
        criterio: format!("Crear {archivo}"),
        depende_de: vec![],
        revision_manual: false,
        archivos_aceptacion: vec![],
        prueba_aceptacion: None,
        cuenta: None,
        variantes: vec![Variante {
            agente: "codex".into(),
            manifiesto: manifiesto(repo, base, id, archivo),
        }],
    }
}

fn crear_objetivo(data: &Path, tareas: Vec<TareaInput>, limite: u8) -> Result<String, String> {
    let solicitud_id = Uuid::new_v4().to_string();
    let entrada = NuevoObjetivo {
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        solicitud_id: solicitud_id.clone(),
        titulo: "Prueba real de fases concurrentes".into(),
        politica: Politica {
            modo: Modo::Semiautonomo,
            concurrencia_maxima_fases: limite,
            max_invocaciones: Some(30),
            ..Default::default()
        },
        tareas,
    };
    entrada.validar()?;
    let objetivo = entrada.construir();
    let mut store = StorePorOperacion::nuevo(data.to_path_buf());
    store.crear(&objetivo)?;
    store.cambiar(&objetivo.id, "autorizar", &mut |o| {
        o.pausado = false;
        Ok(())
    })?;
    Ok(solicitud_id)
}

fn main() {
    if let Err(e) = ejecutar() {
        eprintln!("Prueba real incompleta: {e}");
        std::process::exit(1);
    }
}

fn ejecutar() -> Result<(), String> {
    let raiz = std::env::temp_dir().join(format!("quimera-fases-reales-{}", Uuid::new_v4()));
    let _limpieza = Limpieza(raiz.clone());
    let repo = raiz.join("repo");
    let data = raiz.join("data");
    std::fs::create_dir_all(repo.join("src")).map_err(|e| e.to_string())?;
    inicializar_repo_desechable(&repo)?;
    std::fs::write(repo.join("README.md"), "repo temporal de prueba\n")
        .map_err(|e| e.to_string())?;
    git_seguro(&repo, &["add", "-A"])?;
    git_seguro(&repo, &["commit", "-m", "base de prueba"])?;
    let base = head_sha(&repo)?;

    let seed = manifiesto(&repo, &base, "semilla", "src/semilla.rs");
    let seed: ManifiestoMision = serde_json::from_value(seed).map_err(|e| e.to_string())?;
    let env = std::env::vars().collect();
    let ejecutor = ejecutor_desde_env(seed, &env)?;
    let id = crear_objetivo(
        &data,
        vec![
            tarea(&repo, &base, "fase-a", "src/fase_a.rs"),
            tarea(&repo, &base, "fase-b", "src/fase_b.rs"),
        ],
        2,
    )?;
    let worker_data = data.clone();
    let worker_id = id.clone();
    let worker_ejecutor = ejecutor.clone();
    let misiones = Arc::new(MisionesActivas::nueva(2));
    let worker_misiones = misiones.clone();
    let worker = thread::spawn(move || {
        let mut store = StorePorOperacion::nuevo(worker_data.clone());
        paso_objetivo(
            &mut store,
            worker_ejecutor.as_ref(),
            &worker_data,
            &worker_misiones,
            &worker_id,
        )
    });
    let limite = Instant::now() + Duration::from_secs(900);
    let mut max_en_curso = 0usize;
    loop {
        let objetivos = StorePorOperacion::nuevo(data.clone()).listar()?;
        let Some(o) = objetivos.into_iter().find(|o| o.id == id) else {
            return Err("objetivo desaparecido".into());
        };
        let en_curso = o
            .tareas
            .iter()
            .filter(|t| t.estado == fiber_rs::objetivos::EstadoTarea::EnCurso)
            .count();
        max_en_curso = max_en_curso.max(en_curso);
        if o.tareas.iter().all(|t| {
            !matches!(
                t.estado,
                fiber_rs::objetivos::EstadoTarea::Pendiente
                    | fiber_rs::objetivos::EstadoTarea::EnCurso
            )
        }) {
            break;
        }
        if Instant::now() > limite {
            return Err("tiempo agotado esperando fases reales".into());
        }
        thread::sleep(Duration::from_millis(40));
    }
    worker.join().map_err(|_| "worker en pánico")??;
    exigir(
        max_en_curso == 2,
        "el motor no observó dos fases simultáneas",
    )?;
    let inspeccion = StorePorOperacion::nuevo(data.clone()).obtener(&id)?;
    for t in &inspeccion.tareas {
        if t.estado != fiber_rs::objetivos::EstadoTarea::Verificada {
            let evidencia = t
                .mision
                .as_deref()
                .and_then(|run| {
                    std::fs::read(
                        data.join("objetivos-resultados")
                            .join(format!("{run}.json")),
                    )
                    .ok()
                })
                .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
                .unwrap_or(Value::Null);
            eprintln!("Evidencia completa: {evidencia}");
            return Err(format!(
                "{} no terminó verificada ({:?}): {}; evidencia: {} / {}",
                t.entrada.id,
                t.estado,
                t.motivo,
                evidencia
                    .get("reason")
                    .and_then(Value::as_str)
                    .unwrap_or(""),
                evidencia.get("error").and_then(Value::as_str).unwrap_or("")
            ));
        }
    }
    println!("OK: dos fases simultáneas observadas en {max_en_curso} worktrees.");

    let (a, b) = thread::scope(|s| {
        let d1 = data.clone();
        let d2 = data.clone();
        let i1 = id.clone();
        let i2 = id.clone();
        let a = s.spawn(move || {
            integrar_fase(
                &mut StorePorOperacion::nuevo(d1.clone()),
                &d1,
                &i1,
                "fase-a",
            )
        });
        let b = s.spawn(move || {
            integrar_fase(
                &mut StorePorOperacion::nuevo(d2.clone()),
                &d2,
                &i2,
                "fase-b",
            )
        });
        Ok::<_, String>((
            a.join()
                .map_err(|_| "integración A en pánico".to_string())?,
            b.join()
                .map_err(|_| "integración B en pánico".to_string())?,
        ))
    })?;
    a?;
    b?;
    let merges = git_seguro(&repo, &["rev-list", "--merges", "--count", "HEAD"])?;
    exigir(
        merges == "2",
        "las integraciones concurrentes no se serializaron en dos merges",
    )?;
    println!("OK: dos solicitudes simultáneas quedaron serializadas (2 merges). ");

    // Prueba de conflicto de integración contra una fase verificada con base ya movida.
    let base = head_sha(&repo)?;
    let conflicto_id = crear_objetivo(
        &data,
        vec![tarea(&repo, &base, "conflicto", "src/conflicto.rs")],
        2,
    )?;
    paso_objetivo(
        &mut StorePorOperacion::nuevo(data.clone()),
        ejecutor.as_ref(),
        &data,
        &MisionesActivas::nueva(2),
        &conflicto_id,
    )?;
    std::fs::write(
        repo.join("src/conflicto.rs"),
        "extern crate hay_conflicto;\n",
    )
    .map_err(|e| e.to_string())?;
    git_seguro(&repo, &["add", "-A"])?;
    git_seguro(&repo, &["commit", "-m", "cambio externo"])?;
    let error = integrar_fase(
        &mut StorePorOperacion::nuevo(data.clone()),
        &data,
        &conflicto_id,
        "conflicto",
    )
    .unwrap_err();
    exigir(
        error.contains("CONFLICTO_INTEGRACION"),
        "no se detectó conflicto al integrar",
    )?;
    println!("OK: conflicto detectado y conservado para revisión.");

    // Cancelación de proceso real: iniciar otra tarea y cancelarla mientras está EnCurso.
    let base = head_sha(&repo)?;
    let cancel_id = crear_objetivo(
        &data,
        vec![tarea(&repo, &base, "cancelar", "src/cancelar.rs")],
        2,
    )?;
    let ejecutor_cancel = ejecutor.clone();
    let d = data.clone();
    let i = cancel_id.clone();
    let cancel_misiones = Arc::new(MisionesActivas::nueva(2));
    let cm = cancel_misiones.clone();
    let hilo = thread::spawn(move || {
        paso_objetivo(
            &mut StorePorOperacion::nuevo(d.clone()),
            ejecutor_cancel.as_ref(),
            &d,
            &cm,
            &i,
        )
    });
    let mut cancelado = false;
    let tope = Instant::now() + Duration::from_secs(90);
    while Instant::now() < tope {
        let o = StorePorOperacion::nuevo(data.clone()).obtener(&cancel_id)?;
        if let Some(run) = o
            .tareas
            .first()
            .filter(|t| t.estado == fiber_rs::objetivos::EstadoTarea::EnCurso)
            .and_then(|t| t.mision.as_deref())
        {
            cancelado = cancel_misiones.cancelar(run);
            break;
        }
        thread::sleep(Duration::from_millis(25));
    }
    hilo.join()
        .map_err(|_| "worker de cancelación en pánico")??;
    exigir(
        cancelado,
        "no se pudo enviar cancelación a una fase real activa",
    )?;
    let estado = StorePorOperacion::nuevo(data.clone())
        .obtener(&cancel_id)?
        .tareas[0]
        .estado
        .clone();
    exigir(
        estado == fiber_rs::objetivos::EstadoTarea::EsperandoAprobacion,
        "la cancelación no dejó la tarea en revisión",
    )?;
    println!("OK: cancelación enviada a fase real activa.");
    let _ = raiz;
    Ok(())
}
