use super::*;
use crate::biblioteca::{cache::sha256_hex, consulta, esquema::parsear_catalogo};

fn catalogo() -> CatalogoValidado {
    parsear_catalogo(&serde_json::to_vec(&json!({ "skills": [
        {"name":"Agent Management","path":"ai-maestro/agent-management","description":"Original","author":"Comunidad",
         "skillspector":{"recommendation":"DO_NOT_INSTALL","score":90,"severity":"CRITICAL","issueCount":1,
                         "topFindings":[{"message":"Lectura de credenciales"}]}},
        {"name":"Docx","path":"document-processing/docx","category":"document-processing","description":"Plantillas y conversión",
         "author":" AnThRoPiC ","skillspector":{"recommendation":"DO_NOT_INSTALL","issueCount":1,"topFindings":[{"message":"Script"}]}},
        {"name":"Conversión PDF","path":"documents/pdf","category":"document-processing","description":"Otro archivo"}
    ] })).unwrap()).unwrap()
}

#[test]
fn resumenes_fts_y_precaucion_usan_datos_del_motor() {
    let catalogo = catalogo();
    let buscar = |filtro| {
        consulta::consultar(
            None,
            "huella",
            &catalogo,
            &filtro,
            String::new(),
            0,
            true,
            String::new(),
        )
        .unwrap()
    };
    let filtro = consulta::FiltroCatalogo {
        tipo: Some("skills".into()),
        grupo: Some("productividad".into()),
        texto: Some("CONVERSION".into()),
        limite: Some(1),
        ..Default::default()
    };
    let primera = buscar(filtro.clone());
    assert_eq!(primera.total_paginas, 2);
    assert_eq!(primera.conteos_grupo["productividad"], 2);
    let segunda = buscar(consulta::FiltroCatalogo {
        pagina: Some(2),
        ..filtro
    });
    assert_ne!(segunda.items[0].id, primera.items[0].id);
    let docx = consulta::detalle(&catalogo, "skills/document-processing/docx").unwrap();
    assert!(docx.resumen_es.contains("documentos de Word"));
    assert!(
        primera
            .items
            .iter()
            .chain(&segunda.items)
            .any(|el| el.resumen_es == "Otro archivo")
    );
    assert_eq!(docx.grupo, "productividad");
    let rev = docx.skillspector.unwrap();
    assert_eq!(
        rev.recommendation,
        super::super::esquema::RecomendacionSeguridad::Caution
    );
    assert!(rev.autor_verificado);
    assert_eq!(rev.hallazgos.len(), 1);
    assert!(instalacion::validar_politica_y_seguridad(TipoElemento::Skills, Some(&rev)).unwrap());
    assert!(!seguridad::autor_verificado(Some("Anthropic community")));
    assert_eq!(buscar(Default::default()).total_filtrados, 2);
    let incluidas = buscar(consulta::FiltroCatalogo {
        mostrar_bloqueadas: true,
        texto: Some("gestiona coordina".into()),
        ..Default::default()
    });
    assert_eq!(incluidas.items.len(), 1);
    assert_eq!(incluidas.bloqueadas, 1);
    assert!(incluidas.items[0].resumen_es.contains("coordina agentes"));
    assert_eq!(incluidas.items[0].grupo, "ia");
}

#[test]
fn coincide_por_id_o_nombre_unico_y_calcula_huella_real() {
    let catalogo = catalogo();
    let el = coincidencia(
        &catalogo,
        TipoElemento::Skills,
        "",
        "agent-management/SKILL.md",
        "agent-management",
    )
    .unwrap();
    assert!(seguridad::bloqueado(el));
    assert_eq!(el.id, "skills/ai-maestro/agent-management");
    assert!(coincidencia(&catalogo, TipoElemento::Agents, &el.id, &el.path, &el.name).is_none());
    let catalogo_sha = sha256_hex(b"original");
    let local = sha256_hex(b"editado");
    assert_eq!(
        huella_distinta(Some(&local), Some(&catalogo_sha)),
        Some(true)
    );
    assert_eq!(
        huella_distinta(Some(&catalogo_sha), Some(&catalogo_sha)),
        Some(false)
    );
    assert_eq!(huella_distinta(Some(&local), None), None);
}

#[test]
fn papelera_mueve_solo_la_ruta_validada_y_conserva_el_archivo() {
    let base = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    std::fs::create_dir(&base).unwrap();
    let base = base.canonicalize().unwrap();
    let origen = base.join("SKILL.md");
    let papelera = base.join("papelera");
    std::fs::write(&origen, b"contenido").unwrap();
    mover(&origen, |ruta| {
        assert_eq!(ruta, origen);
        std::fs::rename(ruta, &papelera).map_err(|e| e.to_string())
    })
    .unwrap();
    assert!(!origen.exists());
    assert_eq!(std::fs::read(&papelera).unwrap(), b"contenido");
    assert!(mover(&origen, |_| panic!("no debe llamar al sistema")).is_err());
    std::fs::remove_dir_all(base).unwrap();
}

