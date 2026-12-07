//! Comandos de consulta y diagnóstico del contrato de objetivos.
use std::collections::BTreeSet;

use super::*;

pub(super) fn comprobar_proveedores() -> Result<Value, String> {
    let diag = crate::objetivo_proveedores::diagnosticar_proveedores(None);
    let git_confiable = crate::safe_git::comprobar_git_del_host().is_ok();
    let motivo_git = if !git_confiable {
        Some(crate::safe_git::motivo_git_no_confiable().to_string())
    } else {
        None
    };
    let (aislamiento, motivo_aislamiento) = crate::isolation::aislamiento_disponible();

    Ok(json!({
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
    }))
}

pub(super) fn carpeta(accion: &str, datos: &Value) -> Result<Value, String> {
    let ruta = datos
        .get("ruta")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|r| !r.is_empty())
        .ok_or("Falta la carpeta del repositorio.")?;
    let ruta = Path::new(ruta);
    if accion == "estado_carpeta" {
        Ok(crate::objetivo_carpeta::estado_carpeta(ruta))
    } else {
        crate::objetivo_carpeta::preparar_carpeta(ruta)
    }
}

pub(super) fn listar(data: &Path, accion: &str, datos: &Value) -> Result<Value, String> {
    let version = if accion == "listar_si_cambio" {
        let version = JsonObjetivosStore::version_solo_lectura(data)?;
        if datos["version"].as_str() == Some(&version) {
            return Ok(json!({ "version": version, "objetivos": null }));
        }
        Some(version)
    } else {
        None
    };
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let filas: Vec<Value> = objetivos.into_iter().map(serializar_objetivo).collect();
    Ok(match version {
        Some(version) => json!({ "version": version, "objetivos": filas }),
        None => Value::Array(filas),
    })
}

fn serializar_objetivo(o: Objetivo) -> Value {
    let estado_obj = o.estado();
    let tareas_json: Vec<Value> = o.tareas.iter().map(|t| serializar_tarea(&o, t)).collect();
    json!({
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
    })
}

