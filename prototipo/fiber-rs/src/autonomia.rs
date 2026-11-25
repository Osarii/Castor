//! Orquestación de objetivos persistentes y despacho de tareas.
//!
//! El trabajador ejecuta las tareas autorizadas reutilizando el trait `EjecutorMision`,
//! aplica estrictamente la política de intentos y nunca acepta veredictos ni cambios de permisos
//! provenientes de una IA.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::SystemTime;

use serde_json::{json, Value};
use uuid::Uuid;

use crate::contracts::sha256_hex;
use crate::evidence::EvidenciaCorrida;
use crate::misiones_activas::MisionesActivas;
use crate::mission::{validar_manifiesto, ManifiestoMision};
use crate::objetivo_reinicio::identidad_arranque;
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

    // Integrar la rama de una fase tarda (merge y limpieza): se abre el almacén solo por operación,
    // para que las fases que siguen en curso puedan guardar su resultado mientras tanto.
    if accion == "confirmar_integracion" {
        let mut por_operacion = crate::objetivos_store::StorePorOperacion::nuevo(data.to_path_buf());
        let id = datos.get("id").and_then(Value::as_str);
        let tid = datos.get("tarea").and_then(Value::as_str);
        if let (Some(id), Some(tid)) = (id, tid) {
            if crate::fases_integracion::es_integracion_de_fase(&por_operacion, id, tid) {
                let o = crate::fases_integracion::integrar_fase(&mut por_operacion, data, id, tid)?;
                return serde_json::to_value(&o).map_err(|e| format!("Error serializando resultado: {e}"));
            }
        }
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
                        "prueba_aceptacion": t.entrada.prueba_aceptacion,
                        "agentes": t.entrada.variantes.iter().map(|v| &v.agente).collect::<Vec<_>>(),
                        "motivo": t.motivo,
                        "firma_error": t.firma_error,
                        "mision": t.mision,
                        "base_integrada": t.base_integrada,
                        "division_aplicada": t.division_aplicada,
                        "candidato_reversion": t.candidato_reversion,
                        "historial_misiones": t.historial_misiones,
                        "uso_intentos": t.uso_intentos,
                        "diagnostico": t.diagnostico,
                        "checkpoint": t.checkpoint,
                        "cuenta": t.cuenta,
                        "rama_fase": t.rama_fase, "commit_fase": t.commit_fase, "integrada_en": t.integrada_en,
                    })
                })
                .collect();

            filas.push(json!({
                "id": o.id,
                "titulo": o.titulo,
                "cuenta_codex": o.cuenta_codex,
                "cuenta_claude": o.cuenta_claude,
                "cuenta_agy": o.cuenta_agy,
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

    if matches!(accion, "estado_carpeta" | "preparar_carpeta") {
        let ruta = datos.get("ruta").and_then(Value::as_str).map(str::trim).filter(|r| !r.is_empty())
            .ok_or("Falta la carpeta del repositorio.")?;
        let ruta = Path::new(ruta);
        return if accion == "estado_carpeta" {
            Ok(crate::objetivo_carpeta::estado_carpeta(ruta))
        } else {
            crate::objetivo_carpeta::preparar_carpeta(ruta)
        };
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
        let mut datos = datos;
        crate::objetivo_completar::completar_objetivo(&mut datos)?;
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

        let mut o = entrada.construir();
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

        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or("No se pudo resolver el directorio de usuario para Codex")?;
        let cuentas = crate::cuentas_codex::AlmacenCuentas::nuevo(data, Path::new(&home));
        if o.cuenta_codex.is_none() { o.cuenta_codex = cuentas.elegida()?; }
        if let Some(id) = &o.cuenta_codex { cuentas.ruta(id)?; }
        if o.cuenta_claude.is_none() { o.cuenta_claude = crate::cuentas_agente::AlmacenCuentas::para(data, Path::new(&home), crate::cuentas_agente::Proveedor::Claude).elegida()?; }
        if let Some(id) = &o.cuenta_claude { crate::cuentas_agente::AlmacenCuentas::para(data, Path::new(&home), crate::cuentas_agente::Proveedor::Claude).ruta(id)?; }
        if o.cuenta_agy.is_none() { o.cuenta_agy = crate::cuentas_agente::AlmacenCuentas::para(data, Path::new(&home), crate::cuentas_agente::Proveedor::Agy).elegida()?; }
        if let Some(id) = &o.cuenta_agy { crate::cuentas_agente::AlmacenCuentas::para(data, Path::new(&home), crate::cuentas_agente::Proveedor::Agy).ruta(id)?; }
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
                let mut requeridos = std::collections::BTreeSet::new();
                for variante in objetivo.tareas.iter().flat_map(|t| &t.entrada.variantes) {
                    requeridos.insert(variante.agente.as_str());
                    for rol in ["supervisor", "auditor"] {
                        let agente = variante.manifiesto.get(rol).and_then(Value::as_str).unwrap_or("claude");
                        requeridos.insert(agente);
                    }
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

    if accion == "eliminar" {
        store.eliminar(id)?;
        return Ok(json!({ "id": id, "eliminado": true }));
    }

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
            o.fases_verificadas_corrida = 0;
            Ok(())
        })?,
        "recuperar_ultima" => {
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let o = store.obtener(id)?;
            let tarea = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
            if !matches!(tarea.estado, EstadoTarea::Parcial | EstadoTarea::Fallida) {
                return Err("recuperar_ultima solo admite tareas Parcial o Fallida".into());
            }
            let checkpoint = tarea.checkpoint.as_ref().ok_or("La tarea no tiene checkpoint recuperable")?;
            let manifiesto: ManifiestoMision = serde_json::from_value(tarea.entrada.variantes[tarea.variante].manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido: {e}"))?;
            let identidad = crate::autonomia::despacho::identidad_git_fase(Path::new(&manifiesto.project.repo))
                .map_err(|e| format!("No se pudo comprobar HEAD/rama; plan obsoleto: {e}"))?;
            if identidad.0 != checkpoint.base_commit {
                return Err(format!("Plan obsoleto: HEAD actual {} difiere de base_commit {}", identidad.0, checkpoint.base_commit));
            }
            if checkpoint.base_rama.as_deref().is_some_and(|rama| rama != identidad.1) {
                return Err(format!("Plan obsoleto: rama actual {} difiere de la rama del checkpoint", identidad.1));
            }
            uuid::Uuid::parse_str(&checkpoint.run_id).map_err(|_| "ID de corrida inválido en checkpoint")?;
            let resultados_dir = std::fs::canonicalize(data.join("objetivos-resultados")).map_err(|e| format!("No existe el almacén de resultados: {e}"))?;
            let resultado_path = std::fs::canonicalize(resultados_dir.join(format!("{}.json", checkpoint.run_id)))
                .map_err(|e| format!("No se pudo leer el resultado guardado: {e}"))?;
            if resultado_path.parent() != Some(resultados_dir.as_path()) { return Err("El resultado guardado está fuera del almacén".into()); }
            let bytes = std::fs::read(&resultado_path).map_err(|e| format!("No se pudo leer el resultado guardado: {e}"))?;
            let resultado: EvidenciaCorrida = serde_json::from_slice(&bytes)
                .map_err(|e| format!("Resultado guardado inválido: {e}"))?;
            if resultado.run_id != checkpoint.run_id || resultado.project_id != manifiesto.project.id || resultado.objective != manifiesto.objective {
                return Err("El resultado guardado no corresponde al checkpoint, proyecto y objetivo".into());
            }
            let mut fallos = Vec::new();
            if let Some(ruta) = resultado.changed_files.iter().find(|r| !crate::scope_audit::ruta_autorizada(r, &manifiesto.authorized_files)) {
                fallos.push(format!("alcance: archivo '{ruta}' fuera del alcance autorizado"));
            }
            if let Some(nombre) = tarea.entrada.prueba_aceptacion.as_deref() {
                let salida = resultado.extra.get("test_output").and_then(Value::as_str).unwrap_or_default();
                if !despacho::salida_prueba_exitosa(salida, nombre) {
                    fallos.push(format!("prueba_aceptacion: la prueba '{nombre}' no terminó con éxito o fue ignorada"));
                }
            }
            if resultado.status != "VERIFIED" || resultado.audit_verdict.as_deref() != Some("PASS") {
                fallos.push("evidencia: resultado no era VERIFIED con auditoría PASS".into());
            }
            let actuales = crate::safe_git::archivos_modificados(Path::new(&manifiesto.project.repo))?;
            if actuales.iter().any(|r| !checkpoint.archivos_tocados.contains(r))
                || checkpoint.archivos_tocados.iter().any(|r| !actuales.contains(r))
                || resultado.changed_files.iter().any(|r| !checkpoint.archivos_tocados.contains(r)) {
                fallos.push("diff: archivos modificados no coinciden con archivos_tocados del checkpoint".into());
            }
            if fallos.is_empty() {
                store.cambiar(id, "recuperar_ultima", &mut |obj| {
                    let t = obj.tareas.iter_mut().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
                    if !matches!(t.estado, EstadoTarea::Parcial | EstadoTarea::Fallida) { return Err("El estado de la tarea cambió durante recuperación".into()); }
                    t.estado = EstadoTarea::Verificada;
                    t.checkpoint = None;
                    t.motivo = "Entrega recuperada y verificada con compuertas deterministas".into();
                    Ok(())
                })?
            } else {
                store.cambiar_con_detalle(id, "recuperar_ultima", json!({"fallos": fallos}), &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        if t.estado == EstadoTarea::Fallida { t.estado = EstadoTarea::Parcial; }
                        t.motivo = fallos.join("; ");
                    }
                    Ok(())
                })?
            }
        }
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
            if datos.get("confirmado") != Some(&Value::Bool(true)) {
                return Err("Aprobar una tarea requiere confirmación explícita del operador".into());
            }
            let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
            let origen = datos.get("origen").and_then(Value::as_str)
                .map(str::trim).filter(|s| !s.is_empty() && s.chars().count() <= 80).unwrap_or("desconocido");
            let previo = store.obtener(id)?;
            if previo.tareas.iter().any(|t| t.entrada.id == tid && t.estado == EstadoTarea::Pendiente && t.intento_aprobado) {
                return serde_json::to_value(previo).map_err(|e| e.to_string());
            }
            store.cambiar_con_detalle(id, "aprobar_tarea", json!({ "origen": origen, "hora": crate::objetivos::tiempo_actual_rfc3339() }), &mut |o| {
                if o.cancelado || o.vencio(ahora_secs) {
                    return Err("Objetivo cancelado o vencido".into());
                }
                let t = o
                    .tareas
                    .iter_mut()
                    .find(|t| t.entrada.id == tid)
                    .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;

                if t.estado == EstadoTarea::EnCurso {
                    // Pulsar dos veces mientras corre no cambia nada.
                    return Ok(());
                }
                if t.estado == EstadoTarea::Pendiente && t.entrada.revision_manual {
                    // Autorizar y despachar son el mismo gesto: también reanuda el objetivo.
                    t.intento_aprobado = true;
                    o.pausado = false;
                    return Ok(());
                }
                if !matches!(t.estado, EstadoTarea::EsperandoAprobacion | EstadoTarea::Parcial)
                    || t.intentos >= o.politica.intentos_totales {
                    return Err("La tarea no admite nuevo intento; límites alcanzados o estado no apto".into());
                }
                if t.estado == EstadoTarea::Parcial {
                    t.reanudar()?;
                    t.intento_aprobado = true;
                    o.pausado = false;
                    return Ok(());
                }
                if t.motivo.starts_with("BLOQUEO:") {
                    return Err("La tarea está bloqueada y requiere diagnóstico previo del operador".into());
                }
                if t.intentos_agente >= o.politica.intentos_por_agente {
                    if t.variante >= o.politica.sustituciones || t.variante + 1 >= t.entrada.variantes.len() {
                        return Err("No quedan más agentes autorizados para esta tarea".into());
                    }
                    t.variante += 1;
                    t.intentos_agente = 0;
                }
                t.intento_aprobado = true;
                t.estado = EstadoTarea::Pendiente;
                t.motivo = "Nuevo intento autorizado explícitamente por el operador".into();
                o.pausado = false;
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

                if !matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida | EstadoTarea::Parcial) {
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

                for (j, pendiente) in o.tareas.iter_mut().enumerate() {
                    if pendiente.intentos == 0 && pendiente.entrada.depende_de.is_empty() || j == i {
                        for variante in &mut pendiente.entrada.variantes {
                            variante.manifiesto["project"]["base_commit"] = Value::String(base.to_string());
                        }
                    }
                    if j == i {
                        pendiente.base_integrada = Some(base.to_string());
                        pendiente.estado = EstadoTarea::Pendiente;
                        pendiente.motivo = format!("Base Git integrada y autorizada por el operador: {base}");
                        pendiente.intento_aprobado = false;
                    }
                }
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
                    cuenta_codex: o.cuenta_codex.clone(),
                    cuenta_claude: o.cuenta_claude.clone(),
                    cuenta_agy: o.cuenta_agy.clone(),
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

#[cfg(test)]
mod pruebas_aprobacion {
    use super::*;
    use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
    use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};

    #[test]
    fn aprobar_tarea_registra_origen_y_es_idempotente() {
        let dir = std::env::temp_dir().join(format!("aprobar-{}", Uuid::new_v4()));
        let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
        let politica = Politica { modo: Modo::Supervisado, ..Politica::default() };
        let objetivo = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: "objetivo-prueba".into(), titulo: "Prueba".into(), politica,
            tareas: vec![TareaInput { id: "t1".into(), criterio: "ok".into(), depende_de: vec![],
                variantes: vec![Variante { agente: "codex".into(), manifiesto: Value::Null }],
                revision_manual: true, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None }],
        }.construir();
        store.crear(&objetivo).unwrap();
        drop(store);
        let ejecutor: Arc<dyn EjecutorMision> = Arc::new(crate::runner::EjecutorFailClosed);
        let datos = json!({"id":"objetivo-prueba", "tarea":"t1", "confirmado":true, "origen":"boton:TarjetaAprobacion"});
        let sin_confirmar = json!({"id":"objetivo-prueba", "tarea":"t1"});
        assert!(comando(&dir, ejecutor.clone(), "aprobar_tarea", sin_confirmar).unwrap_err().contains("confirmación"));
        let lista = comando(&dir, ejecutor.clone(), "listar", Value::Null).unwrap();
        for campo in ["base_integrada", "division_aplicada", "candidato_reversion", "historial_misiones", "uso_intentos", "diagnostico"] {
            assert!(lista[0]["tareas"][0].get(campo).is_some(), "falta campo {campo}");
        }
        comando(&dir, ejecutor.clone(), "aprobar_tarea", datos.clone()).unwrap();
        comando(&dir, ejecutor, "aprobar_tarea", datos).unwrap();
        let store = JsonObjetivosStore::abrir(&dir).unwrap();
        let eventos = store.eventos("objetivo-prueba").unwrap();
        let aprobaciones: Vec<_> = eventos.as_array().unwrap().iter().filter(|e| e["tipo"] == "aprobar_tarea").collect();
        assert_eq!(aprobaciones.len(), 1);
        assert_eq!(aprobaciones[0]["documento"]["origen"], "boton:TarjetaAprobacion");
        assert!(aprobaciones[0]["documento"]["hora"].as_str().is_some());
        drop(store);
        let _ = std::fs::remove_dir_all(dir);
    }
}

mod concurrente;
mod despacho;
mod intento;
pub use despacho::{paso, paso_objetivo};

mod trabajador;
pub use trabajador::{iniciar, Trabajador};
