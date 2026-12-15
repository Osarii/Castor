use super::*;

#[test]
fn lee_plan_detallado_y_conserva_compatibilidad_con_cache_antigua() {
    let anterior = r#"[{"id":"a","titulo":"API","area":"backend","detalle":"Salud","archivos":["server.ts"]}]"#;
    let mut fases = validar_fases(anterior).unwrap();
    assert!(fases[0].pasos.is_empty());
    assert!(validar_plan_nuevo(&fases).is_err());
    fases[0].objetivo = "Exponer el estado del servidor".into();
    fases[0].pasos = vec!["Responder GET".into()];
    fases[0].pruebas = vec!["Ejecutar prueba de estado".into()];
    fases[0].criterios = vec!["Devuelve 200".into()];
    fases[0].endpoints = vec!["/api/salud".into()];
    fases[0].motivo_fase_unica = Some("La ruta se resuelve con una línea.".into());
    let json = serde_json::to_string(&fases).unwrap();
    assert_eq!(validar_fases(&json).unwrap(), fases);
    assert!(validar_detalle(&fases).is_ok());
    assert!(validar_fases(&json.replace("/api/salud", "//externo/salud")).unwrap()[0].endpoints.is_empty());
}

#[test]
fn normaliza_rutas_locales_y_descarta_externas_o_invalidas() {
    assert_eq!(normalizar_ruta_local("GET /api/campanas").as_deref(), Some("/api/campanas"));
    assert_eq!(normalizar_ruta_local("post /api/campanas/:id").as_deref(), Some("/api/campanas/1"));
    assert_eq!(normalizar_ruta_local("PUT /api/campanas/{id}/items/{item_id}").as_deref(), Some("/api/campanas/1/items/1"));
    assert_eq!(normalizar_ruta_local("PATCH /api/x?pagina=1#top").as_deref(), Some("/api/x"));
    assert_eq!(normalizar_ruta_local("DELETE http://localhost:3000/api/campanas/:id?forzar=1").as_deref(), Some("/api/campanas/1"));
    assert_eq!(normalizar_ruta_local("https://localhost/api/salud").as_deref(), Some("/api/salud"));
    assert_eq!(normalizar_ruta_local("http://127.0.0.1:8080/api/salud?v=2").as_deref(), Some("/api/salud"));
    assert_eq!(normalizar_ruta_local("127.0.0.1:3000/panel#resumen").as_deref(), Some("/panel"));
    assert_eq!(normalizar_ruta_local("http://localhost:3000").as_deref(), Some("/"));
    assert_eq!(normalizar_ruta_local("http://localhost:3000?tab=1").as_deref(), Some("/"));

    for invalida in [
        "",
        "   ",
        "?pagina=1",
        "//externo/salud",
        "https://api.externo.com/api/salud",
        "http://localhost.externo.com/api/salud",
        "http://localhost:abc/api/salud",
        "http://localhost:3000//externo/salud",
        "/api/../secreto",
        "/api/con espacio",
        "GET https://externo.com/api",
        "sin-barra",
    ] {
        assert_eq!(normalizar_ruta_local(invalida), None, "debía descartarse: {invalida}");
    }
}

#[test]
fn validar_fases_normaliza_y_descarta_rutas_sin_fallar_el_plan() {
    let entrada = r#"[
      {
        "id":"api",
        "titulo":"API",
        "area":"backend",
        "detalle":"Endpoints",
        "archivos":["backend/server.ts"],
        "endpoints":[
          "GET /api/campanas",
          "POST /api/campanas/:id",
          "PUT /api/campanas/{id}?activo=1",
          "http://localhost:3000/api/salud#ok",
          "https://externo.com/api/malo",
          "/api/../secreto",
          "//externo/salud"
        ]
      },
      {
        "id":"ui",
        "titulo":"Interfaz",
        "area":"frontend",
        "detalle":"Vista",
        "archivos":["frontend/index.html"],
        "ruta_captura":"GET http://127.0.0.1:5173/campanas/:id?vista=lista#inicio"
      },
      {
        "id":"api_invalida",
        "titulo":"API externa",
        "area":"backend",
        "detalle":"Solo inválidas",
        "archivos":["backend/otra.ts"],
        "endpoints":["https://externo.com/x", "//externo/y"]
      }
    ]"#;
    let fases = validar_fases(entrada).unwrap();
    assert_eq!(fases[0].endpoints, vec!["/api/campanas", "/api/campanas/1", "/api/salud"]);
    assert_eq!(fases[1].ruta_captura.as_deref(), Some("/campanas/1"));
    assert!(fases[2].endpoints.is_empty());
}

