//! Reglas de división de tareas por alcance de archivos para objetivos persistentes en Quimera.
//!
//! A partir de la lista de rutas del alcance de escritura de una tarea (extraídas
//! de su `ManifiestoMision`), propone de 2 a 8 etapas consecutivas con subconjuntos
//! ordenados lexicográficamente. La tarea original se conserva como cierre con alcance
//! completo.
//!
//! Calcula el presupuesto mínimo de invocaciones adicionales mediante `invocation_budget`,
//! vincula una huella SHA-256 a la revisión del plan, y exige revisión y huella vigentes
//! para aplicar la división.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::contracts::sha256_hex;
use crate::mission::{invocation_budget, ManifiestoMision, MISSION_IMPLEMENTERS};

/// Representa una subtarea o etapa generada por la división.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubtareaPropuesta {
    pub id: String,
    pub archivos: Vec<String>,
    pub depende_de: Vec<String>,
    pub objetivo: String,
}

/// Propuesta formal de división de una tarea en múltiples etapas.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PropuestaDivision {
    pub revision_plan: u32,
    pub tarea_id: String,
    pub subtareas: Vec<SubtareaPropuesta>,
    pub archivos_para_el_cierre: Vec<String>,
    pub invocaciones_minimas_adicionales: u64,
    pub huella: String,
}

/// Definición de la tarea de cierre que conserva el alcance completo original.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CierreDivision {
    pub tarea_id: String,
    pub depende_de: Vec<String>,
    pub alcance_completo: Vec<String>,
    pub motivo: String,
}

/// Resultado de aplicar una propuesta de división válida.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoAplicacionDivision {
    pub nueva_revision_plan: u32,
    pub subtareas_creadas: Vec<SubtareaPropuesta>,
    pub cierre: CierreDivision,
}

/// Extrae las rutas del alcance de escritura de un `ManifiestoMision`,
/// eliminando duplicados y ordenándolas lexicográficamente.
pub fn extraer_rutas_escritura(manifiesto: &ManifiestoMision) -> Vec<String> {
    let mut conjunto = BTreeSet::new();
    for archivo in &manifiesto.authorized_files {
        conjunto.insert(archivo.clone());
    }
    for asignacion in &manifiesto.assignments {
        for archivo in &asignacion.write_scope {
            conjunto.insert(archivo.clone());
        }
    }
    conjunto.into_iter().collect()
}

/// Particiona una lista de rutas ordenadas en entre 2 y 8 grupos deterministas.
///
/// Cada grupo contiene un subconjunto disjunto ordenado de rutas.
/// Los grupos con excedente se asignan primero de izquierda a derecha.
pub fn particionar_rutas(rutas: &[String], grupos: usize) -> Result<Vec<Vec<String>>, String> {
    if !(2..=8).contains(&grupos) {
        return Err("Indique entre 2 y 8 grupos, incluido el cierre".into());
    }
    let unicos: BTreeSet<_> = rutas.iter().cloned().collect();
    let mut lista: Vec<String> = unicos.into_iter().collect();

    if lista.is_empty() {
        return Err("El alcance de escritura no contiene archivos".into());
    }
    if grupos > lista.len() {
        return Err("Cada grupo necesita al menos un archivo autorizado".into());
    }

    let por_grupo = lista.len() / grupos;
    let extras = lista.len() % grupos;
    let mut resultado = Vec::with_capacity(grupos);

    for i in 0..grupos {
        let tam = por_grupo + usize::from(i < extras);
        let parte: Vec<String> = lista.drain(..tam).collect();
        resultado.push(parte);
    }

    Ok(resultado)
}

