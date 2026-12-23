use super::*;
use serde_json::json;
use std::{collections::VecDeque, fs, path::PathBuf};

struct Temporal(PathBuf);
impl Temporal {
    fn nuevo() -> Self {
        let dir = std::env::temp_dir().join(format!("plan-largo-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn repo() -> Self {
        let repo = Self::nuevo();
        let commit = ["-c", "user.name=Prueba", "-c", "user.email=prueba@example.test", "commit", "--allow-empty", "-m", "Base"];
        for args in [&["init"][..], &commit[..]] {
            fiber_rs::safe_git::git_seguro(&repo.0, args).unwrap();
        }
        repo
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Usa la memoria y los reintentos reales; solo la llamada al agente es simulada.
struct Simulado<'a> {
    data: &'a Path,
    respuestas: VecDeque<Result<String, &'static str>>,
    instrucciones: Vec<String>,
}
impl Consultas for &mut Simulado<'_> {
    fn consultar<T>(
        &mut self,
        texto: &str,
        modo: ModoConsulta,
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<Respuesta<T>, String> {
        let ruta = vista_fases::ruta_respuesta(self.data, Path::new("/repo-simulado"), texto);
        let previa = fs::read_to_string(&ruta).ok();
        vista_fases::con_reintento(
            texto,
            previa.as_deref(),
            validar,
            |consulta| {
                self.instrucciones.push(consulta.into());
                let respuesta = self.respuestas.pop_front().expect("Consulta inesperada");
                respuesta.map(|v| (v, None)).map_err(str::to_owned)
            },
            Some(&ruta),
            modo,
        )
    }
}

fn simulado<const N: usize>(data: &Path, respuestas: [Value; N]) -> Simulado<'_> {
    Simulado {
        data,
        respuestas: respuestas.into_iter().map(|v| Ok(v.to_string())).collect(),
        instrucciones: vec![],
    }
}

const PUNTOS: usize = 44;

/// 40 funciones, una condición, una regla de proceso, una exclusión y la presentación (F1).
fn pedido() -> String {
    let mut pedido = String::from("# Inventario del taller\n\nEl taller organiza insumos.\n\n## Operaciones\n");
    for i in 2..=PUNTOS {
        pedido.push_str(&match i {
            42 => "- Conservá intactos los registros originales.\n".to_owned(),
            43 => "- Hacé un commit por fase.\n".into(),
            44 => "- Dejá fuera los libros.\n".into(),
            _ => format!("- Operación-única-{i:02}: registrá el movimiento {i} con identificador, fecha, cantidad y ubicación. La ficha incluye historial de cambios, descripción, estado consultable y una vista de revisión antes de guardar.\n"),
        });
    }
    assert!(pedido.len() > fiber_rs::requisitos_plan::UMBRAL_PLAN_POR_PARTES);
    pedido
}

/// Cuatro fases encadenadas con once puntos cada una; `olvidados` no se citan ni se declaran fuera.
fn plan(olvidados: &[usize]) -> Value {
    let fases: Vec<_> = (0..4)
        .map(|i| {
            json!({"id":format!("fase-{i}"), "titulo":format!("Grupo {i}"), "area":"docs",
                "objetivo":format!("Documentar el grupo {i}"), "detalle":"Fichas", "archivos":[format!("docs/grupo-{i}.md")],
                "pasos":["Redactá las fichas"], "criterios":["Incluyen los campos","Se pueden consultar"],
                "pruebas":["Revisá las fichas"],
                "depende_de": if i == 0 { vec![] } else { vec![format!("fase-{}", i - 1)] }})
        })
        .collect();
    let mut cobertura = json!({});
    for n in (2..=42).filter(|n| !olvidados.contains(n)) {
        let fase = &mut cobertura[format!("fase-{}", (n - 2) / 11)];
        let citas = &mut fase[if n % 2 == 0 { "1" } else { "2" }];
        if citas.is_null() {
            *citas = json!([]);
        }
        citas.as_array_mut().unwrap().push(json!(n));
    }
    json!({"fases":fases, "dependencias":[], "cobertura":cobertura, "fuera":[
        {"puntos":[1],"tipo":"contexto","motivo":"Presenta el taller"},
        {"puntos":[43],"tipo":"proceso","motivo":"Orden de trabajo"},
        {"puntos":[44],"tipo":"exclusion","motivo":"No se hace"}]})
}

fn agregados() -> Value {
    json!({"agregados":[{"fase":"fase-0","criterios":["Registra los movimientos olvidados"],
            "pasos":["Agregá los movimientos"],"pruebas":["Buscalos"],"archivos":["docs/olvidados.md"]}],
        "cobertura":{"fase-0":{"3":[5,6]},"fase-1":{"2":[20]}}, "fuera":[]})
}

fn planificar_simulado(agente: &mut Simulado, repo: &Path, pedido: &str) -> Result<PlanRevisable, String> {
    let data = agente.data.to_owned();
    planificar_con(agente, &data, repo, pedido, &[], None, |_| {})
}

fn pendientes(plan: &PlanRevisable, pedido: &str) -> Vec<String> {
    let cobertura = plan.cobertura.as_ref().unwrap();
    control::sin_cubrir(&control::fragmentar(pedido), &plan.fases, &control::ids_fuera(&cobertura.resultado.fuera))
        .into_iter()
        .map(|f| f.id.clone())
        .collect()
}

#[test]
fn con_todo_cubierto_usa_una_consulta_y_reabrir_no_usa_ninguna() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut agente = simulado(&data.0, [plan(&[])]);
    let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(agente.instrucciones.len(), 1);
    assert!(pendientes(&listo, &pedido).is_empty());
    let cobertura = listo.cobertura.unwrap();
    assert_eq!(cobertura.puntos.len(), PUNTOS);
    assert_eq!(cobertura.resultado.fuera.len(), 3);
    for i in (2..=41).chain([42]) {
        let texto = control::fragmentar(&pedido).fragmentos[i - 1].texto.clone();
        assert_eq!(agente.instrucciones[0].matches(texto.trim()).count(), 1, "punto {i}");
    }
    let otra = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(otra.fases, listo.fases);
    assert_eq!(agente.instrucciones.len(), 1);
}

#[test]
fn puntos_olvidados_usan_una_consulta_corta_que_no_repite_el_pedido() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut agente = simulado(&data.0, [plan(&[5, 6, 20]), agregados()]);
    let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert!(pendientes(&listo, &pedido).is_empty());
    let [primera, segunda] = &agente.instrucciones[..] else { panic!("Se esperaban dos consultas") };
    for i in 2..=41 {
        assert!(primera.contains(&format!("Operación-única-{i:02}")));
        assert_eq!(segunda.contains(&format!("Operación-única-{i:02}")), [5, 6, 20].contains(&i), "punto {i}");
    }
    assert!(segunda.contains("## Operaciones") && segunda.len() < primera.len() / 3);
    assert!(!segunda.contains("Redactá las fichas") && !segunda.contains("El taller organiza"));