#[test]
fn separa_api_interfaz_e_integracion_con_dependencias() {
    let entrada = r#"[
      {"id":"api","titulo":"API","area":"backend","detalle":"Salud","objetivo":"Exponer salud","pasos":["Crear ruta"],"criterios":["200"],"pruebas":["Prueba de ruta"],"archivos":["backend/server.ts"],"depende_de":[],"endpoints":["/api/salud"]},
      {"id":"ui","titulo":"Interfaz","area":"frontend","detalle":"Pantalla","objetivo":"Mostrar estado","pasos":["Construir vista"],"criterios":["Vista visible"],"pruebas":["Prueba de vista"],"archivos":["frontend/index.html"],"depende_de":[],"ruta_captura":"/"},
      {"id":"union","titulo":"Conexión","area":"integracion","detalle":"Cliente","objetivo":"Consultar la API","pasos":["Conectar el cliente"],"criterios":["Estado visible"],"pruebas":["Prueba de integración"],"archivos":["clientes/salud.ts"],"depende_de":["api","ui"],"ruta_captura":"/"}
    ]"#;
    let fases = validar_fases(entrada).unwrap();
    assert!(validar_detalle(&fases).is_ok());
    assert!(validar_detalle(&fases[..2]).is_err());
    let mezclado = entrada.replace("\"backend/server.ts\"", "\"backend/server.ts\",\"frontend/otra.html\"");
    assert!(validar_detalle(&validar_fases(&mezclado).unwrap()).is_err());
    let mezclado = entrada.replace("\"frontend/index.html\"", "\"frontend/index.html\",\"server.ts\"");
    assert!(validar_detalle(&validar_fases(&mezclado).unwrap()).is_err());
    let compartido = entrada.replace("\"backend/server.ts\"", "\"backend/server.ts\",\"package.json\"")
        .replace("\"frontend/index.html\"", "\"frontend/index.html\",\"package.json\"");
    assert!(validar_detalle(&validar_fases(&compartido).unwrap()).is_ok());
}
#[test]
fn valida_estructura_y_rechaza_array_vacio() {
    let ok = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]},{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}]"#;
    assert_eq!(validar_fases(ok).unwrap().len(), 2);
    assert!(validar_fases("[]").is_err());
    assert!(
        validar_fases(&ok.replace("src/lib.rs", "../secreto")).unwrap()[0]
            .archivos
            .is_empty()
    );
}

#[test]
fn normaliza_campos_informativos_y_rutas() {
    let entrada = r#"[{"id":"1","titulo":"Base","area":"infra","detalle":"Una sola frase.","archivos":["", "/etc/passwd", "../secreto", "src/*.rs", "src/**", "src/lib.rs"]}]"#;
    let fase = &validar_fases(entrada).unwrap()[0];
    assert_eq!(fase.area, "otro");
    assert_eq!(fase.detalle, "Una sola frase.");
    assert_eq!(fase.archivos, ["src/"]);
}

#[test]
fn compacta_directorios_sin_confundir_prefijos_de_nombres() {
    let entrada = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"","archivos":["src/a.ts","src/","src/sub/b.ts","src2/a.ts","LEEME.md","LEEME.md"]}]"#;
    assert_eq!(validar_fases(entrada).unwrap()[0].archivos, ["LEEME.md", "src/", "src2/a.ts"]);
}

#[test]
fn permite_archivos_vacios_y_trunca_detalle_largo() {
    let entrada = format!(
        r#"[{{"id":"1","titulo":"Base","area":"otro","detalle":"{}","archivos":[]}}]"#,
        "a".repeat(601)
    );
    let fase = &validar_fases(&entrada).unwrap()[0];
    assert_eq!(fase.detalle.chars().count(), 600);
    assert!(fase.archivos.is_empty());
}

#[test]
fn rechaza_solo_campos_obligatorios_ausentes_o_json_invalido() {
    for entrada in [
        r#"[{"titulo":"Base","area":"otro","detalle":"","archivos":[]}]"#,
        r#"[{"id":"1","area":"otro","detalle":"","archivos":[]}]"#,
        "no json",
    ] {
        assert!(validar_fases(entrada).is_err());
    }
}

fn fases_con_id(id: &str) -> String {
    format!(
        r#"[{{"id":{id},"titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]}},{{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}}]"#
    )
}

