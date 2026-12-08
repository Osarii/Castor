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
    assert_eq!(informe.fases.len(), 2);
    assert!(validar_informe("[]", &repo).is_err());
    fs::remove_dir_all(repo).unwrap();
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
    let analisis: Analisis = serde_json::from_value(json!({
        "revision": "revision",
        "agente": "claude",
        "head": "commit",
        "informe": informe_json()
    }))
    .unwrap();
    assert!(analisis.informe.ejecucion_detalle.is_empty());
    assert!(analisis.informe.pruebas_detalle.is_empty());
    assert!(analisis.informe.motivo_fases.is_none());
    assert!(analisis.fecha_ms.is_none());
    assert_eq!(analisis.informe.ejecucion, "Según README.md");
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
