use super::*;
use serde_json::Value;
use std::{collections::VecDeque, fs};

struct Temporal(PathBuf);
impl Temporal {
    fn nuevo() -> Self {
        let dir = std::env::temp_dir().join(format!("plan-por-partes-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Simulado<'a> {
    data: &'a Path,
    respuestas: VecDeque<Result<Value, &'static str>>,
    instrucciones: Vec<String>,
}
impl Consultas for Simulado<'_> {
    fn consultar<T>(
        &mut self,
        texto: &str,
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        let ruta = vista_fases::ruta_respuesta(self.data, Path::new("/repo-simulado"), texto);
        let previa = fs::read_to_string(&ruta).ok();
        vista_fases::con_reintento(
            texto,
            previa.as_deref(),
            validar,
            |consulta| {
                self.instrucciones.push(consulta.into());
                self.respuestas
                    .pop_front()
                    .expect("Consulta inesperada")
                    .map(|v| (v.to_string(), None))
                    .map_err(str::to_owned)
            },
            Some(&ruta),
            false,
        )
        .map(|(v, _)| v)
    }
}

fn caso_sintetico() -> (String, Value, Value, Vec<Value>) {
    let mut pedido = String::from(
        "# Inventario del taller\n\nEl taller organiza insumos reutilizables.\n\n## Operaciones\n",
    );
    let mut requisitos = Vec::new();
    for i in 1..=44 {
        let (texto, tipo) = match i {
            1..=40 => (
                format!(
                    "Operación-única-{i:02}: registrá el movimiento {i} con identificador, fecha, cantidad y ubicación. La ficha incluye historial de cambios, una descripción de referencia, estado consultable y una vista de revisión antes de guardar el registro."
                ),
                "funcion",
            ),
            41 => (
                "Conservá intactos los registros originales.".into(),
                "restriccion",
            ),
            42 => ("Trabajá sin Node.".into(), "restriccion"),
            43 => ("Hacé un commit por fase.".into(), "proceso"),
            _ => ("Dejá fuera los libros.".into(), "exclusion"),
        };
        if i == 37 {
            pedido.push_str("\nOperación | Datos\n--- | ---\n");
        }
        if (37..=40).contains(&i) {
            pedido.push_str(&format!("{i} | {texto}\n"));
        } else {
            pedido.push_str(&format!("- {texto}\n"));
        }
        requisitos.push(json!({"id":format!("R{i}"), "texto":texto, "tipo":tipo,
            "fragmentos":[format!("F{}", i + if i < 37 { 1 } else { 3 })]}));
    }
    assert!(pedido.len() > 8_000 && pedido.len() < 16_000);
    let revision = json!({"requisitos":requisitos, "contexto":[
        {"id":"F1","motivo":"Descripción del taller"}, {"id":"F38","motivo":"Cabecera de la tabla"},
        {"id":"F39","motivo":"Separador"}
    ]});
    let mut detalles = Vec::new();
    let fases: Vec<_> = (0..4).map(|i| {
        let ids: Vec<_> = requisitos[i * 10..if i == 3 { 42 } else { (i + 1) * 10 }].iter()
            .map(|r| r["id"].clone()).collect();
        let base = json!({"id":format!("fase-{i}"), "titulo":format!("Grupo {i}"), "area":"docs",
            "objetivo":format!("Documentar las fichas del grupo {i}"), "requisitos":ids,
            "depende_de": if i == 0 { vec![] } else { vec![format!("fase-{}", i - 1)] }});
        let mut fase = base.clone();
        fase["archivos"] = json!([format!("docs/grupo-{i}.md")]);
        fase["detalle"] = json!("Fichas de movimientos");
        fase["pasos"] = json!(["Redactá las fichas"]);
        fase["criterios"] = json!(["Todas las fichas incluyen los campos requeridos"]);
        fase["pruebas"] = json!(["Revisá las fichas"]);
        let cobertura: Vec<_> = ids.iter().map(|id| json!({"requisito":id, "criterio":1})).collect();
        detalles.push(json!({"fase":fase,"cobertura":cobertura}));
        base
    }).collect();
    (
        pedido,
        revision,
        json!({"esquema":fases,"dependencias":[]}),
        detalles,
    )
}

fn simulado(data: &Path, respuestas: impl IntoIterator<Item = Value>) -> Simulado<'_> {
    Simulado {
        data,
        respuestas: respuestas.into_iter().map(Ok).collect(),
        instrucciones: Vec::new(),
    }
}

fn contexto(repo: &Path) -> ContextoProyecto {
    ContextoProyecto {
        repo: repo.display().to_string(),
        base_commit: String::new(),
        archivos_codigo: vec![],
        archivos_pruebas: vec![],
        comando_pruebas: None,
        stack_detectado: vec![],
    }
}

#[test]
fn pedido_sintetico_resume_y_crea_un_objetivo_desde_el_plan_guardado() {
    let data = Temporal::nuevo();
    let repo = Temporal::nuevo();
    let ruta = repo.0.as_path();
    for args in [
        &["init"][..],
        &[
            "-c",
            "user.name=Prueba",
            "-c",
            "user.email=prueba@example.test",
            "commit",
            "--allow-empty",
            "-m",
            "Base",
        ][..],
    ] {
        fiber_rs::safe_git::git_seguro(ruta, args).unwrap();
    }
    let head = head_sha(ruta).unwrap();
    let contexto = contexto(ruta);
    let (pedido, revision, esquema, detalles) = caso_sintetico();
    let mut agente = simulado(
        &data.0,
        [revision, esquema]
            .into_iter()
            .chain(detalles[..3].iter().cloned()),
    );
    agente.respuestas.push_back(Err("Interrupción simulada"));
    let r = extraer(&mut agente, control::fragmentar(&pedido)).unwrap();
    assert_eq!(r.respuesta.requisitos.len(), 44);
    let requisitos = &r.respuesta.requisitos;
    let fallido = armar(
        &mut agente,
        requisitos,
        &r.partes,
        &[],
        &contexto,
        ruta,
        |_| {},
    );
    assert!(fallido.unwrap_err().contains("Al detallar la fase 4"));
    let cuarta_consulta = agente.instrucciones.pop().unwrap();
    let mut reanudado = simulado(&data.0, [detalles[3].clone()]);
    let plan = armar(
        &mut reanudado,
        requisitos,
        &r.partes,
        &[],
        &contexto,
        ruta,
        |_| {},
    )
    .unwrap();
    assert_eq!(reanudado.instrucciones, [cuarta_consulta]);
    agente.instrucciones.extend(reanudado.instrucciones);
    for (i, consulta) in agente.instrucciones[2..].iter().enumerate() {
        for (j, requisito) in requisitos[..40].iter().enumerate() {
            assert_eq!(
                consulta.contains(&requisito.texto),
                i == j / 10,
                "fase {i}, requisito {j}"
            );
            assert_eq!(
                consulta.contains(&json!(requisito.id).to_string()),
                i == j / 10
            );
        }
        for requisito in &requisitos[40..] {
            assert!(consulta.contains(&requisito.texto));
        }
    }
    assert!(agente.instrucciones[3].contains("docs/grupo-0.md"));
    assert_eq!(head_sha(ruta).unwrap(), head);
    let bytes_nuevo: Vec<_> = agente.instrucciones.iter().map(String::len).collect();
    let bytes_viejo = vista_fases::instrucciones_plan_con_contexto(&pedido, &[], &contexto)
        .unwrap()
        .len();
    println!(
        "SINTETICO pedido={} requisitos={} viejo={} nuevo={:?} total={}",
        pedido.len(),
        requisitos.len(),
        bytes_viejo,
        bytes_nuevo,
        bytes_nuevo.iter().sum::<usize>()
    );

    let ruta_str = ruta.to_str().unwrap();
    let fases = vista_fases::guardar_plan_instalado(
        &data.0,
        &pedido,
        ruta_str,
        &head,
        &[],
        &plan,
        Some(requisitos),
    )
    .unwrap();
    let clave =
        vista_fases::clave_cache_con_stack(&pedido, ruta_str, &head_sha(ruta).unwrap(), &[]);
    assert_eq!(
        vista_fases::leer_cache_revisado(&data.0, &clave, requisitos).unwrap(),
        Some(fases.clone())
    );
    assert!(
        vista_fases::leer_cache_revisado(&data.0, &clave, &requisitos[1..])
            .unwrap()
            .is_none()
    );
    let plan_guardado = crate::instalador_plan::leer_plan(&data.0, &clave)
        .unwrap()
        .unwrap();
    let listo = vista_fases::preparar_plan_para_crear(
        ruta_str,
        &fases,
        None,
        plan_guardado.dependencias,
        None,
    )
    .unwrap();
    let plantilla = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4(), "titulo":"Inventario",
        "tareas":[{"id":"base", "criterio":"Crear inventario", "variantes":[{"agente":"codex", "manifiesto":{
            "schema":"orchestor.mission/v1", "project":{"id":"inventario","repo":ruta,"base_commit":head},
            "objective":"Crear inventario", "authorized_files":["docs/"],
            "assignments":[{"id":"codex-1","agent":"codex","write_scope":["docs/"]}]
        }}]}]
    })).unwrap();
    let objetivo = fiber_rs::objetivo_fases::crear_por_fases(plantilla, &listo.fases).unwrap();
    assert_eq!(objetivo.tareas.len(), 4);
    let mut anteriores = serde_json::to_value(&objetivo).unwrap();
    for tarea in anteriores["tareas"].as_array_mut().unwrap() {
        tarea
            .pointer_mut("/variantes/0/manifiesto/datos_proyecto/plan_fase")
            .unwrap()
            .as_object_mut()
            .unwrap()
            .remove("requisitos");
    }
    let leido: fiber_rs::objetivos::NuevoObjetivo =
        serde_json::from_value(anteriores.clone()).unwrap();
    assert_eq!(serde_json::to_value(leido).unwrap(), anteriores);
    let mut editadas = listo.fases[1..].to_vec();
    assert!(
        validar_revision_para_crear(&mut editadas, Some(requisitos), None)
            .unwrap_err()
            .contains("R1:")
    );
    let revision = RevisionParaCrear {
        requisitos: requisitos.clone(),
        retirados: listo.fases[0].requisitos.clone(),
    };
    validar_revision_para_crear(&mut editadas, Some(requisitos), Some(&revision)).unwrap();

    assert_eq!(
        objetivo.tareas[0].variantes[0]
            .manifiesto
            .pointer("/datos_proyecto/plan_fase/requisitos/0"),
        Some(&json!("R1"))
    );
}

