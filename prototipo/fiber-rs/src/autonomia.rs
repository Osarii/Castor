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
        let (aislamiento, motivo_aislamiento) = crate::isolation::aislamiento_disponible();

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

    if let Some(resultado) = crate::fases_integracion::comando_de_fase(data, accion, &datos) {
        return resultado;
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

    if accion == "listar" || accion == "listar_si_cambio" {
        let ids_tablero = datos["tablero"].as_array().filter(|_| accion == "listar_si_cambio");
        let version = if accion == "listar_si_cambio" {
            let version = JsonObjetivosStore::version_solo_lectura(data)?;
            if datos["version"].as_str() == Some(&version) {
                let mut salida = json!({ "version": version, "objetivos": null });
                if let Some(ids) = ids_tablero {
                    salida["tablero"] = if ids.is_empty() {
                        json!([])
                    } else {
                        let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
                        json!(crate::tablero_proyecto::leer(data, &objetivos, ids))
                    };
                }
                return Ok(salida);
            }
            Some(version)
        } else { None };
        let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
        let tablero = ids_tablero.map(|ids| json!(crate::tablero_proyecto::leer(data, &objetivos, ids)));
        let mut filas = Vec::new();
        for o in objetivos {
            let estado_obj = o.estado();
            let tareas_json: Vec<Value> = o
                .tareas
                .iter()
                .map(|t| {
                    let plan = t.entrada.variantes.get(t.variante)
                        .and_then(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase"));
                    json!({
                        "id": t.entrada.id,
                        "criterio": t.entrada.criterio,
                        "plan_fase": plan,
                        "objetivo_agente": (o.tareas.len() == 1).then(|| crate::objetivo_texto::componer(&o.titulo, &t.entrada.criterio)),
                        "estado": t.estado,
                        "intentos": t.intentos,
                        "intentos_agente": t.intentos_agente,
                        "intento_concedido": t.intento_concedido,
                        "variante": t.variante,
                        "intentos_totales": o.politica.intentos_totales,
                        "depende_de": t.entrada.depende_de,
                        "revision_manual": t.entrada.revision_manual && !o.ejecucion_automatica(),
                        "archivos_aceptacion": t.entrada.archivos_aceptacion,
                        "prueba_aceptacion": t.entrada.prueba_aceptacion,
                        "agentes": t.entrada.variantes.iter().map(|v| &v.agente).collect::<Vec<_>>(),
                        "motivo": t.motivo,
                        "destrabador": t.destrabador,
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
                        "variantes": t.entrada.variantes,
                        "rama_fase": t.rama_fase, "commit_fase": t.commit_fase, "integrada_en": t.integrada_en,
                        "rama_integracion": t.rama_integracion,
                        "espera_cuota": t.espera_cuota,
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
                "mensajes": o.mensajes,
                "creado_en": o.creado_en,
                "pausado": o.pausado,
                "cancelado": o.cancelado,
                "vencido": o.vencido,
                "invocaciones_reservadas": o.invocaciones_reservadas,
                "revision_plan": o.revision_plan,
            }));
        }
        return Ok(match version {
            Some(version) => {
                let mut salida = json!({ "version": version, "objetivos": filas });
                if let Some(tablero) = tablero { salida["tablero"] = tablero; }
                salida
            }
            None => Value::Array(filas),
        });
    }

    if accion == "listar_plantillas" {
        return JsonObjetivosStore::listar_plantillas_solo_lectura(data);
    }

    if accion == "eventos" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        return JsonObjetivosStore::eventos_solo_lectura(data, id);
    }

    if accion == "historial" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        return JsonObjetivosStore::historial_solo_lectura(data, id);
    }

    if accion == "reporte" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        return JsonObjetivosStore::reporte_solo_lectura(data, id);
    }

    if accion == "volver_a_auditar" {
        return reauditoria::comando(data, &datos);
    }

    let mut store = JsonObjetivosStore::abrir_escritura(data)?;

    if accion == "guardar_plantilla" {
        let id = datos["id"].as_str().ok_or("Falta id")?;
        let nombre = datos["nombre"].as_str().ok_or("Falta nombre")?;
        let objetivo = store.obtener(id)?;
        return store.guardar_plantilla(nombre, &objetivo);
    }

    if matches!(accion, "crear" | "previsualizar") {
        let mut datos = datos;
        crate::objetivo_completar::completar_objetivo(&mut datos)?;
        let confirmado = datos.get("permisos_confirmados") == Some(&Value::Bool(true));
        let mut entrada: NuevoObjetivo = serde_json::from_value(datos)
            .map_err(|e| format!("Formato de entrada inválido para objetivo: {e}"))?;
        crate::permisos::aplicar(&mut entrada, confirmado)?;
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

        crate::objetivo_texto::completar(&mut o)?;
        let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))
            .ok_or("No se pudo resolver el directorio de usuario para Codex")?;
        let cuentas = crate::cuentas_agente::AlmacenCuentas::nuevo(data, Path::new(&home));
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
        let (aislamiento, _) = crate::isolation::aislamiento_disponible();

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

        let primera_variante = origen
            .entrada
            .variantes
            .first()
            .ok_or_else(|| format!("La tarea '{tid}' no tiene variantes disponibles"))?;
        let manifiesto: ManifiestoMision = serde_json::from_value(primera_variante.manifiesto.clone())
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

    mutaciones::ejecutar(data, store, accion, datos)
}

mod mutaciones;
pub(crate) use mutaciones::limpiar_fase_descartada;

#[cfg(test)]
#[path = "autonomia/pruebas_aprobacion.rs"]
mod pruebas_aprobacion;

mod concurrente;
mod despacho;
pub(crate) mod intento;
mod reauditoria;
pub use despacho::{paso, paso_objetivo, usa_copias_de_fase};

mod trabajador;
pub use trabajador::{iniciar, Trabajador};


pub(crate) fn reauditar_destrabador(data: &Path, id: &str, tid: &str) -> Result<Value, String> {
    reauditoria::comando(data, &json!({"id": id, "tarea": tid, "confirmado": true}))
}
