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
    if accion == "listar_plantillas" {
        return db.listar_plantillas().map_err(error);
    }
    if accion == "guardar_plantilla" {
        let id = datos["id"].as_str().ok_or_else(|| error("Falta id"))?;
        let nombre = datos["nombre"]
            .as_str()
            .ok_or_else(|| error("Falta nombre"))?;
        let objetivo = db.obtener(id).map_err(error)?;
        return db.guardar_plantilla(nombre, &objetivo).map_err(error);
    }
    if matches!(accion, "previsualizar_plantilla" | "crear_desde_plantilla") {
        let id = datos["plantilla"]
            .as_str()
            .ok_or_else(|| error("Falta plantilla"))?;
        let mut entrada = db.obtener_plantilla(id).map_err(error)?;
        entrada.solicitud_id = datos["solicitud_id"]
            .as_str()
            .ok_or_else(|| error("Falta solicitud_id"))?
            .to_owned();
        if let Some(titulo) = datos["titulo"].as_str() {
            entrada.titulo = titulo.to_owned();
        }
        let accion = if accion == "previsualizar_plantilla" {
            "previsualizar"
        } else {
            "crear"
        };
        return comando(
            data,
            backend,
            accion,
            serde_json::to_value(entrada).map_err(error)?,
        );
    }
    if accion == "listar" {
        return serde_json::to_value(db.listar().map_err(error)?).map_err(error);
    }
    if matches!(accion, "crear" | "previsualizar") {
        let input: NuevoObjetivo = serde_json::from_value(datos).map_err(error)?;
        input.validar().map_err(error)?;
        let mut contratos = Vec::new();
        for t in &input.tareas {
            let mut pruebas = Vec::new();
            for v in &t.variantes {
                let check = backend.validar_manifiesto(&v.manifiesto.to_string())?;
                if !check.valido {
                    return Err(error(check.errores.join("; ")));
                }
                if accion == "previsualizar" {
                    let resumen = check.resumen.ok_or_else(|| error("Falta el resumen S0"))?;
                    pruebas.push(serde_json::json!({
                        "agente": v.agente, "base": resumen.base_commit,
                        "proyecto": resumen.proyecto_id, "comando_pruebas": resumen.comando_pruebas,
                        "alcance": resumen.asignaciones.iter().flat_map(|a| &a.write_scope).collect::<Vec<_>>()
                    }));
                }
            }
            contratos.push(pruebas);
        }
        let o = input.construir();
        if accion == "previsualizar" {
            return Ok(serde_json::json!({
                "politica": o.politica,
                "tareas": o.tareas.iter().enumerate().map(|(i,t)| serde_json::json!({
                    "id": t.entrada.id, "criterio": t.entrada.criterio,
                    "depende_de": t.entrada.depende_de,
                    "agentes": t.entrada.variantes.iter().map(|v| &v.agente).collect::<Vec<_>>(),
                    "revision_manual": t.entrada.revision_manual,
                    "archivos_aceptacion": t.entrada.archivos_aceptacion,
                    "contratos": contratos[i],
                    "invocaciones_por_intento": o.costo_intento(i)
                })).collect::<Vec<_>>()
            }));
        }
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
    if matches!(accion, "memoria" | "buscar_memoria") {
        if accion == "buscar_memoria" {
            let consulta = datos["consulta"]
                .as_str()
                .map(str::trim)
                .filter(|q| !q.is_empty() && q.chars().count() <= 2000)
                .ok_or_else(|| error("La consulta debe tener entre 1 y 2000 caracteres"))?;
            let casos = memoria(&db, backend, &datos).map_err(error)?;
            return Ok(ordenar_memoria(consulta, casos));
        }
        return memoria(&db, backend, &datos)
            .map(Value::Array)
            .map_err(error);
    }
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| error("Falta id"))?;
    if accion == "proponer_division" {
        validar_division_por_rutas(&datos).map_err(error)?;
        let objetivo = db
            .listar()
            .map_err(error)?
            .into_iter()
            .find(|o| o.id == id)
            .ok_or_else(|| error("Objetivo desconocido"))?;
        let propuesta =
            crate::objetivo_division::proponer(&objetivo, backend, &datos).map_err(error)?;
        return serde_json::to_value(propuesta).map_err(error);
    }
    if accion == "eventos" {
        return db.eventos(id).map_err(error);
    }
    if accion == "reporte" {
        return db.reporte(id).map_err(error);
    }
    let result=db.cambiar(id,accion,|o| {
        match accion {
            "pausar" => o.pausado=true,
            "continuar" => { if o.cancelado || o.vencio(chrono::Utc::now()) { return Err("Objetivo cancelado o vencido".into()); } o.pausado=false; },
            "cancelar" => { o.cancelado=true; o.pausado=true;
                for t in &mut o.tareas { if !matches!(t.estado,EstadoTarea::Ejecutando|EstadoTarea::Preparando|EstadoTarea::Verificada|EstadoTarea::BloqueadaRecuperacion) { t.estado=EstadoTarea::Cancelada; } }
            },
            // Explicit operator decision, preserving total attempts and all evidence.
            "registrar_validacion_host" => {
                let entrada = serde_json::from_value::<crate::objetivo_validacion::ObservacionInput>(
                    datos["observacion"].clone()
                ).map_err(|e| e.to_string())?;
                if o.observaciones_host.len() >= 100 {
                    return Err("El objetivo alcanzó el límite de observaciones".into());
                }
                o.observaciones_host.push(entrada.registrar()?);
            },
            "confirmar_integracion" => confirmar_integracion(o, backend, &datos)?,
            "preparar_reversion" => preparar_reversion(o, backend, &datos)?,
            "revisar_recuperacion" => revisar_recuperacion(o, backend, &datos)?,
            "descartar_tarea" => {
                let id = datos.get("tarea").and_then(Value::as_str).ok_or("Falta tarea")?;
                let tarea = o.tareas.iter_mut().find(|t| t.entrada.id == id).ok_or("Tarea desconocida")?;
                if !matches!(tarea.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoHumano) {
                    return Err("Solo se puede descartar una tarea pendiente o esperando decisión".into());
                }
                tarea.intento_aprobado = false;
                tarea.estado = EstadoTarea::Cancelada;
                tarea.motivo = "Tarea descartada por el operador. Se conserva la evidencia de sus intentos".into();
            },
            "reordenar_plan" => reordenar_plan(o, &datos)?,
            "aplicar_division" => {
                validar_division_por_rutas(&datos)?;
                let propuesta = crate::objetivo_division::proponer(o, backend, &datos)?;
                crate::objetivo_division::aplicar(o, propuesta, datos["huella"].as_str())?;
            },

            "aprobar_tarea" => {
                if o.cancelado || o.vencio(chrono::Utc::now()) { return Err("Objetivo cancelado o vencido".into()); }
                let tid=datos.get("tarea").and_then(Value::as_str).ok_or("Falta tarea")?;
                let t=o.tareas.iter_mut().find(|t|t.entrada.id==tid).ok_or("Tarea desconocida")?;
                if t.estado == EstadoTarea::Pendiente && t.entrada.revision_manual && !t.intento_aprobado {
                    t.intento_aprobado = true;
                    return Ok(());
                }
                if t.estado != EstadoTarea::EsperandoHumano || t.intentos>=o.politica.intentos_totales {
                    return Err("La tarea no admite reintento; no se reinician límites ni bloqueos de recuperación".into());
                }
                // Safety/ambiguous outcomes cannot be overridden through a retry button.
                if t.motivo.starts_with("BLOQUEO:") { return Err("Requiere diagnóstico; no se admite reintento automático".into()); }
                if t.intentos_agente>=o.politica.intentos_por_agente {
                    if t.variante+1>=t.entrada.variantes.len() { return Err("No queda otro agente autorizado".into()); }
                    t.variante+=1; t.intentos_agente=0;
                }
                t.intento_aprobado = true;
                t.estado=EstadoTarea::Pendiente;
                t.motivo="Nuevo intento autorizado explícitamente por el operador".into();
            },
            _ => return Err("Acción de objetivos desconocida".into()),
        }
        Ok(())
    }).map_err(error)?;
    serde_json::to_value(result).map_err(error)
}