    // Lo que ya estaba queda igual y los agregados van al final.
    let original = vista_fases::leer_plan_reparado(&plan(&[]).to_string(), &repo.0, None).unwrap();
    for (fase, antes) in listo.fases.iter().zip(&original.fases) {
        assert!(fase.criterios.starts_with(&antes.criterios) && fase.pasos.starts_with(&antes.pasos));
        assert!(fase.pruebas.starts_with(&antes.pruebas) && fase.archivos.starts_with(&antes.archivos));
        assert_eq!((&fase.titulo, &fase.area, &fase.depende_de), (&antes.titulo, &antes.area, &antes.depende_de));
    }
    assert_eq!(listo.fases[0].criterios.len(), 3);
    assert_eq!(listo.fases[1].criterios, original.fases[1].criterios);
}

#[test]
fn la_correccion_cuenta_como_segunda_y_nunca_hay_una_tercera() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut invalida = plan(&[]);
    invalida["fases"][0]["criterios"] = json!([]);
    // La corrección cambia una sola fase y olvida dos puntos.
    let mut arreglo = plan(&[5, 6]);
    arreglo["fases"] = json!([arreglo["fases"][0]]);
    arreglo["cobertura"] = json!({"fase-0": arreglo["cobertura"]["fase-0"]});
    arreglo.as_object_mut().unwrap().retain(|k, _| k == "fases" || k == "cobertura");
    let mut agente = simulado(&data.0, [invalida, arreglo]);
    let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(agente.instrucciones.len(), 2);
    assert!(agente.instrucciones[1].contains("Incluye también `cobertura`"));
    assert_eq!(listo.fases.len(), 4);
    assert_eq!(pendientes(&listo, &pedido), ["F5", "F6"]);

    // Aunque se pierda el plan guardado, la respuesta corregida no abre otra consulta.
    fs::remove_dir_all(data.0.join("fases-previstas")).unwrap();
    fs::remove_dir_all(data.0.join("planes-dependencias")).unwrap();
    let otra = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(pendientes(&otra, &pedido), ["F5", "F6"]);
    assert_eq!(agente.instrucciones.len(), 2);
}

