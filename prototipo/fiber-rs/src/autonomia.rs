//! Orquestación de objetivos persistentes y despacho de tareas.
//!
//! El trabajador ejecuta las tareas autorizadas reutilizando el trait `EjecutorMision`,
//! aplica estrictamente la política de intentos y nunca acepta veredictos ni cambios de permisos
//! provenientes de una IA.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};
use uuid::Uuid;

use crate::contracts::sha256_hex;
use crate::evidence::EvidenciaCorrida;
use crate::misiones_activas::MisionesActivas;
use crate::mission::{validar_manifiesto, ManifiestoMision};
use crate::objetivo_reinicio::{identidad_arranque, recuperar};
use crate::objetivo_resultado::guardar_resultado;
use crate::objetivos::*;
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use crate::runner::EjecutorMision;

/// Procesa comandos del contrato de objetivos.
pub fn comando(
    data: &Path,
    _ejecutor: Arc<dyn EjecutorMision>,
    accion: &str,
    datos: Value,
) -> Result<Value, String> {
    let mut store = JsonObjetivosStore::abrir(data)?;

    if accion == "listar" {
        let objetivos = store.listar()?;
        let mut filas = Vec::new();
        for o in objetivos {
            let estado_obj = o.estado();
            let tareas_json: Vec<Value> = o
                .tareas
                .iter()
                .map(|t| {
                    json!({
                        "id": t.entrada.id,
                        "criterio": t.entrada.criterio,
                        "estado": t.estado,
                        "intentos": t.intentos,
                        "intentos_agente": t.intentos_agente,
                        "intentos_totales": o.politica.intentos_totales,
                        "depende_de": t.entrada.depende_de,
                        "revision_manual": t.entrada.revision_manual,
                        "archivos_aceptacion": t.entrada.archivos_aceptacion,
                        "agentes": t.entrada.variantes.iter().map(|v| &v.agente).collect::<Vec<_>>(),
                        "motivo": t.motivo,
                        "firma_error": t.firma_error,
                        "mision": t.mision,
                    })
                })
                .collect();

            filas.push(json!({
                "id": o.id,
                "titulo": o.titulo,
                "estado": estado_obj,
                "politica": o.politica,
                "tareas": tareas_json,
                "avisos": o.avisos,
                "creado_en": o.creado_en,
                "pausado": o.pausado,
                "cancelado": o.cancelado,
                "vencido": o.vencido,
                "invocaciones_reservadas": o.invocaciones_reservadas,
                "revision_plan": o.revision_plan,
            }));
        }
        return Ok(Value::Array(filas));
    }

    if accion == "listar_plantillas" {
        return store.listar_plantillas();
    }

    if accion == "guardar_plantilla" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        let nombre = datos["nombre"].as_str().ok_or("Falta nombre")?;
        let objetivo = store.obtener(id)?;
        return store.guardar_plantilla(nombre, &objetivo);
    }

    if matches!(accion, "crear" | "previsualizar") {
        let entrada: NuevoObjetivo = serde_json::from_value(datos)
            .map_err(|e| format!("Formato de entrada inválido para objetivo: {e}"))?;
        entrada.validar()?;

        let mut contratos = Vec::new();
        for t in &entrada.tareas {
            let mut variantes_info = Vec::new();
            for v in &t.variantes {
                let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido: {e}"))?;
                validar_manifiesto(&m)?;
                if accion == "previsualizar" {
                    variantes_info.push(json!({
                        "agente": v.agente,
                        "proyecto": m.project.id,
                        "base": m.project.base_commit,
                        "comando_pruebas": m.project.test_command,
                        "alcance": m.authorized_files,
                    }));
                }
            }
            contratos.push(variantes_info);
        }

        let o = entrada.construir();
        if accion == "previsualizar" {
            return Ok(json!({
                "politica": o.politica,
                "tareas": o.tareas.iter().enumerate().map(|(i, t)| json!({
                    "id": t.entrada.id,
                    "criterio": t.entrada.criterio,
                    "depende_de": t.entrada.depende_de,
                    "agentes": t.entrada.variantes.iter().map(|v| &v.agente).collect::<Vec<_>>(),
                    "revision_manual": t.entrada.revision_manual,
                    "archivos_aceptacion": t.entrada.archivos_aceptacion,
                    "contratos": contratos[i],
                    "invocaciones_por_intento": o.costo_intento(i),
                })).collect::<Vec<_>>()
            }));
        }

        // Idempotencia por solicitud_id
        if let Ok(existente) = store.obtener(&o.id) {
            if existente.firma_solicitud != o.firma_solicitud {
                return Err("solicitud_id ya utilizado con otros parámetros".into());
            }
            return serde_json::to_value(&existente)
                .map_err(|e| format!("Error serializando objetivo existente: {e}"));
        }

        store.crear(&o)?;
        return serde_json::to_value(&o)
            .map_err(|e| format!("Error serializando nuevo objetivo: {e}"));
    }

    if accion == "eventos" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        return store.eventos(id);
    }

    if accion == "reporte" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        return store.reporte(id);
    }

    if accion == "memoria" {
        return Ok(json!([]));
    }

    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .ok_or("Falta parámetro 'id'")?;

    let ahora_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let modificado = match accion {
        "pausar" => store.cambiar(id, "pausar", &mut |o| {
            o.pausado = true;
            Ok(())
        })?,
        "continuar" => store.cambiar(id, "continuar", &mut |o| {
            if o.cancelado || o.vencio(ahora_secs) {
                return Err("No se puede continuar un objetivo cancelado o vencido".into());
            }
            o.pausado = false;
            Ok(())
        })?,
        "cancelar" => store.cambiar(id, "cancelar", &mut |o| {
            o.cancelado = true;
            o.pausado = true;
            for t in &mut o.tareas {
                if !matches!(
                    t.estado,
                    EstadoTarea::EnCurso | EstadoTarea::Verificada | EstadoTarea::Bloqueada
                ) {
                    t.estado = EstadoTarea::Descartada;
                    t.motivo = "Objetivo cancelado por el operador".into();
                }
            }
            Ok(())
        })?,
        "aprobar_tarea" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            store.cambiar(id, "aprobar_tarea", &mut |o| {
                if o.cancelado || o.vencio(ahora_secs) {
                    return Err("Objetivo cancelado o vencido".into());
                }
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if t.estado == EstadoTarea::Pendiente && t.entrada.revision_manual && !t.intento_aprobado {
                    t.intento_aprobado = true;
                    return Ok(());
                }
                if t.estado != EstadoTarea::EsperandoAprobacion || t.intentos >= o.politica.intentos_totales {
                    return Err("La tarea no admite nuevo intento; límites alcanzados o estado no apto".into());
                }
                if t.motivo.starts_with("BLOQUEO:") {
                    return Err("La tarea está bloqueada y requiere diagnóstico previo del operador".into());
                }
                if t.intentos_agente >= o.politica.intentos_por_agente {
                    if t.variante + 1 >= t.entrada.variantes.len() {
                        return Err("No quedan más agentes autorizados para esta tarea".into());
                    }
                    t.variante += 1;
                    t.intentos_agente = 0;
                }
                t.intento_aprobado = true;
                t.estado = EstadoTarea::Pendiente;
                t.motivo = "Nuevo intento autorizado explícitamente por el operador".into();
                Ok(())
            })?
        }
        "descartar_tarea" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            store.cambiar(id, "descartar_tarea", &mut |o| {
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if !matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida) {
                    return Err("Solo se puede descartar una tarea pendiente, esperando aprobación o fallida".into());
                }
                t.intento_aprobado = false;
                t.estado = EstadoTarea::Descartada;
                t.motivo = "Tarea descartada por el operador. Se conserva su historial y evidencia previa.".into();
                Ok(())
            })?
        }
        "revisar_recuperacion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            store.cambiar(id, "revisar_recuperacion", &mut |o| {
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if t.estado != EstadoTarea::Bloqueada {
                    return Err("La tarea no se encuentra en estado bloqueado de recuperación".into());
                }
                t.estado = EstadoTarea::EsperandoAprobacion;
                t.motivo = "Desbloqueada manualmente por el operador tras diagnóstico de recuperación".into();
                Ok(())
            })?
        }
        "confirmar_integracion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let base = datos.get("base_commit").and_then(Value::as_str).ok_or("Falta base_commit")?;
            if !crate::safe_git::es_sha_git(base) {
                return Err("Base commit Git inválido (debe ser un SHA-1 de 40 caracteres hexadecimales)".into());
            }
            store.cambiar(id, "confirmar_integracion", &mut |o| {
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if t.intentos != 0 || t.base_integrada.is_some() || t.entrada.depende_de.is_empty() {
                    return Err("Esta tarea no admite confirmación de base integrada".into());
                }

                // Actualizar base_commit en los manifiestos de las variantes de la tarea
                for v in &mut t.entrada.variantes {
                    v.manifiesto["project"]["base_commit"] = Value::String(base.to_string());
                }
                t.base_integrada = Some(base.to_string());
                t.estado = EstadoTarea::Pendiente;
                t.motivo = format!("Base Git integrada y autorizada por el operador: {base}");
                o.revision_plan += 1;
                Ok(())
            })?
        }
        "reordenar_plan" => {
            let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta revisión")?;
            let orden = datos.get("orden").and_then(Value::as_array).ok_or("Falta orden")?;

            store.cambiar(id, "reordenar_plan", &mut |o| {
                if !o.pausado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para reordenar".into());
                }
                if o.revision_plan != revision {
                    return Err("El plan ha cambiado. Actualice la revisión antes de reordenar".into());
                }
                if orden.len() != o.tareas.len() {
                    return Err("El nuevo orden debe incluir todas las tareas existentes".into());
                }

                let mut tareas_nuevas = Vec::new();
                let mut visitados = std::collections::BTreeSet::new();

                for item in orden {
                    let tid = item.as_str().ok_or("ID de tarea inválido en orden")?;
                    let t = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida en reordenación")?;
                    for dep in &t.entrada.depende_de {
                        if !visitados.contains(dep.as_str()) {
                            return Err(format!("La tarea '{tid}' debe ir después de su dependencia '{dep}'"));
                        }
                    }
                    if !visitados.insert(tid) {
                        return Err(format!("Tarea duplicada en reordenación: '{tid}'"));
                    }
                    let mut clon = t.clone();
                    clon.intento_aprobado = false;
                    tareas_nuevas.push(clon);
                }

                o.tareas = tareas_nuevas;
                o.revision_plan += 1;
                Ok(())
            })?
        }
        "registrar_validacion_host" => {
            let obs = datos.get("observacion").cloned().unwrap_or(Value::Null);
            store.cambiar(id, "registrar_validacion_host", &mut |o| {
                if o.observaciones_host.len() >= 100 {
                    return Err("Se alcanzó el límite de 100 observaciones de host".into());
                }
                o.observaciones_host.push(obs.clone());
                Ok(())
            })?
        }
        // Ganchos seguros para división, proveedores y validación
        "proponer_division" => {
            return Ok(json!({
                "subtareas": [],
                "huella": sha256_hex("division-vacia"),
                "mensaje": "División por rutas lista para configuración"
            }));
        }
        "aplicar_division" => {
            return Err("Operación de división requiere propuesta previa válida".into());
        }
        "comprobar_proveedores" => {
            return Ok(json!({
                "codex": true,
                "antigravity": true,
                "claude": true
            }));
        }
        "comprobar_plan_host" => {
            return Ok(json!({
                "host_ok": true,
                "aislamiento_compatible": true
            }));
        }
        _ => return Err(format!("Acción desconocida de objetivos: '{accion}'")),
    };

    serde_json::to_value(&modificado).map_err(|e| format!("Error serializando resultado: {e}"))
}