fn validar_division_por_rutas(datos: &Value) -> Result<(), String> {
    if datos["semantica"].as_bool() == Some(true) {
        return Err("La división ahora se realiza por rutas. Solicite una propuesta nueva".into());
    }
    Ok(())
}

fn memoria(
    db: &ObjetivosStore,
    backend: &dyn FiberBackend,
    datos: &Value,
) -> Result<Vec<Value>, String> {
    let proyecto = datos
        .get("proyecto")
        .and_then(Value::as_str)
        .ok_or("Falta proyecto")?;
    let base = datos
        .get("base_commit")
        .and_then(Value::as_str)
        .filter(|base| crate::contracts::is_git_sha(base))
        .ok_or("Base Git inválida")?;
    backend
        .verificar_base_integrada(proyecto, base, &[])
        .map_err(|e| e.to_string())?;

    let mut casos = Vec::new();
    for objetivo in db.listar()?.into_iter().rev() {
        for tarea in objetivo
            .tareas
            .iter()
            .filter(|t| t.estado == EstadoTarea::Verificada)
        {
            let manifiesto = &tarea.entrada.variantes[tarea.variante].manifiesto;
            if proyecto_manifest(manifiesto).ok() != Some(proyecto) {
                continue;
            }
            let Some(id) = tarea.mision.as_deref() else {
                continue;
            };
            let Ok(Some(resultado)) = backend.resultado_objetivo(id, manifiesto, true) else {
                continue;
            };
            let Some(candidato) = resultado.resumen.candidato_sha.as_ref() else {
                continue;
            };
            if !resultado.veredicto.verificado
                || resultado.resumen.id != id
                || backend
                    .verificar_solucion_vigente(proyecto, base, candidato)
                    .is_err()
            {
                continue;
            }
            casos.push(serde_json::json!({
                "objetivo": objetivo.titulo, "tarea": tarea.entrada.id, "criterio": tarea.entrada.criterio,
                "mision": id, "candidato": candidato, "base_original": resultado.base_commit,
                "pruebas": resultado.comando_pruebas
            }));
            if casos.len() == 20 {
                return Ok(casos);
            }
        }
    }
    Ok(casos)
}