#[test]
fn acepta_id_numerico() {
    assert_eq!(validar_fases(&fases_con_id("1")).unwrap()[0].id, "1");
}

#[test]
fn acepta_bloque_markdown() {
    let entrada = format!("```json\n{}\n```", fases_con_id("\"1\""));
    assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
}

#[test]
fn acepta_texto_alrededor_del_array() {
    let entrada = format!("Resultado del agente:\n{}\nFin.", fases_con_id("\"1\""));
    assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
}

fn fase(id: &str, archivos: &[&str], depende_de: Option<Vec<&str>>) -> String {
    let mut value = serde_json::json!({"id":id,"titulo":id,"area":"otro","detalle":"x","archivos":archivos});
    if let Some(deps) = depende_de {
        value["depende_de"] = serde_json::json!(deps);
    }
    value.to_string()
}

#[test]
fn rechaza_ciclo_e_id_inexistente() {
    assert!(validar_fases(&format!(
        "[{},{}]",
        fase("a", &["a.rs"], Some(vec!["b"])),
        fase("b", &["b.rs"], Some(vec!["a"]))
    ))
    .unwrap_err()
    .contains("ciclo"));
    assert!(validar_fases(&format!(
        "[{}]",
        fase("a", &["a.rs"], Some(vec!["fantasma"]))
    ))
    .unwrap_err()
    .contains("inexistente"));
}

#[test]
fn rechaza_ids_duplicados_dependencia_repetida_y_archivos_independientes_compartidos() {
    assert!(validar_fases(&format!(
        "[{},{}]",
        fase("a", &["a.rs"], None),
        fase("a", &["b.rs"], None)
    ))
    .unwrap_err()
    .contains("duplicados"));
    assert!(validar_fases(&format!(
        "[{},{}]",
        fase("a", &["a.rs"], None),
        fase("b", &["b.rs"], Some(vec!["a", "a"]))
    ))
    .unwrap_err()
    .contains("repite"));
    let e = validar_fases(&format!(
        "[{},{}]",
        fase("a", &["shared.rs"], Some(vec![])),
        fase("b", &["shared.rs"], Some(vec![]))
    ))
    .unwrap_err();
    assert!(e.contains("a") && e.contains("b") && e.contains("shared.rs"));
}

#[test]
fn ausencia_de_dependencias_preserva_cadena_y_compartir_archivo_en_secuencia_es_valido() {
    let fases = validar_fases(&format!(
        "[{},{}]",
        fase("a", &["shared.rs"], None),
        fase("b", &["shared.rs"], None)
    ))
    .unwrap();
    assert_eq!(fases[0].depende_de, None);
    assert_eq!(fases[1].depende_de, None);
}

#[test]
fn acepta_ene_y_acentos_en_rutas_locales_y_codifica_url() {
    for valida in [
        "/api/campañas",
        "/api/categorías/1",
        "/pingüino",
        "/API/Ñandú/ÁÉÍÓÚ/Ü",
    ] {
        assert!(ruta_local(valida), "debía aceptarse: {valida}");
        assert_eq!(normalizar_ruta_local(valida).as_deref(), Some(valida));
    }
    assert_eq!(
        normalizar_ruta_local("GET /api/campañas/:id?activo=1").as_deref(),
        Some("/api/campañas/1")
    );
    assert_eq!(
        normalizar_ruta_local("http://localhost:3000/api/categorías/{categoría_id}#top").as_deref(),
        Some("/api/categorías/1")
    );
    for invalida in [
        "/api/a b",
        "//externo",
        "/api/../x",
        "/api/campañas?x=1",
        "/api/campañas#top",
        "/api/\"campañas\"",
        "/api/'campañas'",
    ] {
        assert!(!ruta_local(invalida), "debía rechazarse: {invalida}");
    }
    assert_eq!(codificar_ruta_url("/api/salud"), "/api/salud");
    assert_eq!(codificar_ruta_url("/api/campañas"), "/api/campa%C3%B1as");
    assert_eq!(codificar_ruta_url("/api/categorías/1"), "/api/categor%C3%ADas/1");
    assert_eq!(codificar_ruta_url("/pingüino"), "/ping%C3%BCino");
}

