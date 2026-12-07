//! Comandos de creación, previsualización, plantillas y propuesta de división de objetivos.
use super::*;

pub(super) fn guardar_plantilla(store: &mut JsonObjetivosStore, datos: &Value) -> Result<Value, String> {
    let id = datos["id"].as_str().ok_or("Falta id")?;
    let nombre = datos["nombre"].as_str().ok_or("Falta nombre")?;
    let objetivo = store.obtener(id)?;
    store.guardar_plantilla(nombre, &objetivo)
}

pub(super) fn crear_o_previsualizar(
    data: &Path,
    store: &mut JsonObjetivosStore,
    accion: &str,
    mut datos: Value,
) -> Result<Value, String> {
    crate::objetivo_completar::completar_objetivo(&mut datos)?;
    let confirmado = datos.get("permisos_confirmados") == Some(&Value::Bool(true));
    let mut entrada: NuevoObjetivo = serde_json::from_value(datos)
        .map_err(|e| format!("Formato de entrada inválido para objetivo: {e}"))?;
    crate::permisos::aplicar(&mut entrada, confirmado)?;
    entrada.validar()?;

    let contratos = validar_contratos(&entrada, accion == "previsualizar")?;
    let mut o = entrada.construir();
    if accion == "previsualizar" {
        return Ok(respuesta_previsualizacion(&o, &contratos));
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
    resolver_cuentas(data, &mut o)?;
    store.crear(&o)?;
    serde_json::to_value(&o).map_err(|e| format!("Error serializando nuevo objetivo: {e}"))
}

fn validar_contratos(entrada: &NuevoObjetivo, previsualizar: bool) -> Result<Vec<Vec<Value>>, String> {
    let mut contratos = Vec::new();
    for t in &entrada.tareas {
        let mut variantes_info = Vec::new();
        for v in &t.variantes {
            let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido: {e}"))?;
            validar_manifiesto(&m)?;
            if previsualizar {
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
    Ok(contratos)
}

fn respuesta_previsualizacion(o: &Objetivo, contratos: &[Vec<Value>]) -> Value {
    json!({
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
    })
}

fn resolver_cuentas(data: &Path, o: &mut Objetivo) -> Result<(), String> {
    use crate::cuentas_agente::{AlmacenCuentas, Proveedor};

    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .ok_or("No se pudo resolver el directorio de usuario para Codex")?;
    let home_path = Path::new(&home);
    resolver_cuenta_proveedor(&AlmacenCuentas::nuevo(data, home_path), &mut o.cuenta_codex)?;
    resolver_cuenta_proveedor(
        &AlmacenCuentas::para(data, home_path, Proveedor::Claude),
        &mut o.cuenta_claude,
    )?;
    resolver_cuenta_proveedor(
        &AlmacenCuentas::para(data, home_path, Proveedor::Agy),
        &mut o.cuenta_agy,
    )?;
    Ok(())
}

fn resolver_cuenta_proveedor(
    almacen: &crate::cuentas_agente::AlmacenCuentas,
    cuenta: &mut Option<String>,
) -> Result<(), String> {
    if cuenta.is_none() {
        *cuenta = almacen.elegida()?;
    }
    if let Some(id) = cuenta.as_deref() {
        almacen.ruta(id)?;
    }
    Ok(())
}

pub(super) fn proponer_division(store: &JsonObjetivosStore, datos: &Value) -> Result<Value, String> {
    let id = datos.get("id").and_then(Value::as_str).ok_or("Falta parámetro 'id'")?;
    let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
    let revision = datos.get("revision").and_then(Value::as_u64).ok_or("Falta parámetro 'revision'")?;
    let grupos = datos.get("grupos").and_then(Value::as_u64).map(|n| n as usize).unwrap_or(2);

    if !(2..=8).contains(&grupos) {
        return Err("Indique entre 2 y 8 grupos, incluido el cierre".into());
    }

    let o = store.obtener(id)?;
    let (indice, origen) = validar_tarea_divisible(&o, tid, revision)?;
    let manifiesto = extraer_manifiesto_divisible(origen, tid, grupos)?;

    let propuesta = crate::objetivo_division::proponer_division(
        o.revision_plan as u32,
        tid,
        &manifiesto,
        &origen.entrada.depende_de,
        grupos,
    )?;

    validar_presupuesto_division(&o, indice, propuesta.invocaciones_minimas_adicionales)?;

    serde_json::to_value(&propuesta)
        .map_err(|e| format!("Error serializando propuesta de división: {e}"))
}

fn validar_tarea_divisible<'a>(
    o: &'a Objetivo,
    tid: &str,
    revision: u64,
) -> Result<(usize, &'a Tarea), String> {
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

    let indice = o
        .tareas
        .iter()
        .position(|t| t.entrada.id == tid)
        .ok_or_else(|| format!("Tarea '{tid}' desconocida"))?;
    let origen = &o.tareas[indice];

    if origen.estado != EstadoTarea::Pendiente
        || origen.intentos != 0
        || origen.base_integrada.is_some()
        || origen.division_aplicada
    {
        return Err("Solo se pueden dividir tareas pendientes, sin intentos ni base ya integrada".into());
    }
    if origen.entrada.variantes.iter().any(|v| {
        v.manifiesto.get("plantilla").and_then(Value::as_str).is_some()
            || v.manifiesto.get("template").and_then(Value::as_str).is_some()
    }) {
        return Err("Los manifiestos de plantilla se ejecutan como una sola tarea".into());
    }

    Ok((indice, origen))
}

fn extraer_manifiesto_divisible(
    origen: &Tarea,
    tid: &str,
    grupos: usize,
) -> Result<ManifiestoMision, String> {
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
    Ok(manifiesto)
}

fn validar_presupuesto_division(o: &Objetivo, indice: usize, adicionales: u64) -> Result<(), String> {
    let costo = o.costo_intento(indice);
    if let Some(max) = o.politica.max_invocaciones {
        let necesarias = costo.saturating_add(adicionales);
        let restantes = max.saturating_sub(o.invocaciones_reservadas);
        if necesarias > restantes {
            return Err("El presupuesto restante no cubre un intento por subtarea más el cierre".into());
        }
    }
    Ok(())
}