#[test]
fn omisiones_nombradas_en_los_reintentos_impiden_armar_el_plan() {
    let data = Temporal::nuevo();
    let (pedido, revision, esquema, detalles) = caso_sintetico();
    let mut falta_fragmento = revision.clone();
    falta_fragmento["contexto"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mut agente = simulado(&data.0, [falta_fragmento.clone(), falta_fragmento]);
    let error = extraer(&mut agente, control::fragmentar(&pedido))
        .err()
        .unwrap();
    assert!(error.contains("Al extraer requisitos") && error.contains("F1: El taller"));
    assert!(agente.instrucciones[1].contains("F1: El taller"));
    let r = extraer(
        &mut simulado(&data.0, [revision]),
        control::fragmentar(&pedido),
    )
    .unwrap();
    let mut falta_fase = esquema.clone();
    falta_fase["esquema"][0]["requisitos"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mut agente = simulado(&data.0, [falta_fase.clone(), falta_fase]);
    let error = armar(
        &mut agente,
        &r.respuesta.requisitos,
        &r.partes,
        &[],
        &contexto(&data.0),
        &data.0,
        |_| {},
    )
    .unwrap_err();
    assert!(error.contains("Al armar el esqueleto") && error.contains("R1: Operación-única-01"));
    assert!(agente.instrucciones[1].contains("Requisitos sin fase:\nR1"));
    assert!(agente.instrucciones[1].contains("respuesta completa en el mismo formato"));

    let mut falta_criterio = detalles[0].clone();
    falta_criterio["cobertura"]
        .as_array_mut()
        .unwrap()
        .remove(0);
    let mut agente = simulado(&data.0, [esquema, falta_criterio.clone(), falta_criterio]);
    let error = armar(
        &mut agente,
        &r.respuesta.requisitos,
        &r.partes,
        &[],
        &contexto(&data.0),
        &data.0,
        |_| {},
    )
    .unwrap_err();
    assert!(error.contains("Al detallar la fase 1") && error.contains("R1: Operación-única-01"));
    assert!(
        agente
            .instrucciones
            .last()
            .unwrap()
            .contains("Requisitos sin criterio en la fase fase-0:\nR1")
    );
}

#[test]
fn plan_unido_y_plan_corto_pasan_por_la_misma_validacion() {
    let data = Temporal::nuevo();
    let (pedido, revision, esquema, mut detalles) = caso_sintetico();
    let r = extraer(
        &mut simulado(&data.0, [revision]),
        control::fragmentar(&pedido),
    )
    .unwrap();
    detalles[0]["fase"]["comando_pruebas"] = json!("bun test && false");
    let fases: Vec<_> = detalles.iter().map(|d| d["fase"].clone()).collect();
    let unido = armar(
        &mut simulado(&data.0, [esquema].into_iter().chain(detalles)),
        &r.respuesta.requisitos,
        &r.partes,
        &[],
        &contexto(&data.0),
        &data.0,
        |_| {},
    )
    .unwrap_err();
    let corto = vista_fases::leer_plan_reparado(
        &json!({"fases":fases,"dependencias":[]}).to_string(),
        &data.0,
        None,
    )
    .unwrap_err();
    assert_eq!(unido, format!("En el control final del plan: {corto}"));
}

#[test]
fn rechaza_exclusiones_asignadas_y_posiciones_de_criterio_invalidas() {
    let (pedido, revision, esquema, mut detalles) = caso_sintetico();
    let partes = control::fragmentar(&pedido);
    let r = control::leer_requisitos(&revision.to_string(), &partes.fragmentos).unwrap();
    let mut con_exclusion = esquema.clone();
    con_exclusion["esquema"][0]["requisitos"]
        .as_array_mut()
        .unwrap()
        .push(json!("R44"));
    let error = control::leer_esqueleto(&con_exclusion.to_string(), &r.requisitos).unwrap_err();
    assert!(error.contains("R44 es una exclusión"));
    let esqueleto = control::leer_esqueleto(&esquema.to_string(), &r.requisitos).unwrap();
    detalles[0]["cobertura"][0]["criterio"] = json!(2);
    let error = control::leer_detalle(
        &detalles[0].to_string(),
        &esqueleto.esquema[0],
        &r.requisitos,
    )
    .unwrap_err();
    assert!(error.contains("R1") && error.contains("posición de criterio inexistente 2"));
}

#[test]
fn pedido_corto_valido_invoca_una_vez_con_las_instrucciones_anteriores() {
    let data = Temporal::nuevo();
    let pedido = "Agregá una nota de uso.";
    let respuesta = json!({"fases":[{"id":"1","titulo":"Nota","area":"docs","objetivo":"Explicar el uso",
        "detalle":"Nota de uso","archivos":["uso.md"],"pasos":["Redactar"],"criterios":["Contiene instrucciones"],
        "pruebas":["Leer la nota"],"motivo_fase_unica":"Una nota"}],"dependencias":[]});
    let mut agente = simulado(&data.0, [respuesta]);
    let contexto = contexto(&data.0);
    vista_fases::consultar_plan_corto(pedido, &[], &contexto, |texto| {
        agente.consultar(texto, |t| vista_fases::leer_plan_reparado(t, &data.0, None))
    })
    .unwrap();
    let anterior = format!(
        "{}\nInventario disponible (datos): []\nComando detectado: sin detectar",
        vista_fases::instrucciones_planificacion(pedido)
    );
    assert_eq!(agente.instrucciones, [anterior]);
}