fn ordenar_memoria(consulta: &str, casos: Vec<Value>) -> Value {
    let documentos: Vec<String> = casos
        .iter()
        .map(|caso| {
            let titulo = caso["objetivo"].as_str().unwrap_or_default();
            let criterio = caso["criterio"].as_str().unwrap_or_default();
            format!("{titulo}\n{criterio}").chars().take(1400).collect()
        })
        .collect();
    if casos.is_empty() {
        return serde_json::json!({"modo": "sin_casos", "casos": []});
    }
    let palabras = |texto: &str| -> std::collections::BTreeSet<String> {
        texto
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| !p.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let consulta = palabras(consulta);
    let mut orden: Vec<_> = (0..casos.len()).collect();
    orden.sort_by_cached_key(|&i| {
        std::cmp::Reverse(palabras(&documentos[i]).intersection(&consulta).count())
    });
    let casos: Vec<_> = orden.into_iter().map(|i| &casos[i]).collect();
    serde_json::json!({"modo": "lexico", "casos": casos})
}

fn revisar_recuperacion(
    o: &mut Objetivo,
    backend: &dyn FiberBackend,
    datos: &Value,
) -> Result<(), String> {
    if !o.pausado {
        return Err("Pause el objetivo antes de revisar la recuperación".into());
    }
    let id = datos
        .get("tarea")
        .and_then(Value::as_str)
        .ok_or("Falta tarea")?;
    let tarea = o
        .tareas
        .iter_mut()
        .find(|t| t.entrada.id == id)
        .ok_or("Tarea desconocida")?;
    if tarea.estado != EstadoTarea::BloqueadaRecuperacion {
        return Err("La tarea no está bloqueada por recuperación".into());
    }
    let actual = crate::objetivo_reinicio::identidad_arranque();
    if !crate::objetivo_reinicio::cambio_arranque(
        tarea.arranque_reserva.as_deref(),
        actual.as_deref(),
    ) {
        return Err(
            "No se pudo demostrar que el sistema reinició desde la reserva de esta misión".into(),
        );
    }
    let manifiesto = &tarea.entrada.variantes[tarea.variante].manifiesto;
    let proyecto = proyecto_manifest(manifiesto)?;
    let base = manifiesto
        .pointer("/project/base_commit")
        .and_then(Value::as_str)
        .ok_or("Manifiesto sin base Git")?;
    backend
        .verificar_base_integrada(proyecto, base, &[])
        .map_err(|e| e.to_string())?;
    tarea.estado = if o.cancelado || o.vencido {
        EstadoTarea::Cancelada
    } else {
        EstadoTarea::EsperandoHumano
    };
    tarea.motivo = "Procesos descartados por reinicio del host y base Git limpia. Resultado desconocido. Revise los cambios aislados antes de autorizar otro intento".into();
    Ok(())
}

fn reordenar_plan(o: &mut Objetivo, datos: &Value) -> Result<(), String> {
    if !o.pausado
        || o.cancelado
        || o.vencido
        || o.tareas.iter().any(|t| {
            matches!(
                t.estado,
                EstadoTarea::Preparando
                    | EstadoTarea::Ejecutando
                    | EstadoTarea::BloqueadaRecuperacion
            )
        })
    {
        return Err("Pause el objetivo y cierre la ejecución actual antes de reordenarlo".into());
    }
    let revision = datos
        .get("revision")
        .and_then(Value::as_u64)
        .ok_or("Falta revisión del plan")?;
    if revision != u64::from(o.revision_plan) {
        return Err("El plan cambió. Actualice su revisión antes de reordenarlo".into());
    }
    let orden = datos
        .get("orden")
        .and_then(Value::as_array)
        .ok_or("Falta el orden de tareas")?;
    if orden.len() != o.tareas.len() {
        return Err("El orden debe incluir todas las tareas".into());
    }
    let mut visitadas = std::collections::BTreeSet::new();
    let mut tareas = Vec::with_capacity(orden.len());
    for id in orden {
        let id = id.as_str().ok_or("ID de tarea inválido")?;
        let tarea = o
            .tareas
            .iter()
            .find(|t| t.entrada.id == id)
            .ok_or("Tarea desconocida")?;
        if tarea
            .entrada
            .depende_de
            .iter()
            .any(|d| !visitadas.contains(d.as_str()))
            || !visitadas.insert(id)
        {
            return Err(
                "El orden contiene duplicados o tareas anteriores a sus dependencias".into(),
            );
        }
        let mut tarea = tarea.clone();
        tarea.intento_aprobado = false;
        tareas.push(tarea);
    }
    o.revision_plan = o.revision_plan.checked_add(1).ok_or("Revisión agotada")?;
    o.tareas = tareas;
    Ok(())
}

fn preparar_reversion(
    o: &mut Objetivo,
    backend: &dyn FiberBackend,
    datos: &Value,
) -> Result<(), String> {
    if !o.pausado
        || o.tareas.iter().any(|t| {
            matches!(
                t.estado,
                EstadoTarea::Preparando
                    | EstadoTarea::Ejecutando
                    | EstadoTarea::BloqueadaRecuperacion
            )
        })
    {
        return Err(
            "Pause el objetivo y cierre cualquier ejecución incierta para preparar una reversión"
                .into(),
        );
    }
    let id = datos["tarea"].as_str().ok_or("Falta tarea")?;
    let t = o
        .tareas
        .iter_mut()
        .find(|t| t.entrada.id == id && t.estado == EstadoTarea::Verificada)
        .ok_or("La tarea debe estar verificada")?;
    let mision = t.mision.as_deref().ok_or("Falta la misión verificada")?;
    let manifiesto = &t.entrada.variantes[t.variante].manifiesto;
    let resultado = backend
        .resultado_objetivo(mision, manifiesto, true)
        .map_err(|e| e.to_string())?
        .filter(|d| d.veredicto.verificado && d.resumen.id == mision)
        .ok_or("No hay evidencia final verificable de la misión")?;
    let candidato = resultado
        .resumen
        .candidato_sha
        .as_deref()
        .ok_or("Falta el candidato verificado")?;
    if datos["candidato"].as_str() != Some(candidato) {
        return Err(
            "El commit de la confirmación debe coincidir con el candidato verificado".into(),
        );
    }
    let rollback = backend
        .preparar_reversion(
            proyecto_manifest(manifiesto)?,
            &resultado.base_commit,
            candidato,
            mision,
        )
        .map_err(|e| e.to_string())?;
    t.candidato_reversion = Some(rollback);
    Ok(())
}

fn confirmar_integracion(
    o: &mut Objetivo,
    backend: &dyn FiberBackend,
    datos: &Value,
) -> Result<(), String> {
    let id = datos
        .get("tarea")
        .and_then(Value::as_str)
        .ok_or("Falta tarea")?;
    let base = datos
        .get("base_commit")
        .and_then(Value::as_str)
        .filter(|base| crate::contracts::is_git_sha(base))
        .ok_or("Base Git inválida")?;
    let i = o
        .tareas
        .iter()
        .position(|t| t.entrada.id == id)
        .ok_or("Tarea desconocida")?;
    let tarea = &o.tareas[i];
    if o.cancelado
        || o.vencido
        || tarea.intentos != 0
        || tarea.base_integrada.is_some()
        || tarea.entrada.depende_de.is_empty()
        || !matches!(
            tarea.estado,
            EstadoTarea::Pendiente | EstadoTarea::EsperandoHumano
        )
    {
        return Err("Esta tarea no admite confirmar una base integrada".into());
    }
    let proyecto = proyecto_manifest(&tarea.entrada.variantes[0].manifiesto)?;
    let mut candidatos = Vec::new();
    for dependencia in &tarea.entrada.depende_de {
        let previa = o
            .tareas
            .iter()
            .find(|t| &t.entrada.id == dependencia)
            .filter(|t| t.estado == EstadoTarea::Verificada)
            .ok_or("Falta verificar una dependencia")?;
        if let Some(reversion) = &previa.candidato_reversion {
            if backend
                .verificar_base_integrada(proyecto, base, std::slice::from_ref(&reversion.commit))
                .is_ok()
            {
                return Err("La nueva base incluye la reversión de una dependencia".into());
            }
        }
        let manifiesto = &previa.entrada.variantes[previa.variante].manifiesto;
        if proyecto_manifest(manifiesto)? != proyecto {
            return Err(
                "La integración requiere dependencias del mismo proyecto registrado".into(),
            );
        }
        let mision = previa
            .mision
            .as_deref()
            .ok_or("Dependencia sin misión registrada")?;
        let resultado = backend
            .resultado_objetivo(mision, manifiesto, true)
            .map_err(|e| e.to_string())?
            .filter(|d| d.resumen.id == mision && d.veredicto.verificado)
            .ok_or("Falta evidencia final verificable de una dependencia")?;
        candidatos.push(
            resultado
                .resumen
                .candidato_sha
                .ok_or("Dependencia sin commit candidato")?,
        );
    }
    backend
        .verificar_base_integrada(proyecto, base, &candidatos)
        .map_err(|e| e.to_string())?;
    let tarea = &mut o.tareas[i];
    for variante in &mut tarea.entrada.variantes {
        variante.manifiesto["project"]["base_commit"] = Value::String(base.to_owned());
    }
    tarea.intento_aprobado = false;
    o.revision_plan = o.revision_plan.checked_add(1).ok_or("Revisión agotada")?;
    tarea.base_integrada = Some(base.to_owned());
    tarea.estado = EstadoTarea::Pendiente;
    tarea.motivo = format!("Base integrada y autorizada por el operador: {base}");
    Ok(())
}

fn proyecto_manifest(manifiesto: &Value) -> Result<&str, String> {
    manifiesto
        .pointer("/project/id")
        .and_then(Value::as_str)
        .ok_or_else(|| "El manifiesto no identifica un proyecto".into())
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
        if seguro {
            if let Some(uso) = o.tareas[i]
                .uso_intentos
                .iter_mut()
                .find(|u| u.mision == d.resumen.id)
            {
                let mut invocaciones_por_proveedor = std::collections::BTreeMap::new();
                for recibo in &d.recibos {
                    *invocaciones_por_proveedor
                        .entry(recibo.proveedor.clone())
                        .or_default() += 1;
                }
                uso.uso_observado = Some(UsoObservado {
                    invocaciones_por_proveedor,
                    duracion_ms: d.resumen.duracion_ms.or_else(|| {
                        let inicio =
                            chrono::DateTime::parse_from_rfc3339(&d.resumen.iniciado_en).ok()?;
                        let fin = chrono::DateTime::parse_from_rfc3339(
                            d.resumen.finalizado_en.as_deref()?,
                        )
                        .ok()?;
                        u64::try_from((fin - inicio).num_milliseconds()).ok()
                    }),
                });
            }
        }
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
            let diagnostico = match reason.as_str() {
                "TESTS_FAILED" => Some(Diagnostico::Pruebas),
                "AUDIT_REPAIR" | "AUDIT_REPAIR_REQUIRED" => Some(Diagnostico::Auditoria),
                _ => None,
            };
            let reparable = diagnostico.is_some();
            o.tareas[i].diagnostico = diagnostico;
            let output = d
                .ciclos
                .last()
                .map(|c| c.pruebas.cola_salida.as_str())
                .unwrap_or("");
            let firma = if reparable {
                format!(
                    "{reason}:{}",
                    crate::contracts::sha256_hex(
                        output
                            .lines()
                            .take(200)
                            .map(crate::castor::normalize_error_line)
                            .collect::<Vec<_>>()
                            .join("\n")
                    )
                )
            } else {
                format!("BLOQUEO: {reason}")
            };
            o.fallo(i, firma, !reparable);
            if o.politica.modo == Modo::Supervisado {
                o.pausado = true;
            }
        }
        Ok(())
    })
    .map(|_| ())
}

