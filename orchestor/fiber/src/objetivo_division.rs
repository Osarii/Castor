use crate::{
    backend::FiberBackend,
    objetivos::{archivos_escritura, EstadoTarea, NuevoObjetivo, Objetivo, Tarea, TareaInput},
};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;

#[derive(Serialize)]
pub(crate) struct Division {
    pub revision: u32,
    pub tarea: String,
    pub subtareas: Vec<Parte>,
    pub archivos_para_el_cierre: Vec<String>,
    pub invocaciones_minimas_adicionales: u64,
    pub orden_archivos: Vec<String>,
    pub huella: String,
    #[serde(skip)]
    indice: usize,
    #[serde(skip)]
    entradas: Vec<TareaInput>,
}

#[derive(Serialize)]
pub(crate) struct Parte {
    id: String,
    archivos: Vec<String>,
    depende_de: Vec<String>,
}

pub(crate) fn proponer(
    objetivo: &Objetivo,
    backend: &dyn FiberBackend,
    datos: &Value,
) -> Result<Division, String> {
    if !objetivo.pausado
        || objetivo.cancelado
        || objetivo.vencio(chrono::Utc::now())
        || objetivo.tareas.iter().any(|t| {
            matches!(
                t.estado,
                EstadoTarea::Preparando
                    | EstadoTarea::Ejecutando
                    | EstadoTarea::BloqueadaRecuperacion
            )
        })
    {
        return Err("Pause el objetivo y cierre la ejecución actual antes de dividirlo".into());
    }
    let revision = datos["revision"]
        .as_u64()
        .ok_or("Falta revisión del plan")?;
    if revision != u64::from(objetivo.revision_plan) {
        return Err("El plan cambió. Actualice la revisión y vuelva a previsualizar".into());
    }
    let id = datos["tarea"].as_str().ok_or("Falta tarea")?;
    let indice = objetivo
        .tareas
        .iter()
        .position(|t| t.entrada.id == id)
        .ok_or("Tarea desconocida")?;
    let origen = &objetivo.tareas[indice];
    if origen.estado != EstadoTarea::Pendiente
        || origen.intentos != 0
        || origen.base_integrada.is_some()
        || origen.division_aplicada
    {
        return Err(
            "Solo se pueden dividir tareas pendientes, sin intentos ni base ya integrada".into(),
        );
    }
    if origen
        .entrada
        .variantes
        .iter()
        .any(|v| v.manifiesto.get("template").is_some())
    {
        return Err("Los manifiestos de plantilla se ejecutan como una sola tarea".into());
    }

    let grupos = datos["grupos"]
        .as_u64()
        .filter(|n| (2..=8).contains(n))
        .ok_or("Indique entre 2 y 8 grupos, incluido el cierre")? as usize;
    let mut archivos: Vec<_> = archivos_escritura(&origen.entrada.variantes[0].manifiesto)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(str::to_owned)
        .collect();
    if grupos > archivos.len() {
        return Err("Cada grupo necesita al menos un archivo autorizado".into());
    }
    if datos["semantica"].as_bool() == Some(true) {
        if archivos.len() > 20 {
            return Err("La división semántica admite hasta 20 archivos. Use la división por ruta para un alcance mayor".into());
        }
        if let Some(orden) = datos.get("orden_archivos").and_then(Value::as_array) {
            let orden: Vec<_> = orden
                .iter()
                .map(|ruta| ruta.as_str().ok_or("Archivo inválido"))
                .collect::<Result<_, _>>()?;
            if orden.len() != archivos.len()
                || orden.iter().copied().collect::<BTreeSet<_>>()
                    != archivos.iter().map(String::as_str).collect()
            {
                return Err("El orden debe conservar exactamente los archivos autorizados".into());
            }
            archivos = orden.into_iter().map(str::to_owned).collect();
        } else {
            let consulta: String = origen.entrada.criterio.chars().take(2000).collect();
            let orden = backend
                .agrupar_alcance(&consulta, &archivos)
                .map_err(|e| e.to_string())?;
            if orden.len() != archivos.len()
                || !orden
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .eq(0..archivos.len())
            {
                return Err("Castor Search devolvió un orden de archivos inválido".into());
            }
            archivos = orden.into_iter().map(|i| archivos[i].clone()).collect();
        }
    }
    let orden_archivos = archivos.clone();
    // Lexical ordering keeps paths from each directory together whenever possible.
    let por_grupo = archivos.len() / grupos;
    let extras = archivos.len() % grupos;
    let mut entradas = Vec::with_capacity(grupos - 1);
    let mut subtareas = Vec::with_capacity(grupos - 1);
    let mut depende_de = origen.entrada.depende_de.clone();

    for n in 0..grupos - 1 {
        let parte: Vec<_> = archivos
            .drain(..por_grupo + usize::from(n < extras))
            .collect();
        let mut entrada = origen.entrada.clone();
        let prefijo = id.chars().take(55).collect::<String>();
        entrada.id = format!("{prefijo}-r{}-p{}", objetivo.revision_plan, n + 1);
        entrada.depende_de = depende_de.clone();
        entrada.criterio = "Implementar la parte del objetivo en el alcance indicado y superar las pruebas y auditoría S0".into();
        for variante in &mut entrada.variantes {
            let manifiesto = &mut variante.manifiesto;
            let objetivo_original = manifiesto["objective"]
                .as_str()
                .ok_or("El manifiesto no define un objetivo")?;
            let contexto: String = objetivo_original.chars().take(900).collect();
            manifiesto["objective"] = json!(format!(
                "Etapa {} de {}. Implementa la parte del objetivo que corresponde a la lista de archivos autorizados. Objetivo completo: {contexto}",
                n + 1, grupos
            ));
            manifiesto["authorized_files"] = json!(parte);
            if let Some(asignaciones) = manifiesto
                .get_mut("assignments")
                .and_then(Value::as_array_mut)
            {
                if asignaciones.len() != 1 {
                    return Err("La tarea debe tener una sola asignación por variante".into());
                }
                asignaciones[0]["write_scope"] = json!(parte);
            }
            let validacion = backend
                .validar_manifiesto(&manifiesto.to_string())
                .map_err(|e| e.to_string())?;
            if !validacion.valido {
                return Err(validacion.errores.join("; "));
            }
        }
        subtareas.push(Parte {
            id: entrada.id.clone(),
            archivos: parte,
            depende_de,
        });
        depende_de = vec![entrada.id.clone()];
        entradas.push(entrada);
    }

    let costo = objetivo.costo_intento(indice);
    let adicionales = costo.saturating_mul(entradas.len() as u64);
    if objetivo.politica.max_invocaciones.is_some_and(|max| {
        costo.saturating_add(adicionales) > max.saturating_sub(objetivo.invocaciones_reservadas)
    }) {
        return Err(
            "El presupuesto restante no cubre un intento por subtarea más el cierre".into(),
        );
    }

    let mut plan: Vec<_> = objetivo.tareas.iter().map(|t| t.entrada.clone()).collect();
    plan[indice].depende_de.extend(depende_de);
    plan.splice(indice..indice, entradas.iter().cloned());
    NuevoObjetivo {
        solicitud_id: objetivo.id.clone(),
        titulo: objetivo.titulo.clone(),
        politica: objetivo.politica.clone(),
        tareas: plan.clone(),
    }
    .validar()?;
    let huella = crate::contracts::sha256_hex(
        serde_json::to_vec(&json!({
            "revision": revision, "objetivo": objetivo.id, "plan": plan,
        }))
        .map_err(|e| e.to_string())?,
    );
    Ok(Division {
        revision: objetivo.revision_plan,
        tarea: id.to_owned(),
        subtareas,
        archivos_para_el_cierre: archivos,
        invocaciones_minimas_adicionales: adicionales,
        orden_archivos,
        huella,
        indice,
        entradas,
    })
}

pub(crate) fn aplicar(
    objetivo: &mut Objetivo,
    division: Division,
    huella: Option<&str>,
) -> Result<(), String> {
    if huella != Some(division.huella.as_str()) {
        return Err("La propuesta cambió. Previsualícela antes de aplicarla".into());
    }
    let ultima = division
        .entradas
        .last()
        .ok_or("División sin subtareas")?
        .id
        .clone();
    objetivo.revision_plan = objetivo
        .revision_plan
        .checked_add(1)
        .ok_or("Revisión agotada")?;
    let cierre = &mut objetivo.tareas[division.indice];
    cierre.entrada.depende_de.push(ultima);
    cierre.division_aplicada = true;
    cierre.motivo = "El cierre conserva el objetivo y las pruebas originales y espera la integración de las subtareas".into();
    objetivo.tareas.splice(
        division.indice..division.indice,
        division.entradas.into_iter().map(|entrada| {
            let mut tarea = Tarea::nueva(entrada);
            tarea.division_aplicada = true;
            tarea
        }),
    );
    for tarea in &mut objetivo.tareas {
        tarea.intento_aprobado = false;
    }
    Ok(())
}
