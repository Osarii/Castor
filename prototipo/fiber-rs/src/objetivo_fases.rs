//! Convierte un plan previsto en tareas ejecutables y ordenadas.

use crate::{
    mission::ManifiestoMision,
    objetivos::NuevoObjetivo,
    planificacion_fases::{FasePrevista, LoteDatos},
    scope_audit::{coincide_alcance, patron_valido, ruta_relativa_valida},
};
use std::collections::HashMap;

pub(crate) const MAX_FASES: usize = 50;
const MAX_ENTIDADES_POR_LOTE: u32 = 8;
const MAX_BYTES_POR_LOTE: u64 = 200_000;

pub(crate) fn validar_lotes(fases: &[FasePrevista]) -> Result<(), String> {
    let mut ultima_por_serie: HashMap<String, (usize, &LoteDatos, u64)> = HashMap::new();
    let mut rutas_previas: Vec<&str> = Vec::new();
    for (i, fase) in fases.iter().enumerate() {
        let Some(lote) = &fase.lote_datos else { continue };
        if lote.serie.trim().is_empty() || lote.desde == 0 || lote.hasta < lote.desde
            || lote.hasta > lote.total || lote.bytes_estimados == 0
        {
            return Err(format!("Revisa «{}». Cada lote necesita un nombre, un rango válido dentro del total y un tamaño estimado.", fase.titulo));
        }
        let cantidad = lote.hasta - lote.desde + 1;
        if cantidad > MAX_ENTIDADES_POR_LOTE {
            return Err(format!(
                "«{}» prevé {} entidades. Divide la fase en al menos {} lotes de hasta {} entidades cada uno.",
                fase.titulo, cantidad, cantidad.div_ceil(MAX_ENTIDADES_POR_LOTE), MAX_ENTIDADES_POR_LOTE
            ));
        }
        if lote.bytes_estimados > MAX_BYTES_POR_LOTE {
            return Err(format!("«{}» prevé más de 200 KB de datos. Divide la fase en lotes de hasta 200 KB.", fase.titulo));
        }
        let serie = lote.serie.trim().to_lowercase();
        let mut bytes_serie = lote.bytes_estimados;
        if let Some(&(j, previo, bytes_previos)) = ultima_por_serie.get(&serie) {
            if lote.total != previo.total || previo.hasta.checked_add(1) != Some(lote.desde) {
                return Err(format!("Revisa los lotes de «{}». Deben cubrir la cantidad total sin saltos ni repeticiones.", lote.serie));
            }
            if j + 1 != i || !fase.depende_de.as_ref().is_none_or(|ids| ids.contains(&fases[j].id)) {
                return Err(format!("Pon los lotes de «{}» uno tras otro y haz que cada uno dependa del anterior.", lote.serie));
            }
            bytes_serie += bytes_previos;
        } else if lote.desde != 1 {
            return Err(format!("El primer lote de «{}» debe empezar en 1.", lote.serie));
        }
        ultima_por_serie.insert(serie, (i, lote, bytes_serie));
        if fase.archivos.is_empty() || fase.archivos.iter().any(|ruta| !ruta_relativa_valida(ruta) || !patron_valido(ruta)) {
            return Err(format!("Dale a «{}» sus propios archivos de escritura, con rutas exactas.", fase.titulo));
        }
        for ruta in &fase.archivos {
            if rutas_previas.iter().any(|otra| coincide_alcance(ruta, otra) || coincide_alcance(otra, ruta)) {
                return Err(format!("Los lotes comparten «{ruta}». Dale a cada lote archivos distintos y deja los compartidos para una fase aparte."));
            }
        }
        rutas_previas.extend(fase.archivos.iter().map(String::as_str));
    }
    // Se recorre en orden del plan para devolver el mismo motivo en cada reintento.
    for lote in fases.iter().filter_map(|fase| fase.lote_datos.as_ref()).filter(|lote| lote.desde == 1) {
        let (_, ultimo, bytes_serie) = ultima_por_serie[&lote.serie.trim().to_lowercase()];
        if ultimo.hasta != ultimo.total {
            return Err(format!("Faltan entidades de «{}». Los lotes llegan a {} y el total es {}.", lote.serie, ultimo.hasta, ultimo.total));
        }
        if ultimo.desde > 1 && lote.total <= MAX_ENTIDADES_POR_LOTE && bytes_serie <= MAX_BYTES_POR_LOTE {
            return Err(format!("«{}» cabe en una fase. Reúne sus lotes para evitar fases de más.", lote.serie));
        }
    }
    Ok(())
}

