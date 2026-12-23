use super::*;

fn con_reintento<T>(
    instrucciones: &str, previa: Option<&str>, validar: impl Fn(&str) -> Result<T, String>,
    invocar: impl FnMut(&str) -> Result<(String, Option<String>), String>, memoria: Option<&std::path::Path>,
) -> Result<(T, Option<String>), String> {
    super::con_reintento(instrucciones, previa, validar, invocar, memoria, ModoConsulta::Plan)
        .map(|r| (r.valor, r.modelo))
}

#[test]
fn reintento_incluye_el_error_y_la_respuesta_rechazada() {
    let mut enviadas = Vec::new();
    let (valor, _) = con_reintento(
        "PLANIFICA",
        None,
        |t| if t == "buena" { Ok(t.to_owned()) } else { Err("La fase de integración debe depender del frontend y del backend.".into()) },
        |instrucciones| {
            enviadas.push(instrucciones.to_owned());
            Ok((if enviadas.len() == 1 { "plan \"malo\"" } else { "buena" }.to_owned(), None))
        },
        None,
    ).unwrap();
    assert_eq!(valor, "buena");
    assert_eq!(enviadas.len(), 2);
    assert_eq!(enviadas[0], "PLANIFICA");
    assert!(enviadas[1].starts_with("PLANIFICA"));
    assert!(enviadas[1].contains("debe depender del frontend y del backend"));
    assert!(enviadas[1].contains(r#"plan \"malo\""#));
}

#[test]
fn replantea_25_partidos_y_devuelve_el_motivo_si_el_agente_no_corrige() {
    let fase = |desde, hasta| serde_json::json!({
        "id": format!("partidos-{desde}"), "titulo": "Partidos", "area": "datos",
        "detalle": "Crear las fichas", "archivos": [format!("datos/partidos-{desde}.json")],
        "lote_datos": { "serie": "partidos", "desde": desde, "hasta": hasta, "total": 25, "bytes_estimados": 100_000 }
    });
    let plan = |fases| serde_json::json!({ "dependencias": [], "fases": fases }).to_string();
    let sobredimensionado = plan(vec![fase(1, 25)]);
    let corregido = plan(vec![fase(1, 8), fase(9, 16), fase(17, 24), fase(25, 25)]);
    let instrucciones = instrucciones_planificacion("Crear 25 partidos");
    assert!(instrucciones.contains(fiber_rs::planificacion_fases::REGLA_LOTES));
    let motivo = "«Partidos» prevé 25 entidades. Divide la fase en al menos 4 lotes de hasta 8 entidades cada uno.";
    let (resultado, _) = con_reintento(&instrucciones, None, fiber_rs::plan_stack::leer, |consulta| {
        let respuesta = if consulta == instrucciones {
            sobredimensionado.clone()
        } else {
            assert!(consulta.contains(motivo));
            corregido.clone()
        };
        Ok((respuesta, None))
    }, None).unwrap();
    assert_eq!(resultado.fases.len(), 4);

    let error = con_reintento(&instrucciones, None, fiber_rs::plan_stack::leer, |_| {
        Ok((sobredimensionado.clone(), None))
    }, None).unwrap_err();
    assert!(error.ends_with(motivo), "{error}");
}

#[test]
fn reintento_es_uno_solo_y_acota_la_respuesta() {
    let mut llamadas = 0;
    let error = con_reintento::<()>("p", None, |_| Err("mal".into()), |_| {
        llamadas += 1;
        Ok(("x".repeat(100_000), None))
    }, None).unwrap_err();
    assert_eq!(llamadas, 2);
    assert!(error.contains("tras un reintento: mal"));
    assert!(instrucciones_reintento("p", &"ñ".repeat(100_000), "mal", ModoConsulta::Plan).chars().count() < 17_000);
}

#[test]
fn una_respuesta_rechazada_antes_se_corrige_en_vez_de_empezar_de_cero() {
    let mut enviadas = Vec::new();
    con_reintento("PLANIFICA", Some("plan viejo"),
        |t| if t == "buena" { Ok(()) } else { Err("faltan pruebas".into()) },
        |i| { enviadas.push(i.to_owned()); Ok(("buena".into(), None)) }, None).unwrap();
    assert_eq!(enviadas.len(), 1);
    assert!(enviadas[0].contains("plan viejo") && enviadas[0].contains("faltan pruebas"));
}

#[test]
fn una_respuesta_guardada_valida_no_vuelve_a_consultar_al_agente() {
    let data = tempfile_repo();
    let repo = std::path::Path::new("/repo");
    guardar_respuesta(Some(&ruta_respuesta(&data, repo, "PLANIFICA")), "guardada");
    let valor = consultar_planificador(&data, repo, "ollama", "predeterminada", None, None, "PLANIFICA", ModoConsulta::Otra,
        |t| if t == "guardada" { Ok(t.to_owned()) } else { Err("mal".into()) }).unwrap();
    assert_eq!(valor, "guardada");
    assert_ne!(ruta_respuesta(&data, repo, "PLANIFICA"), ruta_respuesta(&data, repo, "OTRA"));
    let _ = std::fs::remove_dir_all(data);
}

fn fase_para_reintento(id: usize, archivo: &str, comando: &str) -> serde_json::Value {
    serde_json::json!({
        "id": id, "titulo": format!("Fase {id}"), "area": "otro",
        "objetivo": "Implementar", "detalle": "Implementar y probar",
        "pasos": ["Escribir"], "criterios": ["Compila"], "pruebas": ["Verificar"],
        "archivos": [archivo], "comando_pruebas": comando,
        "motivo_fase_unica": "Cambio puntual"
    })
}

#[test]
fn provisiona_cargo_y_repara_bun_sin_reconsultar_al_agente() {
    let repo = tempfile_repo();
    for (archivo, comando, manifiesto) in [
        ("src/lib.rs", "cargo test --offline", None),
        ("servidor/src/lib.rs", "cargo test --offline", None),
        ("src/test.ts", "bun test", Some("package.json")),
        ("web/src/test.ts", "bun test", Some("web/package.json")),
    ] {
        let previa = serde_json::json!({
            "fases": [fase_para_reintento(1, archivo, comando)], "dependencias": []
        }).to_string();
        let (plan, _) = con_reintento("PLANIFICA", Some(&previa),
            |texto| leer_plan_reparado(texto, &repo, None),
            |_| panic!("La respuesta se puede reparar sin consultar al agente"), None).unwrap();
        assert_eq!(plan.fases[0].archivos, std::iter::once(archivo).chain(manifiesto).collect::<Vec<_>>());
        fiber_rs::plan_stack::validar_con_contexto(&plan, &repo, None).unwrap();
    }
    std::fs::remove_dir_all(repo).unwrap();
}

#[test]
fn pide_solo_las_fases_que_cambian_y_acepta_un_plan_completo() {
    let repo = tempfile_repo();
    let fases: Vec<_> = (1..=7).map(|i| fase_para_reintento(i, &format!("src/{i}.rs"), "cargo test --offline")).collect();
    let anterior = serde_json::json!({"fases": fases, "dependencias": []}).to_string();
    let completo = serde_json::json!({"fases": &fases[..6], "dependencias": []}).to_string();
    let mut llamadas = 0;
    let (plan, _) = con_reintento("PLANIFICA", None,
        |texto| leer_plan_reparado(texto, &repo, None), |consulta| {
            llamadas += 1;
            if llamadas == 1 {
                return Ok((anterior.clone(), None));
            }
            assert!(consulta.contains("El plan debe tener entre una y seis fases."));
            assert!(consulta.contains("únicamente las fases que cambian"));
            assert!(consulta.contains("con el mismo id"));
            Ok((completo.clone(), None))
        }, None).unwrap();
    assert_eq!(llamadas, 2);
    assert_eq!(plan.fases.len(), 6);
    std::fs::remove_dir_all(repo).unwrap();
}

#[test]
fn une_la_fase_corregida_y_guarda_el_plan_si_aun_falla() {
    let repo = tempfile_repo();
    let memoria = repo.join("planificacion-respuestas").join("prueba.txt");
    let primera = fase_para_reintento(1, "src/lib.rs", "cargo test --offline");
    let segunda = fase_para_reintento(2, "src/api.rs", "cargo test --offline");
    let mut invalida = primera.clone();
    invalida["criterios"] = serde_json::json!([]);
    let anterior = serde_json::json!({"fases": [invalida, segunda], "dependencias": []}).to_string();

    let mut arreglo = serde_json::json!({"fases": [primera]});
    arreglo["fases"][0]["pruebas"] = serde_json::json!([]);
    let mut llamadas = 0;
    let error = con_reintento("PLANIFICA", None, |texto| leer_plan_reparado(texto, &repo, None), |_| {
        llamadas += 1;
        Ok((if llamadas == 1 { anterior.clone() } else { arreglo.to_string() }, None))
    }, Some(&memoria)).unwrap_err();
    assert_eq!(llamadas, 2);
    assert!(error.starts_with("El agente devolvió una respuesta inválida tras un reintento:"));
    let guardada = std::fs::read_to_string(&memoria).unwrap();
    let guardado: serde_json::Value = serde_json::from_str(&guardada).unwrap();
    assert_eq!(guardado["fases"][0], arreglo["fases"][0]);
    assert_eq!(guardado["fases"][1], segunda);

    let (plan, _) = con_reintento("PLANIFICA", Some(&guardada),
        |texto| leer_plan_reparado(texto, &repo, None),
        |_| Ok((serde_json::json!({"fases": [primera]}).to_string(), None)),
        Some(&memoria)).unwrap();
    assert_eq!(plan.fases.len(), 2);
    assert_eq!(plan.fases[1].archivos, ["src/api.rs"]);
    std::fs::remove_dir_all(repo).unwrap();
}

#[test]
fn instrucciones_declaran_las_reglas_que_se_validan() {
    let texto = instrucciones_planificacion("pedido");
    assert!(texto.contains(fiber_rs::planificacion_fases::REGLAS_DEL_PLAN));
    for regla in ["ruta_captura", "depende_de", "area \"otro\"", "cargo test", "Cargo.toml"] {
        assert!(fiber_rs::planificacion_fases::REGLAS_DEL_PLAN.contains(regla), "{regla}");
    }
}

#[test]
fn stack_swift_se_rechaza_antes_de_invocar_al_agente() {
    let repo = tempfile_repo();
    let stack = [crate::recomendacion_proyecto::CapaStack {
        capa: "frontend".into(), tecnologia: "SwiftUI".into(), motivo: String::new(),
    }];
    assert!(exigir_runner("Una app", &stack, &repo).unwrap_err().contains("no se gastó cuota"));
    assert!(exigir_runner("Una app", &[], &repo).is_ok());
    let _ = std::fs::remove_dir_all(repo);
}

fn tempfile_repo() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("planificador-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn coordinador_devuelve_pregunta_o_fases_con_decisiones() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let (pregunta, fases) = leer_plan_con_decisiones(r#"{"pregunta":"¿Qué plataforma necesitas?"}"#, repo).unwrap();
    assert!(pregunta["pregunta"].is_string());
    assert!(fases.is_none());
    assert!(leer_plan_con_decisiones(r#"{"pregunta":"¿Qué plataforma?","fases":[]}"#, repo).is_err());
    let plan = serde_json::json!({"dependencias": [],
        "decisiones": {"lenguaje":"Rust"},
        "fases": [{
            "id":"a", "titulo":"Pruebas", "area":"pruebas", "detalle":"Cubrir validación",
            "objetivo":"Verificar entrada", "pasos":["Agregar"] , "criterios":["Pasa"],
            "pruebas":["Cargo"], "archivos":["tests/a.rs"], "motivo_fase_unica":"Cambio puntual"
        }]
    });
    let (respuesta, fases) = leer_plan_con_decisiones(&plan.to_string(), repo).unwrap();
    assert_eq!(respuesta["decisiones"]["lenguaje"], "Rust");
    assert_eq!(fases.unwrap()[0].id, "a");
}

#[test]
fn acepta_especificacion_y_pedido_puntual_sin_inflarlo() {
    let puntual = "Corrige el typo de la cabecera.";
    let propuesta = "Objetivo: tienda de accesorios. Público: por confirmar. Precio: por confirmar.";
    for texto in [puntual, propuesta] {
        let respuesta = serde_json::json!({"prompt":texto}).to_string();
        assert_eq!(leer_especificacion(&respuesta, "", false).unwrap().prompt, texto);
    }
    assert!(leer_especificacion(r#"{"prompt":" "}"#, "", false).is_err());
}

#[test]
fn planificador_rechaza_proveedor_y_cuentas_antes_de_acceder_al_repo() {
    assert!(proveedor_planificador("automatico").is_err());
    for agente in ["codex", "claude", "agy"] {
        assert!(proveedor_planificador(agente).is_ok());
        let error = planificar_fases_bloqueante(
            "pedido".into(), "/repo-inexistente".into(),
            std::path::Path::new("/almacen-inexistente"), agente, "../otra", None, None, &[],
        ).unwrap_err();
        assert!(error.contains("ID de cuenta inválido"), "{error}");
        let error = planificar_fases_bloqueante(
            "pedido".into(), "/repo-inexistente".into(),
            std::path::Path::new("/almacen-inexistente"), agente, "inexistente", None, None, &[],
        ).unwrap_err();
        assert!(error.contains("Cuenta no encontrada"), "{error}");
    }
}

#[test]
fn clave_cache_depende_de_prompt_repo_y_head() {
    let base = clave_cache("pedido", "/repo", "head1");
    assert_eq!(base, clave_cache("pedido", "/repo", "head1"));
    assert_ne!(base, clave_cache("otro", "/repo", "head1"));
    assert_ne!(base, clave_cache("pedido", "/otro", "head1"));
    assert_ne!(base, clave_cache("pedido", "/repo", "head2"));
}

#[test]
fn cache_json_se_escribe_y_se_lee_desde_directorio_temporal() {
    let data = std::env::temp_dir().join(format!("fases-cache-{}", uuid::Uuid::new_v4()));
    let fases: Vec<fiber_rs::planificacion_fases::FasePrevista> = serde_json::from_str(r#"[{"id":"a","titulo":"A","area":"backend","detalle":"detalle","archivos":["src/a.rs"]}]"#).unwrap();
    escribir_cache(&data, "pedido", "/repo", "head", &fases).unwrap();
    assert_eq!(
        leer_cache_clave(&data, &clave_cache("pedido", "/repo", "head")).unwrap(),
        Some(fases)
    );
    assert_eq!(
        leer_cache_clave(&data, &clave_cache("otro", "/repo", "head")).unwrap(),
        None
    );
    let _ = std::fs::remove_dir_all(data);
}

#[test]
fn cache_antigua_sin_depende_de_se_sigue_leyendo() {
    let fases: Vec<fiber_rs::planificacion_fases::FasePrevista> = serde_json::from_str(r#"[{"id":"a","titulo":"A","area":"backend","detalle":"detalle","archivos":["src/a.rs"]}]"#).unwrap();
    assert_eq!(fases[0].depende_de, None);
}

#[test]
fn preparacion_del_chat_no_invoca_planificador_en_segundo_plano() {
    let chat = include_str!("chat.rs");
    assert!(!chat.contains("preparar_en_segundo_plano"));
    assert!(!chat.contains("planificar_fases"));
    for confirmado in [None, Some(false)] {
        assert!(crate::coordinador::validar_confirmacion(Some("predeterminada"), confirmado).is_err());
    }
}