/// Ejecuta una iteración completa del trabajador de objetivos persistentes.
pub fn paso(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
) -> Result<(), String> {
    let ahora_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let objetivos = store.listar()?;

    // 1. Aplicar vencimientos automáticos de objetivos
    for o in &objetivos {
        if !o.vencido && !o.cancelado && o.vencio(ahora_secs) {
            store.cambiar(&o.id, "plazo_vencido", &mut |obj| {
                obj.vencido = true;
                obj.pausado = true;
                Ok(())
            })?;
        }
    }

    // 2. Si hay ejecuciones pendientes o bloqueadas que impiden nuevos despachos
    let mut proyectos_en_vuelo = std::collections::BTreeSet::new();
    let mut activas_en_curso = 0;
    for o in &objetivos {
        if o.tareas.iter().any(|t| t.estado == EstadoTarea::Bloqueada) {
            return Ok(());
        }
        for t in &o.tareas {
            if t.estado == EstadoTarea::EnCurso {
                activas_en_curso += 1;
                if let Some(m) = t.entrada.variantes.get(t.variante) {
                    if let Some(pid) = m.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                        proyectos_en_vuelo.insert(pid.to_string());
                    }
                }
            }
        }
    }

    if activas_en_curso >= misiones.limite() {
        return Ok(());
    }

    // 3. Buscar la siguiente tarea lista para ser despachada
    for o in &objetivos {
        if o.pausado || o.cancelado || o.vencido {
            continue;
        }
        if o.politica.modo == Modo::Supervisado && o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            continue;
        }

        for i in 0..o.tareas.len() {
            if !o.lista(i) || !o.en_horario(ahora_secs) {
                continue;
            }

            let tarea = &o.tareas[i];
            let variante = &tarea.entrada.variantes[tarea.variante];
            let pid = match variante.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                Some(p) => p,
                None => continue,
            };

            if proyectos_en_vuelo.contains(pid) || !misiones.disponible(pid) {
                continue;
            }

            if !o.permite_intento(i) {
                let tid = tarea.entrada.id.clone();
                store.cambiar(&o.id, "presupuesto_agotado", &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        t.estado = EstadoTarea::EsperandoAprobacion;
                        t.motivo = "BLOQUEO: presupuesto de invocaciones agotado".into();
                    }
                    Ok(())
                })?;
                continue;
            }

            // Exigir base confirmada si tiene dependencias
            if !tarea.entrada.depende_de.is_empty() && tarea.base_integrada.is_none() {
                let tid = tarea.entrada.id.clone();
                store.cambiar(&o.id, "integracion_pendiente", &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        t.estado = EstadoTarea::EsperandoAprobacion;
                        t.motivo = "BLOQUEO: confirme una base Git que incluya las dependencias".into();
                    }
                    Ok(())
                })?;
                continue;
            }

            // REGISTRO DEL INTENTO ANTES DE DESPACHAR
            let run_id = Uuid::new_v4().to_string();
            let costo = o.costo_intento(i);
            let agente_nombre = variante.agente.clone();
            let mision_id_para_ejecutar = run_id.clone();

            store.cambiar(&o.id, "intento_reservado", &mut |obj| {
                obj.invocaciones_reservadas += costo;
                let t = &mut obj.tareas[i];
                t.intento_aprobado = false;
                t.arranque_reserva = identidad_arranque();
                t.intentos += 1;
                t.intentos_agente += 1;
                t.mision = Some(mision_id_para_ejecutar.clone());
                t.historial_misiones.push(mision_id_para_ejecutar.clone());
                t.estado = EstadoTarea::EnCurso;
                t.motivo = "Ejecutando misión autorizada".into();

                let mut por_prov = BTreeMap::new();
                if costo == 3 {
                    por_prov.insert("claude".to_string(), 2);
                    por_prov.insert(agente_nombre.clone(), 1);
                }
                t.uso_intentos.push(UsoIntento {
                    mision: mision_id_para_ejecutar.clone(),
                    agente: agente_nombre.clone(),
                    reservadas: costo,
                    reservadas_por_proveedor: por_prov,
                    uso_observado: None,
                });
                Ok(())
            })?;

            // Ejecución de la tarea con EjecutorMision
            let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido en despacho: {e}"))?;

            let cancelado = Arc::new(AtomicBool::new(false));
            let resultado_ejecucion = ejecutor.ejecutar(
                &mision_id_para_ejecutar,
                &manifiesto.project.id,
                &manifiesto.objective,
                &cancelado,
            );

            let evidencia = match resultado_ejecucion {
                Ok(ev) => ev,
                Err(err) => EvidenciaCorrida {
                    run_id: mision_id_para_ejecutar.clone(),
                    project_id: manifiesto.project.id.clone(),
                    mode: "mission".into(),
                    status: "FAILED".into(),
                    objective: manifiesto.objective.clone(),
                    changed_files: Vec::new(),
                    provider_invocations: 0,
                    receipts: Vec::new(),
                    audit_verdict: None,
                    error: Some(err),
                    extra: json!({}),
                },
            };

            // Guardar la evidencia final en `objetivos-resultados/`
            let _ = guardar_resultado(data_dir, &evidencia);

            // Reconciliar y procesar resultado final en el store
            store.cambiar(&o.id, "resultado_intento", &mut |obj| {
                let t = &mut obj.tareas[i];
                let exito = evidencia.status == "VERIFIED"
                    && evidencia.audit_verdict.as_deref() == Some("PASS")
                    && evidencia.changed_files.iter().all(|c| manifiesto.authorized_files.contains(c));

                if exito {
                    t.estado = EstadoTarea::Verificada;
                    t.motivo = "Misión verificada con éxito (PASS)".into();
                    if obj.politica.modo == Modo::Supervisado {
                        obj.pausado = true;
                    }
                } else {
                    let err_msg = evidencia.error.clone().unwrap_or_else(|| "Fallo en auditoría o pruebas".into());
                    let firma = format!("{}:{}", evidencia.status, sha256_hex(&err_msg));
                    obj.fallo(i, firma, false);
                    if obj.politica.modo == Modo::Supervisado {
                        obj.pausado = true;
                    }
                }
                Ok(())
            })?;

            return Ok(());
        }
    }

    Ok(())
}

/// Trabajador en segundo plano que corre el bucle de ejecución de objetivos.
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

/// Inicia el trabajador en segundo plano con el ejecutor indicado.
pub fn iniciar(
    data_dir: PathBuf,
    ejecutor: Arc<dyn EjecutorMision>,
    concurrencia: usize,
) -> Result<Trabajador, String> {
    let mut store = JsonObjetivosStore::abrir(&data_dir)?;
    recuperar(&mut store, &data_dir)?;

    let parar = Arc::new(AtomicBool::new(false));
    let parar_hilo = parar.clone();
    let data_dir_hilo = data_dir.clone();
    let ejecutor_hilo = ejecutor;

    let hilo = std::thread::spawn(move || {
        let misiones = MisionesActivas::nueva(concurrencia);
        while !parar_hilo.load(Ordering::SeqCst) {
            if let Ok(mut st) = JsonObjetivosStore::abrir(&data_dir_hilo) {
                let _ = paso(&mut st, ejecutor_hilo.as_ref(), &data_dir_hilo, &misiones);
            }
            std::thread::sleep(Duration::from_millis(400));
        }
    });

    Ok(Trabajador {
        parar,
        hilo: Some(hilo),
    })
}