#[test]
fn dos_respuestas_invalidas_dan_error_y_reintentar_parte_de_la_guardada() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut sin_citas = plan(&[]);
    sin_citas.as_object_mut().unwrap().remove("cobertura");
    let mut agente = simulado(&data.0, [sin_citas.clone(), sin_citas.clone(), sin_citas]);
    let error = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap_err();
    assert!(error.contains("Falta el campo cobertura"), "{error}");
    assert_eq!(agente.instrucciones.len(), 2);
    planificar_simulado(&mut agente, &repo.0, &pedido).unwrap_err();
    assert_eq!(agente.instrucciones.len(), 3, "un reintento de la persona usa una sola consulta");
    assert!(agente.instrucciones[2].contains("Respuesta rechazada"));
}

#[test]
fn si_la_segunda_no_sirve_el_plan_queda_utilizable_y_reabrir_no_consulta() {
    for segunda in [Err("Sin cuota"), Ok("no es JSON".to_owned()), Ok(json!({"cobertura":{"fase-9":{"1":[5]}}}).to_string())] {
        let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
        let con_aviso = !segunda.as_ref().is_ok_and(|s| s.starts_with('{'));
        let mut agente = simulado(&data.0, [plan(&[5, 6])]);
        agente.respuestas.push_back(segunda);
        let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
        assert_eq!(listo.fases.len(), 4);
        assert_eq!(pendientes(&listo, &pedido), ["F5", "F6"]);
        assert_eq!(listo.cobertura.as_ref().unwrap().resultado.aviso.is_some(), con_aviso);
        let otra = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
        assert_eq!(pendientes(&otra, &pedido), ["F5", "F6"]);
        assert_eq!(agente.instrucciones.len(), 2);
    }
}

#[test]
fn agregados_que_incumplen_las_reglas_no_tocan_el_plan() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    for archivo in ["../fuera.md", "package.json", "docs/*.md"] {
        let mut mala = agregados();
        mala["agregados"][0]["archivos"] = json!([archivo]);
        let partes = control::fragmentar(&pedido);
        let otra_data = data.0.join(archivo.replace(['/', '.', '*'], "-"));
        let mut agente = simulado(&otra_data, [plan(&[5, 6, 20]), mala]);
        let listo = planificar_con(&mut agente, &otra_data, &repo.0, &pedido, &[], None, |_| {}).unwrap();
        assert_eq!(listo.fases[0].criterios.len(), 2, "{archivo}");
        assert_eq!(listo.fases[0].archivos, ["docs/grupo-0.md"]);
        assert_eq!(pendientes(&listo, &pedido), ["F5", "F6"]);
        assert_eq!(partes.puntos().count(), PUNTOS);
    }
}