/// Calcula el presupuesto mínimo de invocaciones adicionales requeridas para ejecutar
/// las subtareas creadas, basándose en `invocation_budget` de `mission.rs`.
///
/// Para cada subtarea adicional, un intento S0 con 0 reparaciones demanda:
/// `1 Supervisor + (implementadores + 1 Auditor)`.
pub fn calcular_presupuesto_adicional(
    num_subtareas: usize,
    implementadores: &[&str],
    max_repairs: u32,
) -> u64 {
    let agentes = if implementadores.is_empty() {
        MISSION_IMPLEMENTERS
    } else {
        implementadores
    };
    let costo_un_intento = invocation_budget(agentes, max_repairs) as u64;
    costo_un_intento.saturating_mul(num_subtareas as u64)
}

/// Calcula la huella SHA-256 determinista de la propuesta ligada a la revisión del plan.
pub fn calcular_huella_propuesta(
    revision: u32,
    tarea_id: &str,
    subtareas: &[SubtareaPropuesta],
) -> String {
    let payload = json!({
        "revision": revision,
        "tarea": tarea_id,
        "subtareas": subtareas,
    });
    sha256_hex(&payload.to_string())
}

/// Verifica si la huella registrada en una propuesta coincide con su contenido actual.
pub fn verificar_huella_propuesta(propuesta: &PropuestaDivision) -> bool {
    let esperada = calcular_huella_propuesta(
        propuesta.revision_plan,
        &propuesta.tarea_id,
        &propuesta.subtareas,
    );
    propuesta.huella == esperada
}

/// Genera una propuesta de división para una tarea dada según su alcance de escritura.
///
/// Divide el alcance en `grupos` partes (2 a 8). Las primeras `grupos - 1` partes
/// se convierten en subtareas secuenciales consecutivas. La última parte queda
/// asignada al cierre (que conserva además el alcance completo original para verificar todo).
pub fn proponer_division(
    revision_plan: u32,
    tarea_id: &str,
    manifiesto: &ManifiestoMision,
    dependencias_previas: &[String],
    grupos: usize,
) -> Result<PropuestaDivision, String> {
    if tarea_id.trim().is_empty() {
        return Err("Falta identificación de la tarea a dividir".into());
    }
    let rutas = extraer_rutas_escritura(manifiesto);
    let mut particiones = particionar_rutas(&rutas, grupos)?;

    // La última partición queda reservada para el cierre.
    let archivos_cierre = particiones.pop().unwrap_or_default();
    let num_subtareas = particiones.len(); // grupos - 1

    let mut subtareas = Vec::with_capacity(num_subtareas);
    let mut dependencias_actuales = dependencias_previas.to_vec();

    let prefijo: String = tarea_id.chars().take(50).collect();
    let objetivo_resumen: String = manifiesto.objective.chars().take(800).collect();

    for (n, archivos_parte) in particiones.into_iter().enumerate() {
        let sub_id = format!("{prefijo}-r{}-p{}", revision_plan, n + 1);
        let sub_objetivo = format!(
            "Etapa {} de {}. Implementa la parte del objetivo que corresponde a la lista de archivos autorizados. Objetivo completo: {}",
            n + 1,
            grupos,
            objetivo_resumen
        );

        subtareas.push(SubtareaPropuesta {
            id: sub_id.clone(),
            archivos: archivos_parte,
            depende_de: dependencias_actuales,
            objetivo: sub_objetivo,
        });

        // La siguiente etapa depende estrictamente de la anterior (etapas consecutivas).
        dependencias_actuales = vec![sub_id];
    }

    // Determinar implementadores asignados en el manifiesto
    let agentes_asignados: Vec<&str> = manifiesto
        .assignments
        .iter()
        .map(|a| a.agent.as_str())
        .collect();
    let max_repairs = manifiesto
        .budget
        .as_ref()
        .and_then(|b| b.max_repairs)
        .unwrap_or(0);

    let adicionales =
        calcular_presupuesto_adicional(subtareas.len(), &agentes_asignados, max_repairs);

    let huella = calcular_huella_propuesta(revision_plan, tarea_id, &subtareas);

    Ok(PropuestaDivision {
        revision_plan,
        tarea_id: tarea_id.to_string(),
        subtareas,
        archivos_para_el_cierre: archivos_cierre,
        invocaciones_minimas_adicionales: adicionales,
        huella,
    })
}