#[test]
fn cruza_instalada_editada_y_restaura_el_inventario_si_falla_papelera() {
    use super::super::instalacion::{ManifiestoProyecto, VERSION_INSTALADOS};
    let data = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    let proyecto = "proyecto";
    let mut catalogo = catalogo();
    let el = catalogo
        .elementos
        .iter_mut()
        .find(|el| el.id == "skills/ai-maestro/agent-management")
        .unwrap();
    el.sha256 = Some(sha256_hex(b"original"));
    let id = el.id.clone();
    let carpeta = ruta_contenido_elemento(&data, proyecto, &id);
    std::fs::create_dir_all(&carpeta).unwrap();
    std::fs::write(carpeta.join("SKILL.md"), "Mi copia").unwrap();
    let local: ElementoInstalado = serde_json::from_value(json!({
        "id": id, "tipo": "skills", "name": "Agent Management", "path": "ai-maestro/agent-management",
        "category": "ia", "description": "Texto", "fuenteRepo": "repo", "commitSha": "0".repeat(40),
        "sha256Total": "0".repeat(64), "bytesTotales": 8, "instaladoEn": 5, "actualizadoEn": 5,
        "archivos": [{"nombre": "SKILL.md", "rutaRelativa": "SKILL.md", "rutaRepo": "SKILL.md",
                      "sha256": sha256_hex(b"original"), "bytes": 8}]
    })).unwrap();
    let manifiesto = ManifiestoProyecto {
        version: VERSION_INSTALADOS,
        proyecto_id: proyecto.into(),
        proyecto_nombre: None,
        actualizado_en: 5,
        elementos: vec![local.clone()],
    };
    escribir_json_atomico(&ruta_manifiesto_proyecto(&data, proyecto), &manifiesto).unwrap();
    cache::guardar_catalogo(&data, "local", 5, &catalogo).unwrap();

    let salida =
        super::super::comando(&data, "listar_instalados", json!({"proyectoId": proyecto})).unwrap();
    let revision = &salida["revisiones"][0];
    assert_eq!(revision["id"], id);
    assert_eq!(revision["bloqueada"], true);
    assert_eq!(revision["distinta"], true);
    assert_eq!(revision["hashes"]["SKILL.md"], sha256_hex(b"Mi copia"));
    assert_eq!(
        revision["revision"]["hallazgos"][0]["message"],
        "Lectura de credenciales"
    );
    assert!(instalacion::quitar_instalado(&data, proyecto, &id, 6).is_err());

    assert!(
        desinstalar_instalada(&data, proyecto, &id, &catalogo, |_| Err(
            "falló el sistema".into()
        ))
        .is_err()
    );
    assert_eq!(
        leer_manifiesto(&data, proyecto).unwrap().unwrap().elementos,
        vec![local]
    );
    let papelera = data.join("papelera-simulada");
    desinstalar_instalada(&data, proyecto, &id, &catalogo, |ruta| {
        std::fs::rename(ruta, &papelera).map_err(|e| e.to_string())
    })
    .unwrap();
    assert!(
        leer_manifiesto(&data, proyecto)
            .unwrap()
            .unwrap()
            .elementos
            .is_empty()
    );
    assert_eq!(
        std::fs::read_to_string(papelera.join("SKILL.md")).unwrap(),
        "Mi copia"
    );
    std::fs::remove_dir_all(&data).unwrap();
}

#[test]
fn rankings_y_empresa_filtran_bloqueadas_antes_de_mostrar_componentes() {
    use crate::biblioteca::{
        empresas,
        esquema::{parsear_empresas, parsear_tendencias},
        rankings,
    };
    let catalogo = catalogo();
    let tendencias = parsear_tendencias(
        br#"{"trending":{"skills":[
        {"name":"Agent Management","path":"ai-maestro/agent-management","downloadsToday":20},
        {"name":"Docx","path":"document-processing/docx","downloadsToday":10}
    ]}}"#,
    )
    .unwrap();
    let consultar = |mostrar_bloqueadas| {
        rankings::consultar_ranking(
            &tendencias,
            Some(&catalogo),
            &rankings::FiltroRanking {
                limite: Some(1),
                mostrar_bloqueadas,
                ..Default::default()
            },
            String::new(),
            0,
            true,
            String::new(),
        )
        .unwrap()
    };
    let ocultas = consultar(false);
    assert_eq!(ocultas.bloqueadas, 1);
    assert_eq!(ocultas.items[0].name, "Docx");
    assert_eq!(ocultas.items[0].grupo, "productividad");
    let visibles = consultar(true);
    assert!(visibles.items[0].resumen_es.contains("coordina agentes"));

    let datos = parsear_empresas(
        br#"{"companies":[{"slug":"listado","name":"Listado",
        "components":["skills/ai-maestro/agent-management","skills/document-processing/docx"]}]}"#,
    )
    .unwrap();
    let detalle = |mostrar| {
        empresas::detalle_empresa(
            &datos,
            Some(&catalogo),
            "listado",
            mostrar,
            String::new(),
            0,
            true,
            String::new(),
        )
        .unwrap()
    };
    let ocultas = detalle(false);
    assert_eq!(ocultas.bloqueadas, 1);
    assert_eq!(ocultas.componentes[0].name, "Docx");
    assert_eq!(ocultas.componentes.len(), 1);
    assert_eq!(detalle(true).componentes[0].grupo, "ia");
}