#[test]
fn repo_vacio_exige_comando_pruebas_y_config_en_fase_o_dependencia() {
    let dir = std::env::temp_dir().join(format!("fiber-plan-vacio-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();

    let base_fase = |id: &str, area: &str, archivos: Vec<&str>, cmd: Option<&str>, deps: Option<Vec<&str>>| FasePrevista {
        id: id.into(),
        titulo: format!("Fase {id}"),
        area: area.into(),
        detalle: "detalle".into(),
        archivos: archivos.into_iter().map(str::to_owned).collect(),
        depende_de: deps.map(|d| d.into_iter().map(str::to_owned).collect()),
        objetivo: "Objetivo claro".into(),
        pasos: vec!["Paso 1".into()],
        criterios: vec!["Criterio 1".into()],
        pruebas: vec!["Prueba 1".into()],
        comando_pruebas: cmd.map(str::to_owned),
        motivo_fase_unica: Some("Cambio único".into()),
        ..FasePrevista::default()
    };

    // Repo vacío + fase sin comando -> falla
    let sin_cmd = vec![base_fase("1", "backend", vec!["backend/app.py", "tests/test_app.py"], None, Some(vec![]))];
    let err = validar_detalle_con_contexto(&sin_cmd, Some(&dir), None).unwrap_err();
    assert!(err.contains("comando_pruebas"), "{err}");

    // Repo vacío + fase con python3 -m pytest -> pasa
    let con_pytest = vec![base_fase("1", "backend", vec!["backend/app.py", "tests/test_app.py"], Some("python3 -m pytest"), Some(vec![]))];
    assert!(validar_detalle_con_contexto(&con_pytest, Some(&dir), None).is_ok());

    // Comando con && -> rechazado
    let con_shell = vec![base_fase("1", "backend", vec!["backend/app.py"], Some("python3 -m pytest && echo x"), Some(vec![]))];
    assert!(validar_detalle_con_contexto(&con_shell, Some(&dir), None).is_err());

    // cargo test sin Cargo.toml en repo ni en archivos -> falla
    let sin_cargo_toml = vec![base_fase("1", "backend", vec!["src/lib.rs"], Some("cargo test --offline"), Some(vec![]))];
    let err = validar_detalle_con_contexto(&sin_cargo_toml, Some(&dir), None).unwrap_err();
    assert!(err.contains("Cargo.toml"), "{err}");

    // Cargo.toml en fase de la que depende -> pasa
    let mut f1 = base_fase("1", "datos", vec!["Cargo.toml", "src/schema.rs"], Some("cargo test --offline"), Some(vec![]));
    f1.motivo_fase_unica = None;
    let mut f2 = base_fase("2", "backend", vec!["src/api.rs"], Some("cargo test --offline"), Some(vec!["1"]));
    f2.motivo_fase_unica = None;
    assert!(validar_detalle_con_contexto(&[f1, f2], Some(&dir), None).is_ok());

    // Fase docs sin comando en repo vacío -> pasa
    let docs = vec![base_fase("1", "docs", vec!["docs/guia.md"], None, Some(vec![]))];
    assert!(validar_detalle_con_contexto(&docs, Some(&dir), None).is_ok());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn rechaza_entregables_sin_definir_y_acepta_crear_tickets_completos() {
    let base = FasePrevista {
        id: "datos".into(), titulo: "Crear los tickets".into(), area: "datos".into(),
        objetivo: "Crear 10 tickets de soporte realistas; la persona eligió que Quimera lo decida".into(),
        detalle: "Guardar los 10 tickets en public/datos/tickets.json".into(),
        archivos: vec!["public/datos/tickets.json".into(), "tests/tickets.test.ts".into()],
        pasos: vec!["Crear asunto, solicitante, prioridad, estado y detalle de cada ticket".into()],
        criterios: vec!["Exactamente 10 tickets sin repetirse, campos completos, identificadores únicos, tres opciones distintas y una sola correcta por ticket".into()],
        pruebas: vec!["Comprobar cantidad, campos, unicidad y una sola solución correcta".into()],
        motivo_fase_unica: Some("Solo crear los datos".into()),
        ..FasePrevista::default()
    };
    assert!(validar_detalle(&[base.clone()]).is_ok());
    for marca in ["por confirmar", "PENDIENTE DE CONFIRMACIÓN", "por\nconfirmar"] {
        for campo in 0..6 {
            let mut fase = base.clone();
            match campo {
                0 => fase.detalle = marca.into(), 1 => fase.objetivo = marca.into(),
                2 => fase.titulo = marca.into(), 3 => fase.pasos.push(marca.into()),
                4 => fase.criterios.push(marca.into()), _ => fase.pruebas.push(marca.into()),
            }
            assert!(validar_detalle(&[fase]).unwrap_err().starts_with("CONTENIDO_SIN_DEFINIR:"));
        }
    }
}
