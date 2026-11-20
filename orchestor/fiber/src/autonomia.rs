//! Persistent orchestration, deliberately reusing the existing mission executor.
//! The worker never accepts completion reports or permission changes from a model.
use crate::{
    backend::{BackendError, FiberBackend},
    objetivos::*,
    objetivos_store::ObjetivosStore,
};
use serde_json::Value;
use std::{
    fs::OpenOptions,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Duration,
};

fn error(e: impl ToString) -> BackendError {
    BackendError::ConfiguracionInvalida(e.to_string())
}

pub fn comando(
    data: &Path,
    backend: &dyn FiberBackend,
    accion: &str,
    datos: Value,
) -> Result<Value, BackendError> {
    let mut db = ObjetivosStore::abrir(data).map_err(error)?;
    if accion == "listar" {
        return serde_json::to_value(db.listar().map_err(error)?).map_err(error);
    }
    if accion == "crear" {
        let input: NuevoObjetivo = serde_json::from_value(datos).map_err(error)?;
        input.validar().map_err(error)?;
        for t in &input.tareas {
            for v in &t.variantes {
                let check = backend.validar_manifiesto(&v.manifiesto.to_string())?;
                if !check.valido {
                    return Err(error(check.errores.join("; ")));
                }
            }
        }
        let o = input.construir();
        if let Some(existente) = db
            .listar()
            .map_err(error)?
            .into_iter()
            .find(|x| x.id == o.id)
        {
            if existente.firma_solicitud != o.firma_solicitud {
                return Err(error("solicitud_id ya utilizado con otros parámetros"));
            }
            return serde_json::to_value(existente).map_err(error);
        }
        db.crear(&o).map_err(error)?;
        return serde_json::to_value(o).map_err(error);
    }
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| error("Falta id"))?;
    if accion == "eventos" {
        return db.eventos(id).map_err(error);
    }
    let result=db.cambiar(id,accion,|o| {
        match accion {
            "pausar" => o.pausado=true,
            "continuar" => { if o.cancelado { return Err("Objetivo cancelado".into()); } o.pausado=false; },
            "cancelar" => { o.cancelado=true; o.pausado=true;
                for t in &mut o.tareas { if !matches!(t.estado,EstadoTarea::Ejecutando|EstadoTarea::Preparando|EstadoTarea::Verificada|EstadoTarea::BloqueadaRecuperacion) { t.estado=EstadoTarea::Cancelada; } }
            },
            // Explicit operator decision, preserving total attempts and all evidence.
            "aprobar_tarea" => {
                if o.cancelado { return Err("Objetivo cancelado".into()); }
                let tid=datos.get("tarea").and_then(Value::as_str).ok_or("Falta tarea")?;
                let t=o.tareas.iter_mut().find(|t|t.entrada.id==tid).ok_or("Tarea desconocida")?;
                if t.estado != EstadoTarea::EsperandoHumano || t.intentos>=o.politica.intentos_totales {
                    return Err("La tarea no admite reintento; no se reinician límites ni bloqueos de recuperación".into());
                }
                // Safety/ambiguous outcomes cannot be overridden through a retry button.
                if t.motivo.starts_with("BLOQUEO:") { return Err("Requiere diagnóstico; no se admite reintento automático".into()); }
                if t.intentos_agente>=o.politica.intentos_por_agente {
                    if t.variante+1>=t.entrada.variantes.len() { return Err("No queda otro agente autorizado".into()); }
                    t.variante+=1; t.intentos_agente=0;
                }
                t.estado=EstadoTarea::Pendiente;
                t.motivo="Nuevo intento autorizado explícitamente por el operador".into();
            },
            _ => return Err("Acción de objetivos desconocida".into()),
        }
        Ok(())
    }).map_err(error)?;
    serde_json::to_value(result).map_err(error)
}