#[test]
fn un_plan_sin_instalar_se_retoma_sin_consultar_y_el_formato_anterior_se_ignora() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let head = head_sha(&repo.0).unwrap();
    let clave = vista_fases::clave_cache_con_stack(&pedido, repo.0.to_str().unwrap(), &head, &[]);
    let cache = vista_fases::ruta_cache(&data.0, &clave);
    fs::create_dir_all(cache.parent().unwrap()).unwrap();
    let anterior = json!({"plan":{"fases":plan(&[])["fases"],"dependencias":[]},
        "requisitos":[{"id":"R1","texto":"Exportar","tipo":"funcion","fragmentos":["F1"]}]});
    fs::write(&cache, anterior.to_string()).unwrap();
    assert!(vista_fases::leer_cache_revisado(&data.0, &clave).unwrap().is_none());
    let mut agente = simulado(&data.0, [plan(&[])]);
    let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(agente.instrucciones.len(), 1);

    // Como si la instalación hubiera fallado después de aceptar el plan.
    fs::remove_file(&cache).unwrap();
    fs::remove_dir_all(data.0.join("planificacion-respuestas")).unwrap();
    let otra = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    assert_eq!(otra.fases, listo.fases);
    assert_eq!(agente.instrucciones.len(), 1);
    assert!(cache.is_file());
}

#[test]
fn la_creacion_rechaza_puntos_sin_resolver_y_no_manda_las_citas_a_las_fases() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut agente = simulado(&data.0, [plan(&[5]), json!({})]);
    let listo = planificar_simulado(&mut agente, &repo.0, &pedido).unwrap();
    let cobertura = listo.cobertura.unwrap().resultado;
    let ruta = repo.0.to_str().unwrap();
    let mut preparado = vista_fases::preparar_plan_para_crear(ruta, &listo.fases, None, vec![], None).unwrap();
    let revision = |retirados: &[&str]| -> RevisionPuntos {
        serde_json::from_value(json!({"fuera":["F1","F43","F44"],"retirados":retirados})).unwrap()
    };
    let error = validar_revision_para_crear(&pedido, &mut preparado.fases, Some(&cobertura), None).unwrap_err();
    assert!(error.contains("sin resolver") && error.contains("F5: - Operación-única-05"));
    assert!(validar_revision_para_crear(&pedido, &mut preparado.fases[1..], Some(&cobertura), Some(revision(&["F5"]))).is_err());
    validar_revision_para_crear(&pedido, &mut preparado.fases, Some(&cobertura), Some(revision(&["F5"]))).unwrap();

    let plantilla = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4(), "titulo":"Inventario",
        "tareas":[{"id":"base", "criterio":"Crear inventario", "variantes":[{"agente":"codex", "manifiesto":{
            "schema":"orchestor.mission/v1", "project":{"id":"inventario","repo":ruta,"base_commit":head_sha(&repo.0).unwrap()},
            "objective":"Crear inventario", "authorized_files":["docs/"],
            "assignments":[{"id":"codex-1","agent":"codex","write_scope":["docs/"]}]
        }}]}]
    })).unwrap();
    let objetivo = fiber_rs::objetivo_fases::crear_por_fases(plantilla, &preparado.fases).unwrap();
    assert_eq!(objetivo.tareas.len(), 4);
    assert!(!serde_json::to_string(&objetivo).unwrap().contains("cubre"));
}

