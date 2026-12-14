use super::*;

fn informe_json() -> Value {
    json!({
        "resumen": "Biblioteca",
        "stack": ["Rust"],
        "ejecucion": "Según README.md",
        "pruebas": "Cubiertas por cargo test --offline",
        "hallazgos": [{ "categoria": "Deuda", "archivo": "README.md", "linea": 1, "detalle": "Documentación incompleta" }],
        "fases": [
            { "id": "docs", "titulo": "Documentación", "area": "docs", "detalle": "Completar la guía",
              "archivos": ["README.md"], "objetivo": "Explicar la instalación",
              "pasos": ["Actualizar la guía"], "criterios": ["Incluye los pasos de instalación"], "pruebas": ["Revisar los pasos"] },
            { "id": "pruebas", "titulo": "Pruebas", "area": "pruebas", "detalle": "Agregar una prueba",
              "archivos": ["tests/regresion.rs"], "objetivo": "Cubrir el límite",
              "pasos": ["Agregar prueba"], "criterios": ["Se comprueba el límite"], "pruebas": ["Ejecutar cargo test --offline"] }
        ]
    })
}

#[test]
fn informe_verifica_evidencia_y_conserva_dependencias_al_elegir_fases() {
    let repo = std::env::temp_dir().join(format!("quimera-informe-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("README.md"), "Una línea\n").unwrap();
    let informe = || validar_informe(&informe_json().to_string(), &repo).unwrap();
    assert!(
        fases_aceptadas(
            informe(),
            &BTreeMap::from([("pruebas".into(), "Objetivo editado".into())])
        )
        .is_err()
    );
    let seleccion = fases_aceptadas(
        informe(),
        &BTreeMap::from([("docs".into(), "Explicar los requisitos".into())]),
    )
    .unwrap();
    assert_eq!(seleccion.len(), 1);
    assert_eq!(seleccion[0].objetivo, "Explicar los requisitos");
    assert_eq!(seleccion[0].archivos, ["README.md"]);
    assert!(seleccion[0].motivo_fase_unica.is_some());
    let mut invalido = informe_json();
    invalido["hallazgos"][0]["linea"] = json!(2);
    let sin_linea = validar_informe(&invalido.to_string(), &repo).unwrap();
    assert!(sin_linea.hallazgos.is_empty());
    assert_eq!(sin_linea.hallazgos_descartados, 1);
    invalido["hallazgos"][0]["archivo"] = json!("../README.md");
    assert!(validar_informe(&invalido.to_string(), &repo).is_err());
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn informe_tolera_texto_alrededor_campos_extra_y_linea_como_texto() {
    let repo = std::env::temp_dir().join(format!("quimera-informe-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("README.md"), "Una línea\n").unwrap();
    let mut valor = informe_json();
    valor["prioridad"] = json!("alta");
    valor["hallazgos"][0]["linea"] = json!("1");
    valor["hallazgos"][0]["severidad"] = json!("media");
    valor["fases"][0]["prioridad"] = json!(1);
    let texto = format!("Aquí está el informe:\n```json\n{valor}\n```\nListo.");
    let informe = validar_informe(&texto, &repo).unwrap();
    assert_eq!(informe.hallazgos.len(), 1);
    assert_eq!(informe.hallazgos[0].severidad, Some(Severidad::Medio));
    assert_eq!(informe.fases.len(), 2);
    assert!(validar_informe("[]", &repo).is_err());
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn informe_normaliza_severidades_sin_descartar_hallazgos() {
    let mut valor = informe_json();
    let mut base = valor["hallazgos"][0].clone();
    base["archivo"] = json!("Cargo.toml");
    let casos = [
        ("Error", Some(json!("critico")), Some(Severidad::Critico)),
        ("Error", Some(json!("medio")), Some(Severidad::Medio)),
        ("Error", Some(json!("leve")), Some(Severidad::Leve)),
        ("Error", Some(json!(" Alta ")), Some(Severidad::Critico)),
        ("Error", Some(json!("grave")), Some(Severidad::Critico)),
        ("Error", Some(json!("bajo")), Some(Severidad::Leve)),
        ("Error", Some(json!("minor")), Some(Severidad::Leve)),
        ("Error", Some(json!("indeterminada")), None),
        ("Error", Some(json!({"valor": 8})), None),
        ("Error", None, None),
        ("Seguridad", None, Some(Severidad::Critico)),
        ("Seguridad", Some(json!("desconocida")), Some(Severidad::Critico)),
        ("Seguridad", Some(json!("medio")), Some(Severidad::Medio)),
    ];
    valor["hallazgos"] = Value::Array(casos.iter().map(|(categoria, severidad, _)| {
        let mut hallazgo = base.clone();
        hallazgo["categoria"] = json!(categoria);
        if let Some(severidad) = severidad {
            hallazgo["severidad"] = severidad.clone();
        }
        hallazgo
    }).collect());
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let informe = validar_informe(&valor.to_string(), repo).unwrap();
    assert_eq!(informe.hallazgos_descartados, 0);
    assert_eq!(informe.hallazgos.len(), casos.len());
    for (hallazgo, (_, _, esperada)) in informe.hallazgos.iter().zip(casos) {
        assert_eq!(hallazgo.severidad, esperada);
    }
    let guardado = serde_json::to_value(informe).unwrap();
    assert_eq!(guardado["hallazgos"][3]["severidad"], "critico");
    assert!(guardado["hallazgos"][7].get("severidad").is_none());
}

#[test]
fn prioriza_fases_de_criticos_comprobados_despues_de_sus_dependencias() {
    let mut valor = informe_json();
    let mut critico = valor["hallazgos"][0].clone();
    critico["archivo"] = json!("Cargo.toml");
    critico["severidad"] = json!("critico");
    let mut descartado = critico.clone();
    descartado["linea"] = json!(100_000_000);
    valor["hallazgos"] = json!([descartado, critico]);
    valor["fases"][0]["hallazgos"] = json!([1]);
    valor["fases"][1]["hallazgos"] = json!([2]);
    valor["fases"][1]["depende_de"] = json!(["base"]);
    let mut base = valor["fases"][0].clone();
    base["id"] = json!("base");
    base["archivos"] = json!(["src/lib.rs"]);
    base["depende_de"] = json!([]);
    valor["fases"].as_array_mut().unwrap().push(base);

    let repo = Path::new(env!("CARGO_MANIFEST_DIR"));
    let informe = validar_informe(&valor.to_string(), repo).unwrap();
    assert_eq!(informe.hallazgos_descartados, 1);
    assert_eq!(informe.fases_descartadas, 0);
    assert_eq!(informe.fases.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["base", "pruebas", "docs"]);
    assert_eq!(informe.fases[1].depende_de.as_deref().unwrap(), ["base"]);
    assert!(serde_json::to_value(&informe.fases[1]).unwrap().get("hallazgos").is_none());
}

#[test]
fn informe_acepta_objetos_y_listas_donde_esperaba_texto() {
    let repo = std::env::temp_dir().join(format!("quimera-informe-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&repo).unwrap();
    fs::write(repo.join("README.md"), "Una línea\n").unwrap();
    let mut valor = informe_json();
    valor["ejecucion"] =
        json!({ "instalar": "bun install", "correr": ["bun run dev", "abrir 5173"] });
    valor["pruebas"] = json!(["bun test", "sin cobertura visible"]);
    valor["stack"] = json!("Svelte, Bun");
    valor["fases"][1]["pasos"] = json!({ "uno": "mal formado" });
    valor["fases"][0]["motivo_fase_unica"] = json!("Solo la guía necesita cambios");
    let informe = validar_informe(&valor.to_string(), &repo).unwrap();
    assert!(informe.ejecucion.contains("instalar: bun install"));
    assert!(informe.ejecucion.contains("bun run dev"));
    assert_eq!(informe.pruebas, "bun test\nsin cobertura visible");
    assert_eq!(informe.stack, ["Svelte", "Bun"]);
    assert_eq!(informe.fases.len(), 1);
    assert_eq!(informe.fases_descartadas, 1);
    fs::remove_dir_all(repo).unwrap();
}

#[test]
fn evidencia_conserva_orden_y_separa_comandos() {
    let texto = r#"{
      "resumen": "Biblioteca",
      "ejecucion": {"interfaz": ["Usa README.md", "bun run dev"], "api": "cargo run"},
      "pruebas": {"limitaciones": "Sin datos de red", "cobertura_visible": "Cliente",
                   "commands": ["npm run verify:ui", "pytest"], "scripts": "./verify.sh",
                   "api": {"scripts": {"verificar": "./api-check.sh"}}}
    }"#;
    let informe = validar_informe(texto, Path::new(".")).unwrap();
    assert_eq!(
        informe.ejecucion,
        "interfaz:\nUsa README.md\nbun run dev\napi: cargo run"
    );
    let ejecucion = &informe.ejecucion_detalle;
    assert_eq!(ejecucion[0].titulo.as_deref(), Some("Interfaz"));
    assert_eq!(ejecucion[0].puntos, ["Usa README.md"]);
    assert_eq!(ejecucion[0].comandos, ["bun run dev"]);
    assert_eq!(ejecucion[1].titulo.as_deref(), Some("API"));
    let pruebas = &informe.pruebas_detalle;
    assert_eq!(pruebas[0].titulo.as_deref(), Some("Limitaciones"));
    assert_eq!(pruebas[1].titulo.as_deref(), Some("Cobertura visible"));
    assert_eq!(pruebas[2].comandos, ["npm run verify:ui", "pytest"]);
    assert!(pruebas[2].puntos.is_empty());
    assert_eq!(pruebas[3].comandos, ["./verify.sh"]);
    assert_eq!(
        pruebas[4].titulo.as_deref(),
        Some("API · Scripts · Verificar")
    );
    assert_eq!(pruebas[4].comandos, ["./api-check.sh"]);
}

#[test]
fn abre_un_informe_guardado_anterior() {
    let mut informe = informe_json();
    informe["hallazgos"][0]["categoria"] = json!("Seguridad");
    let analisis: Analisis = serde_json::from_value(json!({
        "revision": "revision",
        "agente": "claude",
        "head": "commit",
        "informe": informe
    }))
    .unwrap();
    assert!(analisis.informe.ejecucion_detalle.is_empty());
    assert!(analisis.informe.pruebas_detalle.is_empty());
    assert!(analisis.informe.motivo_fases.is_none());
    assert!(analisis.fecha_ms.is_none());
    assert_eq!(analisis.informe.ejecucion, "Según README.md");
    assert_eq!(analisis.informe.hallazgos[0].severidad, None);
}

#[test]
fn informe_explica_el_plan_sin_fase_de_integracion() {
    let mut valor = informe_json();
    valor["hallazgos"] = json!([]);
    valor["fases"][0]["area"] = json!("frontend");
    valor["fases"][0]["ruta_captura"] = json!("/");
    valor["fases"][1]["area"] = json!("backend");
    let informe = validar_informe(&valor.to_string(), Path::new(".")).unwrap();
    assert!(informe.fases.is_empty());
    assert_eq!(informe.fases_descartadas, 2);
    assert_eq!(
        informe.motivo_fases.as_deref(),
        Some("Agrega una fase de integración posterior al frontend y al backend.")
    );
}

#[test]
fn rescata_fases_validas_y_revalida_el_conjunto() {
    let mut valor = informe_json();
    valor["hallazgos"] = json!([]);
    valor["fases"][0]["motivo_fase_unica"] = json!("Solo hay evidencia para la guía.");
    valor["fases"][1]["objetivo"] = json!("");
    let informe = validar_informe(&valor.to_string(), Path::new(".")).unwrap();
    assert_eq!(informe.fases.len(), 1);
    assert_eq!(informe.fases[0].id, "docs");
    assert_eq!(informe.fases_descartadas, 1);
    assert!(
        informe
            .motivo_fases
            .unwrap()
            .contains("Completa el objetivo")
    );
}

#[test]
fn solo_la_pagina_inicial_intacta_no_bloquea_el_analisis() {
    let dir = std::env::temp_dir().join(format!("quimera-inicial-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("index.html"), quimera_design_mode::source::PAGINA_INICIAL).unwrap();
    assert!(solo_pagina_inicial(&dir, "?? index.html"));
    assert!(!solo_pagina_inicial(&dir, "?? index.html\n M README.md"));
    std::fs::write(dir.join("index.html"), "<h1>Mi trabajo</h1>").unwrap();
    assert!(!solo_pagina_inicial(&dir, "?? index.html"));
    std::fs::remove_dir_all(dir).unwrap();
}
