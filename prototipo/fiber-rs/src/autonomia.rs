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
    // No necesita el almacén: se atiende antes de abrirlo para no esperar su bloqueo.
    if accion == "comprobar_proveedores" {
        let diag = crate::objetivo_proveedores::diagnosticar_proveedores(None);
        let git_confiable = crate::safe_git::comprobar_git_del_host().is_ok();
        let motivo_git = if !git_confiable {
            Some(crate::safe_git::motivo_git_no_confiable().to_string())
        } else {
            None
        };
        #[cfg(target_os = "macos")]
        let aislamiento = std::path::Path::new("/usr/bin/sandbox-exec").is_file();
        #[cfg(not(target_os = "macos"))]
        let aislamiento = false;
        let motivo_aislamiento = if !aislamiento {
            if cfg!(target_os = "macos") {
                Some("Falta el ejecutable sandbox-exec de macOS.".to_string())
            } else {
                Some("El aislamiento nativo requiere macOS sandbox-exec.".to_string())
            }
        } else {
            None
        };

        return Ok(json!({
            "codex": diag.codex.disponible,
            "antigravity": diag.antigravity.disponible,
            "claude": diag.claude.disponible,
            "aislamiento": aislamiento,
            "git_confiable": git_confiable,
            "sistema": std::env::consts::OS,
            "motivo_aislamiento": motivo_aislamiento,
            "motivo_git": motivo_git,
            "detalles": {
                "claude": diag.claude,
                "codex": diag.codex,
                "antigravity": diag.antigravity,
            }
        }));
    }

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
        let proyecto = datos.get("proyecto").and_then(Value::as_str).ok_or("Falta proyecto")?;
        let base = datos.get("base_commit").and_then(Value::as_str).ok_or("Falta base_commit")?;
        if !crate::safe_git::es_sha_git(base) {
            return Err("Base commit Git inválido".into());
        }

        let objetivos = store.listar()?;
        let mut casos = Vec::new();

        for o in objetivos.into_iter().rev() {
            for t in &o.tareas {
                if t.estado == EstadoTarea::Verificada {
                    if let Some(v) = t.entrada.variantes.get(t.variante) {
                        if let Some(pid) = v.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                            if pid == proyecto {
                                if let Some(mision_id) = &t.mision {
                                    casos.push(json!({
                                        "objetivo": o.titulo,
                                        "criterio": t.entrada.criterio,
                                        "mision": mision_id,
                                        "tarea": t.entrada.id,
                                        "base_commit": base,
                                    }));
                                }
                            }
                        }
                    }
                }
            }
        }
        return Ok(Value::Array(casos));
    }

    if accion == "comprobar_plan_host" {
        let git_confiable = crate::safe_git::comprobar_git_del_host().is_ok();
        #[cfg(target_os = "macos")]
        let aislamiento = std::path::Path::new("/usr/bin/sandbox-exec").is_file();
        #[cfg(not(target_os = "macos"))]
        let aislamiento = false;

        let mut sesiones = Vec::new();
        let mut espera = false;
        let mut obs_todas_aprobadas = true;
        let mut obs_faltantes: Vec<String> = Vec::new();

        if let Some(id) = datos.get("id").and_then(Value::as_str) {
            if let Ok(objetivo) = store.obtener(id) {
                let mut requeridos = std::collections::BTreeSet::from(["claude"]);
                for variante in objetivo.tareas.iter().flat_map(|t| &t.entrada.variantes) {
                    requeridos.insert(variante.agente.as_str());
                }
                for &agente in &requeridos {
                    let bin = crate::objetivo_proveedores::resolver_binario(agente, None);
                    let estado_ses = crate::objetivo_proveedores::sesion(agente, bin.as_deref());
                    sesiones.push(json!({
                        "proveedor": agente,
                        "estado": estado_ses,
                    }));
                }

                let proyectos: std::collections::BTreeSet<_> = objetivo
                    .tareas
                    .iter()
                    .flat_map(|t| &t.entrada.variantes)
                    .filter_map(|v| v.manifiesto.pointer("/project/id").and_then(Value::as_str))
                    .collect();

                let mut reg = crate::objetivo_validacion::RegistroValidacionHost::nuevo();
                for obs_val in &objetivo.observaciones_host {
                    if let Ok(obs) = serde_json::from_value::<crate::objetivo_validacion::ObservacionHost>(obs_val.clone()) {
                        let _ = reg.agregar(obs);
                    }
                }
                obs_todas_aprobadas = reg.todas_aprobadas();
                obs_faltantes = reg.faltantes().iter().map(|c| c.as_str().to_string()).collect();

                if let Ok(todos) = store.listar() {
                    for otro in todos {
                        if otro.id == objetivo.id { continue; }
                        for t in otro.tareas {
                            if t.estado == EstadoTarea::EnCurso {
                                if let Some(v) = t.entrada.variantes.get(t.variante) {
                                    if let Some(pid) = v.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                                        if proyectos.contains(pid) {
                                            espera = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        } else {
            for &agente in &["claude", "codex", "antigravity"] {
                let bin = crate::objetivo_proveedores::resolver_binario(agente, None);
                let estado_ses = crate::objetivo_proveedores::sesion(agente, bin.as_deref());
                sesiones.push(json!({
                    "proveedor": agente,
                    "estado": estado_ses,
                }));
            }
        }

        let host_ok = git_confiable && sesiones.iter().all(|s| {
            let est = s["estado"].as_str().unwrap_or("");
            est == crate::objetivo_proveedores::SESION_ACTIVA
                || est == crate::objetivo_proveedores::SIN_SESION
                || est == crate::objetivo_proveedores::NO_COMPROBABLE
        });

        return Ok(json!({
            "host_ok": host_ok,
            "aislamiento_compatible": aislamiento,
            "proveedores": sesiones,
            "espera_turno": espera,
            "observaciones_host": {
                "todas_aprobadas": obs_todas_aprobadas,
                "faltantes": obs_faltantes,
            },
            "sistema": std::env::consts::OS,
        }));
    }

    if accion == "proponer_division" {
        let id = datos
            .get("id")
            .and_then(Value::as_str)
            .ok_or("Falta parámetro 'id'")?;
        let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
        let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta parámetro 'revision'")?;
        let grupos = datos.get("grupos").and_then(Value::as_u64).map(|n| n as usize).unwrap_or(2);

        if !(2..=8).contains(&grupos) {
            return Err("Indique entre 2 y 8 grupos, incluido el cierre".into());
        }

        let o = store.obtener(id)?;
        let ahora_secs = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();

        if !o.pausado || o.cancelado || o.vencio(ahora_secs) || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            return Err("Pause el objetivo y cierre la ejecución actual antes de dividirlo".into());
        }
        if revision != o.revision_plan {
            return Err("El plan cambió. Actualice la revisión y vuelva a previsualizar".into());
        }

        let indice = o.tareas.iter().position(|t| t.entrada.id == tid)
            .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
        let origen = &o.tareas[indice];

        if origen.estado != EstadoTarea::Pendiente || origen.intentos != 0 || origen.base_integrada.is_some() || origen.division_aplicada {
            return Err("Solo se pueden dividir tareas pendientes, sin intentos ni base ya integrada".into());
        }
        if origen.entrada.variantes.iter().any(|v| {
            v.manifiesto.get("plantilla").and_then(Value::as_str).is_some()
                || v.manifiesto.get("template").and_then(Value::as_str).is_some()
        }) {
            return Err("Los manifiestos de plantilla se ejecutan como una sola tarea".into());
        }

        let manifiesto: ManifiestoMision = serde_json::from_value(origen.entrada.variantes[0].manifiesto.clone())
            .map_err(|e| format!("Manifiesto inválido en tarea '{tid}': {e}"))?;

        let rutas = crate::objetivo_division::extraer_rutas_escritura(&manifiesto);
        if rutas.is_empty() {
            return Err("El alcance de escritura no contiene archivos para dividir".into());
        }
        if grupos > rutas.len() {
            return Err("Cada grupo necesita al menos un archivo autorizado".into());
        }

        let propuesta = crate::objetivo_division::proponer_division(
            o.revision_plan as u32,
            tid,
            &manifiesto,
            &origen.entrada.depende_de,
            grupos,
        )?;

        let costo = o.costo_intento(indice);
        if let Some(max) = o.politica.max_invocaciones {
            let necesarias = costo.saturating_add(propuesta.invocaciones_minimas_adicionales);
            let restantes = max.saturating_sub(o.invocaciones_reservadas);
            if necesarias > restantes {
                return Err("El presupuesto restante no cubre un intento por subtarea más el cierre".into());
            }
        }

        return serde_json::to_value(&propuesta)
            .map_err(|e| format!("Error serializando propuesta de división: {e}"));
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
                if o.cancelado || o.vencio(ahora_secs) {
                    return Err("Objetivo cancelado o vencido".into());
                }
                let i = o
                    .tareas
                    .iter()
                    .position(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                let tarea = &o.tareas[i];
                if tarea.intentos != 0 || tarea.base_integrada.is_some() || tarea.entrada.depende_de.is_empty() {
                    return Err("Esta tarea no admite confirmación de base integrada".into());
                }
                if !matches!(tarea.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion) {
                    return Err("Solo se puede confirmar la base de una tarea pendiente o esperando aprobación".into());
                }

                let repo_opt = tarea.entrada.variantes.first()
                    .and_then(|v| v.manifiesto.pointer("/project/repo").and_then(Value::as_str));

                for dep_id in &tarea.entrada.depende_de {
                    let previa = o.tareas.iter().find(|t| &t.entrada.id == dep_id && t.estado == EstadoTarea::Verificada)
                        .ok_or_else(|| format!("Falta verificar la dependencia '{dep_id}'"))?;

                    if let Some(reversion) = &previa.candidato_reversion {
                        if let Some(repo_str) = repo_opt {
                            let repo_path = Path::new(repo_str);
                            if repo_path.is_dir() {
                                if let Ok(true) = crate::safe_git::es_ancestro(repo_path, &reversion.commit, base) {
                                    return Err("La nueva base incluye la reversión de una dependencia".into());
                                }
                            }
                        }
                    }
                }

                let t = &mut o.tareas[i];
                for v in &mut t.entrada.variantes {
                    v.manifiesto["project"]["base_commit"] = Value::String(base.to_string());
                }
                t.base_integrada = Some(base.to_string());
                t.estado = EstadoTarea::Pendiente;
                t.motivo = format!("Base Git integrada y autorizada por el operador: {base}");
                t.intento_aprobado = false;
                o.revision_plan += 1;
                Ok(())
            })?
        }
        "preparar_reversion" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let cand = datos.get("candidato").and_then(Value::as_str).ok_or("Falta parámetro 'candidato'")?;
            if !crate::safe_git::es_sha_git(cand) {
                return Err("Candidato Git inválido (debe ser un SHA-1 de 40 caracteres hexadecimales)".into());
            }

            store.cambiar(id, "preparar_reversion", &mut |o| {
                if !o.pausado || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso || t.estado == EstadoTarea::Bloqueada) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para preparar una reversión".into());
                }
                let t = o.tareas.iter_mut().find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
                if t.estado != EstadoTarea::Verificada {
                    return Err("La tarea debe estar verificada para preparar su reversión".into());
                }
                let mision_id = t.mision.as_deref().ok_or("Falta la misión verificada de la tarea")?;
                let v = t.entrada.variantes.get(t.variante).ok_or("Variante no disponible")?;
                let base = v.manifiesto.pointer("/project/base_commit").and_then(Value::as_str).ok_or("Falta base_commit en manifiesto")?;
                let repo_str = v.manifiesto.pointer("/project/repo").and_then(Value::as_str).ok_or("Falta repo en manifiesto")?;
                let repo_path = Path::new(repo_str);

                let rollback = crate::objetivo_reversion::preparar(repo_path, base, cand, mision_id)?;
                t.candidato_reversion = Some(rollback);
                t.motivo = format!("Reversión preparada con commit {cand}");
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
        "aplicar_division" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta parámetro 'revision'")?;
            let huella = datos.get("huella").and_then(Value::as_str).ok_or("Falta parámetro 'huella'")?;

            store.cambiar(id, "aplicar_division", &mut |o| {
                if !o.pausado || o.cancelado || o.vencio(ahora_secs) || o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
                    return Err("Pause el objetivo y asegúrese de que no haya ejecuciones en curso para aplicar la división".into());
                }
                if o.revision_plan != revision {
                    return Err("El plan ha cambiado. Actualice la revisión y vuelva a previsualizar".into());
                }

                let indice = o.tareas.iter().position(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
                let origen = &o.tareas[indice];

                if origen.estado != EstadoTarea::Pendiente || origen.intentos != 0 || origen.base_integrada.is_some() || origen.division_aplicada {
                    return Err("Solo se pueden dividir tareas pendientes, sin intentos ni base ya integrada".into());
                }
                if origen.entrada.variantes.iter().any(|v| {
                    v.manifiesto.get("plantilla").and_then(Value::as_str).is_some()
                        || v.manifiesto.get("template").and_then(Value::as_str).is_some()
                }) {
                    return Err("Los manifiestos de plantilla se ejecutan como una sola tarea".into());
                }

                let manifiesto: ManifiestoMision = serde_json::from_value(origen.entrada.variantes[0].manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido en tarea '{tid}': {e}"))?;

                let rutas = crate::objetivo_division::extraer_rutas_escritura(&manifiesto);
                let grupos = datos.get("grupos").and_then(Value::as_u64).map(|n| n as usize)
                    .or_else(|| datos.get("subtareas").and_then(Value::as_array).map(|a| a.len() + 1))
                    .unwrap_or(2);

                let propuesta = crate::objetivo_division::proponer_division(
                    o.revision_plan as u32,
                    tid,
                    &manifiesto,
                    &origen.entrada.depende_de,
                    grupos,
                )?;

                let res_aplicacion = crate::objetivo_division::aplicar_division(
                    o.revision_plan as u32,
                    &propuesta,
                    huella,
                    &rutas,
                )?;

                let ultima_sub_id = propuesta.subtareas.last().map(|s| s.id.clone()).ok_or("Sin subtareas")?;

                let mut nuevas_tareas = Vec::with_capacity(propuesta.subtareas.len());
                for st in &propuesta.subtareas {
                    let mut ent = origen.entrada.clone();
                    ent.id = st.id.clone();
                    ent.criterio = st.objetivo.clone();
                    ent.depende_de = st.depende_de.clone();
                    for v in &mut ent.variantes {
                        v.manifiesto["objective"] = json!(st.objetivo);
                        v.manifiesto["authorized_files"] = json!(st.archivos);
                        if let Some(asigns) = v.manifiesto.get_mut("assignments").and_then(Value::as_array_mut) {
                            for a in asigns {
                                a["write_scope"] = json!(st.archivos);
                            }
                        }
                        let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                            .map_err(|e| format!("Error en manifiesto de subtarea: {e}"))?;
                        validar_manifiesto(&m)?;
                    }
                    let mut t_nueva = Tarea::nueva(ent);
                    t_nueva.division_aplicada = true;
                    nuevas_tareas.push(t_nueva);
                }

                let cierre = &mut o.tareas[indice];
                cierre.entrada.depende_de = vec![ultima_sub_id];
                cierre.division_aplicada = true;
                cierre.motivo = res_aplicacion.cierre.motivo;

                o.tareas.splice(indice..indice, nuevas_tareas);
                o.revision_plan = res_aplicacion.nueva_revision_plan as u64;

                for t in &mut o.tareas {
                    t.intento_aprobado = false;
                }

                NuevoObjetivo {
                    solicitud_id: o.id.clone(),
                    titulo: o.titulo.clone(),
                    politica: o.politica.clone(),
                    tareas: o.tareas.iter().map(|t| t.entrada.clone()).collect(),
                }.validar()?;

                Ok(())
            })?
        }
        "registrar_validacion_host" => {
            let obs_val = datos.get("observacion").ok_or("Falta 'observacion'")?;
            let entrada: crate::objetivo_validacion::ObservacionInput = serde_json::from_value(obs_val.clone())
                .map_err(|e| format!("Formato de observación de host inválido: {e}"))?;
            let fecha_opt = obs_val.get("fecha").and_then(Value::as_str);
            let obs_host = match fecha_opt {
                Some(f) if !f.trim().is_empty() => entrada.registrar_con_fecha(f.to_string())?,
                _ => entrada.registrar()?,
            };
            let obs_json = serde_json::to_value(&obs_host).map_err(|e| e.to_string())?;

            store.cambiar(id, "registrar_validacion_host", &mut |o| {
                if o.observaciones_host.len() >= crate::objetivo_validacion::RegistroValidacionHost::LIMITE_MAXIMO {
                    return Err("Se alcanzó el límite de 100 observaciones de host".into());
                }
                o.observaciones_host.push(obs_json.clone());
                Ok(())
            })?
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
