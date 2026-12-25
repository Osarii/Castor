use crate::{
    mission::{ManifiestoMision, validar_manifiesto},
    objetivos::{Objetivo, Tarea, TareaInput, Variante},
    planificacion_fases::FasePrevista,
};
use std::collections::BTreeSet;

const PREFIJO: &str = "arreglo-app-";
const TITULO: &str = "Hacer funcionar la app completa";

pub(super) fn es_reparacion(id: &str) -> bool {
    id.starts_with(PREFIJO)
}

pub(super) fn puede_reparar(o: &Objetivo) -> bool {
    !o.cancelado
        && !o.vencido
        && !o.presupuesto_agotado()
        && o.tareas.len() < 50
        && o.tareas
            .iter()
            .filter(|t| es_reparacion(&t.entrada.id))
            .count()
            < o.politica.intentos_totales as usize
}

/// Añade una fase con el alcance ya autorizado y las mismas garantías de despacho e integración.
pub fn agregar_reparacion(o: &mut Objetivo, commit: &str, error: &str) -> Result<bool, String> {
    let real = error.starts_with(super::real::PREFIJO);
    if real && super::real::intentos(o) >= 2 { return Ok(false); }
    if !super::corresponde(o) || !puede_reparar(o) {
        return Ok(false);
    }
    // La reserva del proyecto se mantiene durante el cierre. Si la llamada llega tarde, se descarta.
    if super::ProyectoCierre::nuevo(o, None)?.commit != commit {
        return Ok(false);
    }
    let mut alcance = BTreeSet::new();
    let mut fuente = None;
    let mut pruebas = None;
    for tarea in &o.tareas {
        let variante = tarea
            .entrada
            .variantes
            .get(tarea.variante)
            .ok_or("Variante de fase inválida.")?;
        let m: ManifiestoMision =
            serde_json::from_value(variante.manifiesto.clone()).map_err(|e| e.to_string())?;
        let plan = crate::evidencia_fase::plan(&m);
        if pruebas.is_none() && plan.as_ref().is_some_and(|p| p.area == "integracion") {
            pruebas = m.project.test_command.clone();
        }
        if fuente.is_none()
            || plan
                .as_ref()
                .is_some_and(|p| matches!(p.area.as_str(), "integracion" | "backend"))
        {
            fuente = Some(m.clone());
        }
        alcance.extend(m.authorized_files);
    }
    let plantilla = fuente.ok_or("Falta una fase que pueda aportar un ejecutor.")?;
    let asignacion = plantilla
        .assignments
        .first()
        .ok_or("Falta un ejecutor de fase.")?
        .clone();
    // Archivos puntuales de arranque generados por la propia fase de mantenimiento.
    alcance.extend(
        [
            "README.md",
            "quimera.arranque.json",
            "package.json",
            "bun.lock",
            "scripts/iniciar-local.ts",
        ]
        .map(str::to_owned),
    );
    let archivos: Vec<_> = if alcance.contains("**") {
        vec!["**".into()]
    } else {
        alcance.into_iter().collect()
    };
    let detalle = if real {
        format!("{} Corrige el procesamiento con datos reales sin relajar las métricas ni alterar los datos originales.", crate::secretos::redactar(error))
    } else { format!(
        "El recorrido real falló sobre {commit}. Corrige la causa y comprueba el flujo principal con frontend, backend y servicios reales en localhost. Usa datos temporales. Documenta el comando de arranque real en README.md. Si el pedido permite SQLite, elimina los servicios globales evitables. Si una dependencia del sistema es indispensable, registra el programa, el servicio y el comando exacto en quimera.arranque.json. Error observado: {}",
        crate::secretos::redactar(error)
            .chars()
            .take(3800)
            .collect::<String>()
    ) };
    let id = format!(
        "{PREFIJO}{}",
        o.tareas
            .iter()
            .filter(|t| es_reparacion(&t.entrada.id))
            .count()
            + 1
    );
    let dependencias: Vec<_> = o.tareas.iter().map(|t| t.entrada.id.clone()).collect();
    let plan = FasePrevista {
        id: id.clone(),
        titulo: TITULO.into(),
        area: "integracion".into(),
        detalle: detalle.clone(),
        archivos: archivos.clone(),
        depende_de: Some(dependencias.clone()),
        criterios: vec![
            "Arranca la aplicación completa y completa el flujo principal con servicios reales."
                .into(),
        ],
        ..Default::default()
    };
    let mut m = plantilla;
    m.project.base_commit = commit.into();
    if let Some(comando) = pruebas {
        m.project.test_command = Some(comando);
    }
    m.objective = format!("{TITULO}. {detalle}")
        .chars()
        .take(crate::mission::MAX_OBJECTIVE_CHARS)
        .collect();
    m.assignments = vec![crate::mission::AsignacionMision {
        write_scope: archivos.clone(),
        ..asignacion
    }];
    m.authorized_files = archivos;
    let datos = m
        .datos_proyecto
        .get_or_insert_with(|| serde_json::json!({}));
    datos["plan_fase"] = serde_json::to_value(plan).map_err(|e| e.to_string())?;
    validar_manifiesto(&m)?;
    let agente = m.assignments[0].agent.clone();
    let mut tarea = Tarea::nueva(TareaInput {
        id,
        criterio: TITULO.into(),
        depende_de: dependencias,
        variantes: vec![Variante {
            agente,
            manifiesto: serde_json::to_value(m).map_err(|e| e.to_string())?,
        }],
        revision_manual: false,
        archivos_aceptacion: vec![],
        prueba_aceptacion: None,
        cuenta: None,
    });
    tarea.motivo = detalle;
    o.tareas.push(tarea);
    o.revision_plan = o.revision_plan.saturating_add(1);
    Ok(true)
}