#[test]
fn los_datos_del_proyecto_llegan_con_el_plan_y_nunca_lo_invalidan() {
    let (data, repo, pedido) = (Temporal::nuevo(), Temporal::repo(), pedido());
    let mut respuesta = plan(&[]);
    respuesta["tipo_proyecto"] = json!("app_escritorio");
    respuesta["palabras_skills"] = json!(["inventario", "https://malo.test"]);
    respuesta["datos_faltantes"] = json!([{"clave":"moneda","pregunta":"¿Qué moneda usa?","obligatorio":true,"fase":"fase-1"}]);
    let mut agente = simulado(&data.0, [respuesta]);
    let listo = planificar_con(&mut agente, &data.0, &repo.0, &pedido, &[], Some(false), |_| {}).unwrap();
    let datos = listo.cobertura.unwrap().resultado.datos.unwrap();
    assert_eq!(datos.tipo_proyecto.as_deref(), Some("app_escritorio"));
    assert_eq!(datos.palabras_skills, ["inventario"]);
    let preguntas: Vec<_> = datos.datos_faltantes.iter().map(|d| (d.clave.as_str(), d.fase.as_deref())).collect();
    assert_eq!(preguntas, [("nombre_negocio", None), ("moneda", Some("fase-1"))]);
    assert!(agente.instrucciones[0].contains("datos_faltantes") && agente.instrucciones[0].contains("no hay un stack elegido"));

    let mut raros = plan(&[]);
    raros["tipo_proyecto"] = json!(4);
    raros["datos_faltantes"] = json!("nada");
    let otra = Temporal::nuevo();
    let mut agente = simulado(&otra.0, [raros]);
    planificar_con(&mut agente, &otra.0, &repo.0, &pedido, &[], Some(true), |_| {}).unwrap();
    assert_eq!(agente.instrucciones.len(), 1);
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
        (&mut agente).consultar(texto, ModoConsulta::Plan, |t| vista_fases::leer_plan_reparado(t, &data.0, None))
    })
    .unwrap();
    let anterior = format!(
        "{}\nInventario disponible (datos): []\nComando detectado: sin detectar",
        vista_fases::instrucciones_planificacion(pedido)
    );
    assert_eq!(agente.instrucciones, [anterior]);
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

/// Bytes de instrucciones con un pedido real, sin consultar a nadie:
/// `QUIMERA_PEDIDO_MEDICION=/ruta/PEDIDO.md cargo test medir_un_pedido -- --ignored --nocapture`
#[test]
#[ignore]
fn medir_un_pedido() {
    let pedido = fs::read_to_string(std::env::var("QUIMERA_PEDIDO_MEDICION").unwrap()).unwrap();
    let pedido = pedido.trim();
    let partes = control::fragmentar(pedido);
    let contexto = contexto(Path::new("/repo"));
    let corto = vista_fases::instrucciones_plan_con_contexto(pedido, &[], &contexto).unwrap().len();
    let primera = instrucciones_plan(&partes, &[], &contexto, false).unwrap().len();
    let con_datos = instrucciones_plan(&partes, &[], &contexto, true).unwrap().len();
    let puntos: Vec<_> = partes.puntos().collect();
    let faltan: Vec<_> = (1..=4).map(|i| puntos[puntos.len() * i / 5]).collect();
    let fases = fases_medicion();
    let segunda = control::instrucciones_agregados(&partes, &faltan, &fases).len();
    println!(
        "pedido={} puntos={} plan_sin_cobertura={corto} primera={primera} primera_con_datos={con_datos} segunda_4_puntos={segunda} fases_json={}",
        pedido.len(), puntos.len(), serde_json::to_string(&fases).unwrap().len(),
    );
}

/// Seis fases de tamaño verosímil: ocho criterios y diez archivos cada una.
fn fases_medicion() -> Vec<FasePrevista> {
    let lista = |n: usize, texto: &str| (1..=n).map(|i| format!("{texto} {i}")).collect::<Vec<_>>();
    (1..=6)
        .map(|i| FasePrevista {
            id: format!("fase-{i}"),
            titulo: format!("Fase {i}: lectura, medición y pantallas"),
            area: "otro".into(),
            objetivo: "Entregar la función completa con sus pruebas y sin modificar los archivos originales del modpack".into(),
            detalle: "Implementa la función con datos reales y pruebas propias.".into(),
            pasos: lista(7, "Implementar y conectar la parte correspondiente de la función, paso"),
            criterios: lista(8, "El resultado coincide con los archivos de prueba y los originales quedan idénticos, caso"),
            pruebas: lista(4, "Prueba automática con archivos pequeños creados para el proyecto, caso"),
            archivos: (1..=10).map(|a| format!("src-tauri/src/fase_{i}/modulo_{a}.rs")).collect(),
            ..Default::default()
        })
        .collect()
}