pub fn crear_por_fases(
    mut plantilla: NuevoObjetivo,
    fases: &[FasePrevista],
) -> Result<NuevoObjetivo, String> {
    if plantilla.tareas.len() != 1 || fases.is_empty() || fases.len() > MAX_FASES {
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
    validar_lotes(fases)?;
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
            let alcance = if !fase.objetivo.is_empty() || fase.lote_datos.is_some() {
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
                if let Some(lote) = &detalle.lote_datos {
                    detalle.criterios.push(format!(
                        "Entrega solo las entidades {} a {} de «{}» (total de la serie: {}). Comprueba la cantidad exacta del lote y que los identificadores sean únicos en la serie.",
                        lote.desde, lote.hasta, lote.serie, lote.total
                    ));
                }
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
                repartir_cuentas: false, destrabador: Default::default(),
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

    fn lote(desde: u32, hasta: u32, total: u32, bytes_estimados: u64) -> FasePrevista {
        FasePrevista {
            id: format!("partidos-{desde}"),
            titulo: format!("Partidos {desde}–{hasta}"),
            area: "datos".into(),
            detalle: "Crear las fichas del lote".into(),
            archivos: vec![format!("datos/partidos-{desde}.json")],
            objetivo: "Guardar las fichas".into(),
            pasos: vec!["Crear los datos".into()],
            criterios: vec!["Campos completos".into()],
            pruebas: vec!["Comprobar el contenido".into()],
            motivo_fase_unica: Some("El trabajo cabe en una fase".into()),
            lote_datos: Some(LoteDatos { serie: "partidos".into(), desde, hasta, total, bytes_estimados }),
            ..Default::default()
        }
    }

    #[test]
    fn ejecuta_25_entidades_en_cuatro_lotes_con_alcances_disjuntos() {
        let fases = vec![
            lote(1, 8, 25, 200_000), lote(9, 16, 25, 120_000),
            lote(17, 24, 25, 140_000), lote(25, 25, 25, 20_000),
        ];
        let json = serde_json::to_string(&fases).unwrap();
        let fases = crate::planificacion_fases::validar_fases_del_planificador(&json).unwrap();
        let mut base = plantilla();
        base.tareas[0].variantes[0].manifiesto["authorized_files"] = json!(["**"]);
        let objetivo = crear_por_fases(base, &fases).unwrap();
        assert_eq!(objetivo.tareas.len(), 4);
        let mut entidades = Vec::new();
        for (i, (tarea, fase)) in objetivo.tareas.iter().zip(fases).enumerate() {
            let m = &tarea.variantes[0].manifiesto;
            let lote = fase.lote_datos.unwrap();
            entidades.extend(lote.desde..=lote.hasta);
            assert_eq!(m["authorized_files"], json!(fase.archivos));
            assert_eq!(m["assignments"][0]["write_scope"], json!(fase.archivos));
            assert_eq!(m["datos_proyecto"]["plan_fase"]["lote_datos"], json!(lote));
            assert!(m["datos_proyecto"]["plan_fase"]["criterios"][1].as_str().unwrap().contains("cantidad exacta del lote"));
            assert_eq!(tarea.depende_de, if i == 0 { vec![] } else { vec![format!("fase-{i}")] });
        }
        assert_eq!(entidades, (1..=25).collect::<Vec<_>>());
    }

    #[test]
    fn conserva_cinco_entidades_y_fases_que_no_generan_datos_en_serie() {
        let pequena = lote(1, 5, 5, 100_000);
        let normal = FasePrevista {
            detalle: "Revisar 25 partidos y leer 400 KB de datos".into(),
            lote_datos: None,
            ..pequena.clone()
        };
        for fase in [pequena, normal] {
            let json = serde_json::to_string(std::slice::from_ref(&fase)).unwrap();
            assert_eq!(crate::planificacion_fases::validar_fases_del_planificador(&json).unwrap(), [fase]);
        }
        assert!(validar_lotes(&[lote(1, 2, 5, 50_000), lote(3, 5, 5, 50_000)]).unwrap_err().contains("cabe en una fase"));
    }

    #[test]
    fn valida_el_umbral_de_bytes_aunque_haya_pocas_entidades() {
        assert!(validar_lotes(&[lote(1, 5, 5, 200_001)]).unwrap_err().contains("más de 200 KB"));
        validar_lotes(&[lote(1, 2, 5, 100_001), lote(3, 5, 5, 100_000)]).unwrap();
    }

    #[test]
    fn rechaza_saltos_repeticiones_totales_incompletos_y_choques_de_escritura() {
        let primera = lote(1, 8, 12, 100_000);
        assert!(validar_lotes(std::slice::from_ref(&primera)).unwrap_err().contains("Faltan entidades"));
        for invalida in [lote(8, 12, 12, 100_000), lote(10, 12, 12, 100_000), lote(9, 13, 13, 100_000)] {
            assert!(validar_lotes(&[primera.clone(), invalida]).unwrap_err().contains("sin saltos ni repeticiones"));
        }
        let mut segunda = lote(9, 12, 12, 100_000);
        segunda.depende_de = Some(vec![]);
        assert!(validar_lotes(&[primera.clone(), segunda.clone()]).unwrap_err().contains("dependa del anterior"));
        segunda.depende_de = Some(vec![primera.id.clone()]);
        segunda.archivos = primera.archivos.clone();
        assert!(validar_lotes(&[primera, segunda]).unwrap_err().contains("Los lotes comparten"));
    }

    #[test]
    fn el_limite_de_seis_fases_cuenta_una_serie_como_una_fase() {
        let fases: Vec<_> = (1..=49).step_by(8)
            .map(|desde| lote(desde, (desde + 7).min(49), 49, 100_000))
            .collect();
        assert_eq!(fases.len(), 7);
        crate::planificacion_fases::validar_detalle(&fases).unwrap();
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