/// One serialized step, independently testable with a fake mission backend.
pub fn paso(db: &mut ObjetivosStore, backend: &dyn FiberBackend) -> Result<(), String> {
    paso_en(db, backend, chrono::Utc::now())
}

pub fn paso_en(
    db: &mut ObjetivosStore,
    backend: &dyn FiberBackend,
    ahora: chrono::DateTime<chrono::Utc>,
) -> Result<(), String> {
    if !backend.ejecutor_objetivos_habilitado() {
        return Ok(());
    }
    for o in db.listar()? {
        if !o.vencido && !o.cancelado && o.vencio(ahora) {
            db.cambiar(&o.id, "plazo_agotado", |o| {
                o.vencido = true;
                o.pausado = true;
                Ok(())
            })?;
        }
    }
    let concurrencia = backend.concurrencia_objetivos().clamp(1, 4);
    for o in db.listar()? {
        for (i, t) in o.tareas.iter().enumerate() {
            if t.estado == EstadoTarea::Ejecutando {
                let id = t.mision.as_deref().ok_or("Misión activa sin id")?;
                if o.cancelado || o.vencido {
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
                if concurrencia == 1 {
                    return Ok(());
                }
            }
        }
    }
    // Unknown execution state still prevents new dispatch. With known active
    // runs, keep processing their results and cancel requests independently.
    let objetivos = db.listar()?;
    let mut proyectos_activos = std::collections::BTreeSet::new();
    let mut activas = 0;
    for o in &objetivos {
        if o.tareas.iter().any(|t| {
            matches!(
                t.estado,
                EstadoTarea::BloqueadaRecuperacion | EstadoTarea::Preparando
            )
        }) {
            return Ok(());
        }
        for tarea in o
            .tareas
            .iter()
            .filter(|t| t.estado == EstadoTarea::Ejecutando)
        {
            let manifiesto = &tarea.entrada.variantes[tarea.variante].manifiesto;
            proyectos_activos.insert(proyecto_manifest(manifiesto)?);
            activas += 1;
        }
    }
    if activas >= concurrencia {
        return Ok(());
    }
    for o in &objetivos {
        if o.politica.modo == Modo::Supervisado
            && o.tareas.iter().any(|t| t.estado == EstadoTarea::Ejecutando)
        {
            continue;
        }
        for i in 0..o.tareas.len() {
            if !o.lista(i) || !o.en_horario(ahora) {
                continue;
            }
            if !o.permite_intento(i) {
                let tarea_planificada = &o.tareas[i].entrada.id;
                db.cambiar(&o.id, "presupuesto_agotado", |o| {
                    if o.tareas[i].entrada.id != *tarea_planificada || !o.lista(i) {
                        return Err("El objetivo cambió antes de registrar el presupuesto".into());
                    }
                    o.tareas[i].estado = EstadoTarea::EsperandoHumano;
                    o.tareas[i].motivo =
                        "BLOQUEO: el presupuesto acumulado no cubre otro intento".into();
                    Ok(())
                })?;
                continue;
            }
            // VERIFIED candidates are not automatically applied to the next task's base.
            // Until explicit integration exists, never assume dependencies changed a repo.
            if !o.tareas[i].entrada.depende_de.is_empty() && o.tareas[i].base_integrada.is_none() {
                let tarea_planificada = &o.tareas[i].entrada.id;
                db.cambiar(&o.id, "integracion_pendiente", |o| {
                    if o.tareas[i].entrada.id != *tarea_planificada || !o.lista(i) || o.tareas[i].base_integrada.is_some() {
                        return Err("El objetivo cambió antes de registrar la integración pendiente".into());
                    }
                    o.tareas[i].estado = EstadoTarea::EsperandoHumano;
                    o.tareas[i].motivo = "BLOQUEO: confirme una base que ya incluya los candidatos de las dependencias".into();
                    Ok(())
                })?;
                continue;
            }
            let tarea = &o.tareas[i];
            let tarea_planificada = &tarea.entrada.id;
            let variante = &tarea.entrada.variantes[tarea.variante];
            if proyecto_manifest(&variante.manifiesto).is_ok_and(|p| proyectos_activos.contains(p))
            {
                continue;
            }
            match backend.preflight_objetivo(&variante.manifiesto, &variante.agente) {
                Ok(true) => {}
                Ok(false) => continue,
                Err(e) => {
                    db.cambiar(&o.id, "preflight_requiere_atencion", |o| {
                        if o.tareas[i].entrada.id != *tarea_planificada || !o.lista(i) {
                            return Err("El objetivo cambió durante la comprobación".into());
                        }
                        let tarea = &mut o.tareas[i];
                        tarea.estado = EstadoTarea::EsperandoHumano;
                        tarea.intento_aprobado = false;
                        tarea.motivo = format!("Requisito de ejecución pendiente: {e}. Autorice otro intento después de resolverlo.");
                        Ok(())
                    })?;
                    continue;
                }
            }
            let reserved = db.cambiar(&o.id, "intento_reservado", |o| {
                if o.tareas[i].entrada.id != *tarea_planificada
                    || !o.lista(i)
                    || !o.en_horario(ahora)
                    || !o.permite_intento(i)
                {
                    return Err("El objetivo cambió antes de reservar".into());
                }
                let reservadas = o.costo_intento(i);
                o.invocaciones_reservadas = o
                    .invocaciones_reservadas
                    .checked_add(reservadas)
                    .ok_or("Contador de invocaciones agotado")?;
                let t = &mut o.tareas[i];
                if t.intentos >= o.politica.intentos_totales
                    || t.intentos_agente >= o.politica.intentos_por_agente
                {
                    return Err("Límite de intentos".into());
                }
                t.intento_aprobado = false;
                t.arranque_reserva = crate::objetivo_reinicio::identidad_arranque();
                t.intentos += 1;
                t.intentos_agente += 1;
                let id = uuid::Uuid::new_v4().to_string();
                t.historial_misiones.push(id.clone());
                let agente = t.entrada.variantes[t.variante].agente.clone();
                // Objective S0 reserves one supervisor, one implementer and one auditor.
                let reservadas_por_proveedor = if reservadas == 3 {
                    [("claude".to_owned(), 2), (agente.clone(), 1)].into()
                } else {
                    Default::default()
                };
                t.uso_intentos.push(UsoIntento {
                    mision: id.clone(),
                    agente,
                    reservadas,
                    reservadas_por_proveedor,
                    uso_observado: None,
                });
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
            let traspaso = tarea.diagnostico.clone().and_then(|diagnostico| {
                let anterior = tarea.historial_misiones.iter().rev().nth(1)?;
                Some(Traspaso {
                    intento: tarea.intentos,
                    mision_anterior: uuid::Uuid::parse_str(anterior).ok()?,
                    diagnostico,
                })
            });
            match backend.despachar_objetivo(id, manifest, traspaso) {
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