/// Aplica una propuesta de división validando estrictamente que:
/// 1. La revisión del plan vigente coincida con la revisión bajo la cual se calculó la propuesta.
/// 2. La huella SHA-256 proporcionada coincida exactamente con la huella vigente de la propuesta.
/// 3. La integridad interna de la propuesta sea válida.
///
/// Produce el resultado con la nueva revisión incrementada, las subtareas y la tarea de cierre.
pub fn aplicar_division(
    revision_vigente: u32,
    propuesta: &PropuestaDivision,
    huella_proporcionada: &str,
    alcance_completo_original: &[String],
) -> Result<ResultadoAplicacionDivision, String> {
    if revision_vigente != propuesta.revision_plan {
        return Err(format!(
            "El plan cambió (revisión vigente: {}, propuesta: {}). Actualice la revisión y vuelva a previsualizar",
            revision_vigente, propuesta.revision_plan
        ));
    }

    if huella_proporcionada != propuesta.huella {
        return Err("La propuesta cambió o la huella es inválida. Previsualícela antes de aplicarla".into());
    }

    if !verificar_huella_propuesta(propuesta) {
        return Err("La integridad de la propuesta fue comprometida; huella interna no coincide".into());
    }

    let ultima_subtarea = propuesta
        .subtareas
        .last()
        .ok_or_else(|| "La propuesta no contiene subtareas para aplicar".to_string())?;

    let nueva_revision = propuesta
        .revision_plan
        .checked_add(1)
        .ok_or_else(|| "Revisión de plan desbordada".to_string())?;

    let cierre = CierreDivision {
        tarea_id: propuesta.tarea_id.clone(),
        depende_de: vec![ultima_subtarea.id.clone()],
        alcance_completo: alcance_completo_original.to_vec(),
        motivo: "El cierre conserva el objetivo y las pruebas originales y espera la integración de las subtareas".into(),
    };

    Ok(ResultadoAplicacionDivision {
        nueva_revision_plan: nueva_revision,
        subtareas_creadas: propuesta.subtareas.clone(),
        cierre,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::{AsignacionMision, ProyectoManifiesto};

    fn manifiesto_ejemplo(archivos: Vec<&str>) -> ManifiestoMision {
        ManifiestoMision { turno: Default::default(),
            schema: "orchestor.mission/v1".into(),
            name: Some("test-mision".into()),
            project: ProyectoManifiesto {
                id: "p1".into(),
                repo: "test-repo".into(),
                base_commit: "abcdef0123456789".into(),
                test_command: Some("cargo test".into()),
            },
            objective: "Implementar refactor modular completo".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            assignments: vec![AsignacionMision {
                id: "a1".into(),
                agent: "codex".into(),
                write_scope: archivos.iter().map(|s| s.to_string()).collect(),
                    config: None,
            }],
            authorized_files: archivos.iter().map(|s| s.to_string()).collect(),
            budget: None,
        }
    }

    #[test]
    fn particionar_rutas_distribuye_ordenado_y_balanceado() {
        let rutas: Vec<String> = vec!["src/c.rs", "src/a.rs", "src/b.rs", "src/d.rs", "src/e.rs"]
            .into_iter()
            .map(String::from)
            .collect();

        // 5 archivos en 2 grupos: primero 3, luego 2
        let partes = particionar_rutas(&rutas, 2).expect("Debe particionar");
        assert_eq!(partes.len(), 2);
        assert_eq!(partes[0], vec!["src/a.rs", "src/b.rs", "src/c.rs"]);
        assert_eq!(partes[1], vec!["src/d.rs", "src/e.rs"]);

        // 5 archivos en 3 grupos: 2, 2, 1
        let partes3 = particionar_rutas(&rutas, 3).expect("Debe particionar en 3");
        assert_eq!(partes3.len(), 3);
        assert_eq!(partes3[0], vec!["src/a.rs", "src/b.rs"]);
        assert_eq!(partes3[1], vec!["src/c.rs", "src/d.rs"]);
        assert_eq!(partes3[2], vec!["src/e.rs"]);
    }

    #[test]
    fn rechaza_grupos_invalidos_o_insuficientes_archivos() {
        let rutas: Vec<String> = vec!["src/a.rs".into(), "src/b.rs".into()];

        // Menos de 2 grupos
        assert!(particionar_rutas(&rutas, 1).is_err());
        // Más de 8 grupos
        assert!(particionar_rutas(&rutas, 9).is_err());
        // Más grupos que archivos autorizados
        assert!(particionar_rutas(&rutas, 3).is_err());
    }

    #[test]
    fn proponer_division_etapas_consecutivas_y_presupuesto() {
        let archivos = vec!["src/a.rs", "src/b.rs", "src/c.rs", "src/d.rs"];
        let m = manifiesto_ejemplo(archivos);
        let deps = vec!["tarea-previa".to_string()];

        let propuesta =
            proponer_division(0, "principal", &m, &deps, 3).expect("Debe generar propuesta");

        assert_eq!(propuesta.revision_plan, 0);
        assert_eq!(propuesta.tarea_id, "principal");
        // 3 grupos: 2 subtareas consecutivas + 1 conjunto para el cierre
        assert_eq!(propuesta.subtareas.len(), 2);

        let sub1 = &propuesta.subtareas[0];
        let sub2 = &propuesta.subtareas[1];

        assert_eq!(sub1.id, "principal-r0-p1");
        assert_eq!(sub1.depende_de, vec!["tarea-previa"]);

        assert_eq!(sub2.id, "principal-r0-p2");
        // Consecutiva: la etapa 2 depende de la etapa 1
        assert_eq!(sub2.depende_de, vec!["principal-r0-p1"]);

        // Presupuesto adicional: 2 subtareas * (1 supervisor + 1 implementador + 1 auditor) = 2 * 3 = 6
        assert_eq!(propuesta.invocaciones_minimas_adicionales, 6);

        // Huella válida
        assert!(verificar_huella_propuesta(&propuesta));
    }

    #[test]
    fn aplicar_division_valida_revision_y_huella_estricta() {
        let archivos = vec!["src/a.rs", "src/b.rs", "src/c.rs"];
        let m = manifiesto_ejemplo(archivos);
        let propuesta =
            proponer_division(2, "tarea-x", &m, &[], 2).expect("Propuesta exitosa");

        let alcance_original: Vec<String> = m.authorized_files.clone();

        // Error si la revisión vigente no coincide
        let err_rev = aplicar_division(1, &propuesta, &propuesta.huella, &alcance_original);
        assert!(err_rev.is_err());
        assert!(err_rev.unwrap_err().contains("El plan cambió"));

        // Error si la huella está manipulada
        let err_huella = aplicar_division(2, &propuesta, "huella-falsa", &alcance_original);
        assert!(err_huella.is_err());
        assert!(err_huella.unwrap_err().contains("La propuesta cambió"));

        // Aplicación exitosa
        let resultado = aplicar_division(2, &propuesta, &propuesta.huella, &alcance_original)
            .expect("Debe aplicar");

        assert_eq!(resultado.nueva_revision_plan, 3);
        assert_eq!(resultado.subtareas_creadas.len(), 1);
        assert_eq!(resultado.cierre.tarea_id, "tarea-x");
        // El cierre depende de la última subtarea creada
        assert_eq!(resultado.cierre.depende_de, vec!["tarea-x-r2-p1"]);
        // El cierre conserva el alcance completo original
        assert_eq!(resultado.cierre.alcance_completo, alcance_original);
    }
}