pub struct Trabajador {
    parar: Arc<AtomicBool>,
    hilo: Option<std::thread::JoinHandle<()>>,
}
impl Drop for Trabajador {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(h) = self.hilo.take() {
            let _ = h.join();
        }
    }
}
/// OS lock is held for the lifetime of the worker: no expiring lease can start
/// a second dispatcher while an old process still has authority.
pub fn iniciar(data: PathBuf, backend: Arc<dyn FiberBackend>) -> Result<Trabajador, String> {
    std::fs::create_dir_all(&data).map_err(|e| e.to_string())?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(data.join("objetivos.worker.lock"))
        .map_err(|e| e.to_string())?;
    fs2::FileExt::try_lock_exclusive(&lock)
        .map_err(|_| "Ya hay un trabajador de objetivos en este directorio".to_string())?;
    let mut db = ObjetivosStore::abrir(&data)?;
    recuperar(&mut db, backend.as_ref())?;
    let parar = Arc::new(AtomicBool::new(false));
    let stop = parar.clone();
    let hilo = std::thread::spawn(move || {
        let _lock = lock;
        while !stop.load(Ordering::SeqCst) {
            if let Err(e) = paso(&mut db, backend.as_ref()) {
                eprintln!("[OBJETIVOS] {e}");
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    Ok(Trabajador {
        parar,
        hilo: Some(hilo),
    })
}
/// A lost acknowledgement is not evidence that a mission never started.
pub fn recuperar(db: &mut ObjetivosStore, backend: &dyn FiberBackend) -> Result<(), String> {
    for o in db.listar()? {
        for (i, tarea) in o.tareas.iter().enumerate() {
            if !matches!(
                tarea.estado,
                EstadoTarea::Preparando
                    | EstadoTarea::Ejecutando
                    | EstadoTarea::BloqueadaRecuperacion
            ) {
                continue;
            }
            let resultado = tarea.mision.as_deref().and_then(|id| {
                let manifiesto = &tarea.entrada.variantes[tarea.variante].manifiesto;
                backend
                    .resultado_objetivo(id, manifiesto, true)
                    .ok()
                    .flatten()
                    .filter(|detalle| {
                        detalle.resumen.id == id && termino(detalle) && parada_confirmada(detalle)
                    })
            });
            if let Some(detalle) = resultado {
                guardar_resultado(db, &o.id, i, &detalle, "resultado_recuperado")?;
            } else if tarea.estado != EstadoTarea::BloqueadaRecuperacion {
                bloquear(
                    db,
                    &o.id,
                    i,
                    "recuperacion_bloqueada",
                    "Reinicio sin resultado final confirmado. La misión no se repetirá",
                )?;
            }
        }
    }
    Ok(())
}

fn bloquear(
    db: &mut ObjetivosStore,
    id: &str,
    i: usize,
    evento: &str,
    motivo: &str,
) -> Result<(), String> {
    db.cambiar(id, evento, |o| {
        o.tareas[i].estado = EstadoTarea::BloqueadaRecuperacion;
        o.tareas[i].motivo = motivo.into();
        Ok(())
    })
    .map(|_| ())
}

fn termino(d: &crate::backend::DetalleMision) -> bool {
    d.resumen.finalizado_en.is_some()
}
fn parada_confirmada(d: &crate::backend::DetalleMision) -> bool {
    !d.recibos.is_empty()
        && d.recibos
            .iter()
            .all(|r| r.terminacion == "CONFIRMED" && !r.hijos_sueltos)
        && d.ciclos
            .iter()
            .all(|c| c.pruebas.terminacion_confirmada && !c.pruebas.procesos_huerfanos)
}
fn guardar_resultado(
    db: &mut ObjetivosStore,
    id: &str,
    i: usize,
    d: &crate::backend::DetalleMision,
    evento: &str,
) -> Result<(), String> {
    db.cambiar(id, evento, |o| {
        let seguro = parada_confirmada(d);
        if !seguro {
            o.tareas[i].estado = EstadoTarea::BloqueadaRecuperacion;
            o.tareas[i].motivo = "BLOQUEO: terminación de procesos sin confirmar".into();
        } else if o.cancelado {
            o.tareas[i].estado = EstadoTarea::Cancelada;
        } else if d.veredicto.verificado
            && d.resumen.veredicto == "VERIFIED"
            && !d.ciclos.is_empty()
            && d.ciclos.iter().all(|c| c.candidato.alcance_limpio)
            && d.ciclos.last().is_some_and(|c| {
                c.pruebas.exit_code == 0
                    && c.pruebas.total > 0
                    && c.auditoria.as_ref().is_some_and(|a| a.veredicto == "PASS")
            })
        {
            o.tareas[i].estado = EstadoTarea::Verificada;
            o.tareas[i].motivo = "Pruebas y auditoría independientes verificadas por Fiber".into();
            if o.politica.modo == Modo::Supervisado {
                o.pausado = true;
            }
        } else {
            let reason = d.veredicto.motivo.clone();
            // Only implementation failures can consume automatic repair attempts.
            let reparable = ["TESTS_FAILED", "AUDIT_REPAIR", "AUDIT_REPAIR_REQUIRED"]
                .contains(&reason.as_str());
            let output = d
                .ciclos
                .last()
                .map(|c| c.pruebas.cola_salida.as_str())
                .unwrap_or("");
            let firma = if reparable {
                format!(
                    "{reason}:{}",
                    crate::contracts::sha256_hex(output.as_bytes())
                )
            } else {
                format!("BLOQUEO: {reason}")
            };
            o.fallo(i, firma, !reparable);
        }
        Ok(())
    })
    .map(|_| ())
}

/// One serialized step, independently testable with a fake mission backend.
pub fn paso(db: &mut ObjetivosStore, backend: &dyn FiberBackend) -> Result<(), String> {
    if !backend.ejecutor_objetivos_habilitado() {
        return Ok(());
    }
    for o in db.listar()? {
        for (i, t) in o.tareas.iter().enumerate() {
            if t.estado == EstadoTarea::Ejecutando {
                let id = t.mision.as_deref().ok_or("Misión activa sin id")?;
                if o.cancelado {
                    let _ = backend.cancelar_mision(id);
                }
                let manifiesto = &t.entrada.variantes[t.variante].manifiesto;
                match backend.resultado_objetivo(id, manifiesto, false) {
                    Ok(Some(d)) if d.resumen.id == id && termino(&d) => {
                        guardar_resultado(db, &o.id, i, &d, "resultado_verificado")?;
                    }
                    Ok(None) => {}
                    Ok(Some(_)) | Err(_) => bloquear(db, &o.id, i, "mision_no_localizable",
                        "No se pudo confirmar el resultado de la misión. El despacho queda bloqueado")?,
                }
                // Do not dispatch another mission until this one is terminal.
                return Ok(());
            }
        }
    }
    // Existing LiveRunner permits only one active mission. Serialize dispatch.
    for o in db.listar()? {
        if o.tareas.iter().any(|t| {
            matches!(
                t.estado,
                EstadoTarea::BloqueadaRecuperacion | EstadoTarea::Preparando
            )
        }) {
            return Ok(());
        }
    }
    for o in db.listar()? {
        for i in 0..o.tareas.len() {
            if !o.lista(i) {
                continue;
            }
            // VERIFIED candidates are not automatically applied to the next task's base.
            // Until explicit integration exists, never assume dependencies changed a repo.
            if !o.tareas[i].entrada.depende_de.is_empty() {
                db.cambiar(&o.id, "integracion_pendiente", |o| {
                    o.tareas[i].estado = EstadoTarea::EsperandoHumano;
                    o.tareas[i].motivo = "BLOQUEO: dependencias verificadas requieren integrar sus candidatos y autorizar un nuevo manifiesto base".into();
                    Ok(())
                })?;
                continue;
            }
            let reserved = db.cambiar(&o.id, "intento_reservado", |o| {
                if !o.lista(i) {
                    return Err("El objetivo cambió antes de reservar".into());
                }
                let t = &mut o.tareas[i];
                if t.intentos >= o.politica.intentos_totales
                    || t.intentos_agente >= o.politica.intentos_por_agente
                {
                    return Err("Límite de intentos".into());
                }
                t.intentos += 1;
                t.intentos_agente += 1;
                let id = uuid::Uuid::new_v4().to_string();
                t.historial_misiones.push(id.clone());
                t.mision = Some(id);
                t.estado = EstadoTarea::Preparando;
                t.motivo = "Preparando ejecución autorizada".into();
                Ok(())
            })?;
            let tarea = &reserved.tareas[i];
            let manifest = &tarea.entrada.variantes[tarea.variante].manifiesto;
            let id = tarea.mision.as_deref().ok_or("Reserva sin identificador")?;
            // Persist the ID before invoking the executor so a lost acknowledgement
            // can be reconciled without dispatching the same mission again.
            match backend.despachar_objetivo(id, manifest) {
                Ok(()) => {
                    db.cambiar(&o.id, "mision_asignada", |o| {
                        o.tareas[i].estado = EstadoTarea::Ejecutando;
                        Ok(())
                    })?;
                }
                Err(e) => bloquear(
                    db,
                    &o.id,
                    i,
                    "despacho_rechazado",
                    &format!("BLOQUEO: despacho sin resultado confirmado: {e}"),
                )?,
            }
            return Ok(());
        }
    }
    Ok(())
}
