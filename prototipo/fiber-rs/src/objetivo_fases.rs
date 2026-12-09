//! Convierte un plan previsto en tareas ejecutables y ordenadas.

use crate::{
    mission::ManifiestoMision, objetivos::NuevoObjetivo, planificacion_fases::FasePrevista,
};

pub fn crear_por_fases(
    mut plantilla: NuevoObjetivo,
    fases: &[FasePrevista],
) -> Result<NuevoObjetivo, String> {
    if plantilla.tareas.len() != 1 || fases.is_empty() || fases.len() > 50 {
        return Err("Se requiere una tarea plantilla y entre 1 y 50 fases".into());
    }
    let base = plantilla.tareas.remove(0);
    let indices: std::collections::HashMap<_, _> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.as_str(), i))
        .collect();
    if indices.len() != fases.len() {
        return Err("El plan contiene ids de fase duplicados".into());
    }
    let dependencias: Vec<Vec<usize>> = fases
        .iter()
        .enumerate()
        .map(|(i, fase)| {
            let ids = fase
                .depende_de
                .as_ref()
                .map(|d| d.iter().map(String::as_str).collect::<Vec<_>>())
                .unwrap_or_else(|| {
                    if i == 0 {
                        vec![]
                    } else {
                        vec![fases[i - 1].id.as_str()]
                    }
                });
            ids.into_iter()
                .map(|id| {
                    indices.get(id).copied().ok_or_else(|| {
                        format!("La fase '{}' depende del id inexistente '{id}'", fase.id)
                    })
                })
                .collect()
        })
        .collect::<Result<_, _>>()?;
    let mut pendientes: Vec<usize> = Vec::with_capacity(fases.len());
    while pendientes.len() < fases.len() {
        let siguiente = (0..fases.len())
            .find(|i| {
                !pendientes.contains(i) && dependencias[*i].iter().all(|d| pendientes.contains(d))
            })
            .ok_or_else(|| "El plan contiene un ciclo de dependencias entre fases".to_string())?;
        pendientes.push(siguiente);
    }
    let numeros: Vec<usize> = (0..fases.len())
        .map(|i| pendientes.iter().position(|p| *p == i).unwrap() + 1)
        .collect();
    let mut tareas = Vec::with_capacity(fases.len());
    for &i in &pendientes {
        let fase = &fases[i];
        if fase.archivos.is_empty() {
            return Err(format!("La fase {} no tiene archivos de escritura", i + 1));
        }
        let mut tarea = base.clone();
        tarea.cuenta = fase.cuenta.clone().or_else(|| base.cuenta.clone());
        tarea.id = format!("fase-{}", numeros[i]);
        tarea.criterio = format!("{}: {}", fase.titulo, fase.detalle).chars().take(600).collect();
        tarea.depende_de = dependencias[i]
            .iter()
            .map(|d| format!("fase-{}", numeros[*d]))
            .collect();
        tarea.revision_manual = false;
        tarea.archivos_aceptacion.clear();
        tarea.prueba_aceptacion = None;
        if fase.agente.is_some() { tarea.variantes.truncate(1); }
        for variante in &mut tarea.variantes {
            let mut manifiesto: ManifiestoMision =
                serde_json::from_value(variante.manifiesto.clone()).map_err(|e| e.to_string())?;
            manifiesto.objective = crate::objetivo_texto::componer(&plantilla.titulo, &tarea.criterio);
            let datos = manifiesto.datos_proyecto.get_or_insert_with(|| serde_json::json!({}));
            datos.as_object_mut().ok_or("Los datos del proyecto deben ser un objeto para guardar el plan.")?
                .insert("base_inicial_cierre".into(), serde_json::json!(manifiesto.project.base_commit));
            let alcance = if !fase.objetivo.is_empty() {
                if let Some(comando) = &fase.comando_pruebas {
                    crate::trusted_runner::validar_pruebas_planificador(comando)?;
                    manifiesto.project.test_command = Some(comando.clone());
                }
                for ruta in &fase.archivos {
                    if !crate::scope_audit::ruta_autorizada(ruta, &manifiesto.authorized_files) {
                        return Err(format!("«{}» propone {ruta} fuera del alcance autorizado.", fase.titulo));
                    }
                    if base.archivos_aceptacion.contains(ruta) {
                        return Err(format!("«{}» propone editar una prueba de aceptación protegida: {ruta}.", fase.titulo));
                    }
                }
                let mut datos = manifiesto.datos_proyecto.take().unwrap_or_else(|| serde_json::json!({}));
                let objeto = datos.as_object_mut().ok_or("Los datos del proyecto deben ser un objeto para guardar el plan.")?;
                let mut detalle = fase.clone();
                detalle.cuenta = None;
                objeto.insert("plan_fase".into(), serde_json::to_value(detalle).map_err(|e| e.to_string())?);
                manifiesto.datos_proyecto = Some(datos);
                fase.archivos.clone()
            } else if manifiesto.authorized_files.iter().any(|p| p == "**") {
                vec!["**".into()]
            } else { fase.archivos.clone() };
            manifiesto.authorized_files = alcance.clone();
            if manifiesto.assignments.len() != 1 {
                return Err("Las fases requieren una sola asignación por variante".into());
            }
            manifiesto.assignments[0].write_scope = alcance;
            if let Some(agente) = &fase.agente {
                if variante.agente != *agente {
                    variante.agente = agente.clone();
                    manifiesto.assignments[0].agent = agente.clone();
                    manifiesto.assignments[0].config = None;
                }
            }
            variante.manifiesto = serde_json::to_value(manifiesto).map_err(|e| e.to_string())?;
        }
        tareas.push(tarea);
    }
    plantilla.tareas = tareas;
    plantilla.validar()?;
    Ok(plantilla)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        mission::{AsignacionMision, PresupuestoManifiesto, ProyectoManifiesto},
        objetivos::{Modo, Politica, TareaInput, Variante},
    };
    use serde_json::json;

    fn plantilla() -> NuevoObjetivo {
        let manifiesto = ManifiestoMision { turno: Default::default(),
            schema: "orchestor.mission/v1".into(),
            name: None,
            project: ProyectoManifiesto {
                id: "p".into(),
                repo: "/tmp/repo".into(),
                base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
                test_command: Some("cargo test".into()),
            },
            objective: "base".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            assignments: vec![AsignacionMision {
                id: "a".into(),
                agent: "codex".into(),
                write_scope: vec!["src/lib.rs".into()],
                config: None,
            }],
            authorized_files: vec!["src/lib.rs".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 3,
                max_repairs: Some(0),
                timeout_per_invocation_ms: Some(1000), silence_timeout_ms: None,
            }),
        };
        NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: "123e4567-e89b-42d3-a456-426614174000".into(),
            titulo: "Plan".into(),
            politica: Politica {
                permisos: None,
                modo: Modo::Supervisado,
                intentos_por_agente: 1,
                intentos_totales: 1,
                sustituciones: 0,
                estancamiento: 1,
                ventanas_utc: vec![],
                vence_en: None,
                max_invocaciones: Some(3),
                max_fases_por_corrida: None,
                concurrencia_maxima_fases: 1,
                repartir_cuentas: false,
            },
            tareas: vec![TareaInput {
                id: "plantilla".into(),
                criterio: "base".into(),
                depende_de: vec![],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(manifiesto).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        }
    }

    #[test]
    fn las_fases_heredan_todo_el_proyecto_si_la_plantilla_lo_autoriza() {
        let mut base = plantilla();
        base.titulo = "Tienda de airpods".into();
        let m = &mut base.tareas[0].variantes[0].manifiesto;
        m["authorized_files"] = json!(["**"]);
        m["assignments"][0]["write_scope"] = json!(["**"]);
        let fases = vec![FasePrevista { id:"web".into(), titulo:"Web".into(), area:"frontend".into(), detalle:"Crear web".into(), archivos:vec!["index.html".into()], depende_de:None, cuenta:None, ..FasePrevista::default() }];
        let plan = crear_por_fases(base, &fases).unwrap();
        let m = &plan.tareas[0].variantes[0].manifiesto;
        assert!(m["objective"].as_str().unwrap().contains("airpods"));
        assert!(m["objective"].as_str().unwrap().contains("Crear web"));
        assert_eq!(m["authorized_files"], json!(["**"]));
        assert_eq!(m["assignments"][0]["write_scope"], json!(["**"]));
        assert!(!plan.tareas[0].revision_manual);
    }

    #[test]
    fn tareas_en_cadena_reemplazan_criterio_y_alcance() {
        let fases = ["backend", "frontend", "pruebas"]
            .iter()
            .enumerate()
            .map(|(i, area)| FasePrevista {
                id: (i + 1).to_string(),
                titulo: (*area).into(),
                area: (*area).into(),
                detalle: "verificar".into(),
                archivos: vec![format!("src/{area}.rs")],
                depende_de: None,
                cuenta: None, ..FasePrevista::default()
            })
            .collect::<Vec<_>>();
        let objetivo = crear_por_fases(plantilla(), &fases).unwrap();
        assert_eq!(
            objetivo
                .tareas
                .iter()
                .map(|t| t.id.as_str())
                .collect::<Vec<_>>(),
            ["fase-1", "fase-2", "fase-3"]
        );
        assert_eq!(objetivo.tareas[2].depende_de, ["fase-2"]);
        for (tarea, fase) in objetivo.tareas.iter().zip(fases) {
            assert!(!tarea.revision_manual);
            assert_eq!(tarea.variantes[0].manifiesto["objective"], crate::objetivo_texto::componer(&objetivo.titulo, &tarea.criterio));
            assert_eq!(
                tarea.variantes[0].manifiesto["authorized_files"],
                json!(fase.archivos)
            );
            assert_eq!(
                tarea.variantes[0].manifiesto["assignments"][0]["write_scope"],
                json!(fase.archivos)
            );
        }
    }

    #[test]
    fn rechaza_fases_sin_alcance_y_mas_de_cincuenta() {
        let vacia = FasePrevista {
            id: "1".into(),
            titulo: "A".into(),
            area: "backend".into(),
            detalle: "x".into(),
            archivos: vec![],
            depende_de: None,
            cuenta: None, ..FasePrevista::default()
        };
        assert!(crear_por_fases(plantilla(), &[vacia]).is_err());
        let muchas = (0..51)
            .map(|i| FasePrevista {
                id: i.to_string(),
                titulo: "A".into(),
                area: "backend".into(),
                detalle: "x".into(),
                archivos: vec![format!("src/{i}.rs")],
                depende_de: None,
                cuenta: None, ..FasePrevista::default()
            })
            .collect::<Vec<_>>();
        assert!(crear_por_fases(plantilla(), &muchas).is_err());
    }

    #[test]
    fn ordena_grafo_en_diamante_de_forma_estable() {
        let fases = vec![
            FasePrevista {
                id: "D".into(),
                titulo: "D".into(),
                area: "otro".into(),
                detalle: "x".into(),
                archivos: vec!["src/d.rs".into()],
                depende_de: Some(vec!["B".into(), "C".into()]),
                cuenta: None, ..FasePrevista::default()
            },
            FasePrevista {
                id: "C".into(),
                titulo: "C".into(),
                area: "otro".into(),
                detalle: "x".into(),
                archivos: vec!["src/c.rs".into()],
                depende_de: Some(vec!["A".into()]),
                cuenta: None, ..FasePrevista::default()
            },
            FasePrevista {
                id: "B".into(),
                titulo: "B".into(),
                area: "otro".into(),
                detalle: "x".into(),
                archivos: vec!["src/b.rs".into()],
                depende_de: Some(vec!["A".into()]),
                cuenta: None, ..FasePrevista::default()
            },
            FasePrevista {
                id: "A".into(),
                titulo: "A".into(),
                area: "otro".into(),
                detalle: "x".into(),
                archivos: vec!["src/a.rs".into()],
                depende_de: Some(vec![]),
                cuenta: None, ..FasePrevista::default()
            },
        ];
        let mut base = plantilla();
        base.tareas[0].variantes[0].manifiesto["project"]["repo"] = json!("/tmp");
        let tareas = crear_por_fases(base, &fases).unwrap().tareas;
        assert_eq!(
            tareas
                .iter()
                .map(|t| t.criterio.split(':').next().unwrap())
                .collect::<Vec<_>>(),
            ["A", "C", "B", "D"]
        );
        assert_eq!(tareas[3].depende_de, ["fase-3", "fase-2"]);
    }
}