fn serializar_tarea(o: &Objetivo, t: &Tarea) -> Value {
    let plan = t
        .entrada
        .variantes
        .get(t.variante)
        .and_then(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase"));
    json!({
        "id": t.entrada.id,
        "criterio": t.entrada.criterio,
        "plan_fase": plan,
        "objetivo_agente": (o.tareas.len() == 1).then(|| crate::objetivo_texto::componer(&o.titulo, &t.entrada.criterio)),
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
        "variantes": t.entrada.variantes,
        "rama_fase": t.rama_fase,
        "commit_fase": t.commit_fase,
        "integrada_en": t.integrada_en,
    })
}

pub(super) fn eventos(data: &Path, datos: &Value) -> Result<Value, String> {
    let id = datos["id"].as_str().ok_or("Falta id")?;
    JsonObjetivosStore::eventos_solo_lectura(data, id)
}

pub(super) fn reporte(data: &Path, datos: &Value) -> Result<Value, String> {
    let id = datos["id"].as_str().ok_or("Falta id")?;
    JsonObjetivosStore::reporte_solo_lectura(data, id)
}

pub(super) fn memoria(store: &JsonObjetivosStore, datos: &Value) -> Result<Value, String> {
    let proyecto = datos.get("proyecto").and_then(Value::as_str).ok_or("Falta proyecto")?;
    let base = datos.get("base_commit").and_then(Value::as_str).ok_or("Falta base_commit")?;
    if !crate::safe_git::es_sha_git(base) {
        return Err("Base commit Git inválido".into());
    }

    let objetivos = store.listar()?;
    let mut casos = Vec::new();
    for o in objetivos.into_iter().rev() {
        for t in &o.tareas {
            if let Some(caso) = caso_memoria(&o.titulo, t, proyecto, base) {
                casos.push(caso);
            }
        }
    }
    Ok(Value::Array(casos))
}

fn caso_memoria(titulo: &str, t: &Tarea, proyecto: &str, base: &str) -> Option<Value> {
    if t.estado != EstadoTarea::Verificada {
        return None;
    }
    let variante = t.entrada.variantes.get(t.variante)?;
    let pid = variante.manifiesto.pointer("/project/id").and_then(Value::as_str)?;
    if pid != proyecto {
        return None;
    }
    let mision_id = t.mision.as_deref()?;
    Some(json!({
        "objetivo": titulo,
        "criterio": t.entrada.criterio,
        "mision": mision_id,
        "tarea": t.entrada.id,
        "base_commit": base,
    }))
}

pub(super) fn comprobar_plan_host(store: &JsonObjetivosStore, datos: &Value) -> Result<Value, String> {
    let git_confiable = crate::safe_git::comprobar_git_del_host().is_ok();
    let (aislamiento, _) = crate::isolation::aislamiento_disponible();

    let mut sesiones = Vec::new();
    let mut espera = false;
    let mut obs_todas_aprobadas = true;
    let mut obs_faltantes: Vec<String> = Vec::new();

    if let Some(id) = datos.get("id").and_then(Value::as_str) {
        if let Ok(objetivo) = store.obtener(id) {
            sesiones = sesiones_de_proveedores(proveedores_requeridos(&objetivo));
            (obs_todas_aprobadas, obs_faltantes) = evaluar_observaciones_host(&objetivo);
            espera = hay_espera_de_turno(store, &objetivo);
        }
    } else {
        sesiones = sesiones_de_proveedores(["claude", "codex", "antigravity"]);
    }

    let host_ok = git_confiable && sesiones_compatibles(&sesiones);

    Ok(json!({
        "host_ok": host_ok,
        "aislamiento_compatible": aislamiento,
        "proveedores": sesiones,
        "espera_turno": espera,
        "observaciones_host": {
            "todas_aprobadas": obs_todas_aprobadas,
            "faltantes": obs_faltantes,
        },
        "sistema": std::env::consts::OS,
    }))
}

fn proveedores_requeridos(objetivo: &Objetivo) -> BTreeSet<&str> {
    let mut requeridos = BTreeSet::new();
    for variante in objetivo.tareas.iter().flat_map(|t| &t.entrada.variantes) {
        requeridos.insert(variante.agente.as_str());
        for rol in ["supervisor", "auditor"] {
            let agente = variante.manifiesto.get(rol).and_then(Value::as_str).unwrap_or("claude");
            requeridos.insert(agente);
        }
    }
    requeridos
}

fn sesiones_de_proveedores<'a>(agentes: impl IntoIterator<Item = &'a str>) -> Vec<Value> {
    agentes
        .into_iter()
        .map(|agente| {
            let bin = crate::objetivo_proveedores::resolver_binario(agente, None);
            let estado_ses = crate::objetivo_proveedores::sesion(agente, bin.as_deref());
            json!({
                "proveedor": agente,
                "estado": estado_ses,
            })
        })
        .collect()
}

fn evaluar_observaciones_host(objetivo: &Objetivo) -> (bool, Vec<String>) {
    let mut reg = crate::objetivo_validacion::RegistroValidacionHost::nuevo();
    for obs_val in &objetivo.observaciones_host {
        if let Ok(obs) = serde_json::from_value::<crate::objetivo_validacion::ObservacionHost>(obs_val.clone()) {
            let _ = reg.agregar(obs);
        }
    }
    let faltantes = reg.faltantes().iter().map(|c| c.as_str().to_string()).collect();
    (reg.todas_aprobadas(), faltantes)
}

fn hay_espera_de_turno(store: &JsonObjetivosStore, objetivo: &Objetivo) -> bool {
    let proyectos: BTreeSet<&str> = objetivo
        .tareas
        .iter()
        .flat_map(|t| &t.entrada.variantes)
        .filter_map(|v| v.manifiesto.pointer("/project/id").and_then(Value::as_str))
        .collect();
    let Ok(todos) = store.listar() else {
        return false;
    };
    todos
        .iter()
        .filter(|otro| otro.id != objetivo.id)
        .flat_map(|otro| &otro.tareas)
        .filter(|t| t.estado == EstadoTarea::EnCurso)
        .filter_map(|t| t.entrada.variantes.get(t.variante))
        .filter_map(|v| v.manifiesto.pointer("/project/id").and_then(Value::as_str))
        .any(|pid| proyectos.contains(pid))
}

fn sesiones_compatibles(sesiones: &[Value]) -> bool {
    sesiones.iter().all(|s| {
        let est = s["estado"].as_str().unwrap_or("");
        est == crate::objetivo_proveedores::SESION_ACTIVA
            || est == crate::objetivo_proveedores::SIN_SESION
            || est == crate::objetivo_proveedores::NO_COMPROBABLE
    })
}
