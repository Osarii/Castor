use super::{
    cache::{
        es_vigente, guardar_catalogo, guardar_empresas, guardar_tendencias, leer_empresas,
        leer_tendencias, TTL_EMPRESAS_SEGS, TTL_TENDENCIAS_SEGS,
    },
    comando,
    empresas::{consultar_empresas, detalle_empresa, EstadoComponentesEmpresa, FiltroEmpresas},
    esquema::{parsear_catalogo, parsear_empresas, parsear_tendencias, TipoElemento},
    rankings::{
        consultar_mas_instalados_catalogo, consultar_ranking, consultar_resumen_rankings,
        FiltroRanking, NOTA_ALCANCE_CIFRAS,
    },
};
use serde_json::json;
use std::{fs, path::PathBuf};

fn temporal() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quimera-rankings-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn catalogo_prueba() -> super::esquema::CatalogoValidado {
    let valor = json!({
        "skills": [
            {
                "name": "Experto Rust",
                "path": "development/rust-expert",
                "category": "development",
                "description": "Guía avanzada de Rust.",
                "author": "Anthropic",
                "license": "MIT",
                "downloads": 1500,
                "skillspector": { "score": 96, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
            },
            {
                "name": "Compartida Skill",
                "path": "shared/common",
                "category": "general",
                "description": "Ruta repetida con agente.",
                "author": "EmpresaSinLista",
                "downloads": 200
            }
        ],
        "agents": [
            {
                "name": "Arquitecto Frontend",
                "path": "team/frontend",
                "category": "team",
                "description": "Especialista frontend.",
                "author": "comunidad",
                "downloads": 2800
            },
            {
                "name": "Compartido Agente",
                "path": "shared/common",
                "category": "general",
                "description": "Misma ruta que skill.",
                "downloads": 310
            }
        ],
        "commands": [
            {
                "name": "Revisar PR",
                "path": "git/review-pr",
                "category": "git",
                "description": "Lista de revisión.",
                "downloads": 90
            }
        ]
    });
    parsear_catalogo(&serde_json::to_vec(&valor).unwrap()).unwrap()
}

fn tendencias_json() -> serde_json::Value {
    json!({
        "lastUpdated": "2026-11-30T10:00:00Z",
        "trending": {
            "skills": [
                {
                    "id": "skills/development/rust-expert",
                    "name": "Experto Rust",
                    "category": "development",
                    "path": "development/rust-expert",
                    "downloadsToday": 45,
                    "downloadsWeek": 210,
                    "downloadsMonth": 700,
                    "downloadsTotal": 1500,
                    "installersWeek": 120,
                    "installersPrevWeek": 80
                },
                {
                    "id": "s-cero-hoy",
                    "name": "Solo Semanal",
                    "category": "development",
                    "path": "development/semanal",
                    "downloadsToday": 0,
                    "downloadsWeek": 50,
                    "downloadsMonth": 150,
                    "downloadsTotal": 400,
                    "installersWeek": 30,
                    "installersPrevWeek": 30
                }
            ],
            "agents": [
                {
                    "id": "a1",
                    "name": "Arquitecto Frontend",
                    "category": "team",
                    "path": "team/frontend",
                    "downloadsToday": 12,
                    "downloadsWeek": 340,
                    "downloadsMonth": 900,
                    "downloadsTotal": 2800,
                    "installersWeek": 90,
                    "installersPrevWeek": 10
                }
            ],
            "all": [
                {
                    "id": "skills/development/rust-expert",
                    "name": "Experto Rust",
                    "category": "development",
                    "path": "development/rust-expert",
                    "downloadsToday": 45,
                    "downloadsWeek": 210,
                    "downloadsMonth": 700,
                    "downloadsTotal": 1500,
                    "installersWeek": 120,
                    "installersPrevWeek": 80
                },
                {
                    "id": "a1",
                    "name": "Arquitecto Frontend",
                    "category": "team",
                    "path": "team/frontend",
                    "downloadsToday": 12,
                    "downloadsWeek": 340,
                    "downloadsMonth": 900,
                    "downloadsTotal": 2800,
                    "installersWeek": 90,
                    "installersPrevWeek": 10
                },
                {
                    "name": "Elemento Ambiguo",
                    "category": "general",
                    "path": "shared/common",
                    "downloadsToday": 5,
                    "downloadsWeek": 10,
                    "downloadsMonth": 20,
                    "downloadsTotal": 100,
                    "installersWeek": 4,
                    "installersPrevWeek": 2
                }
            ]
        },
        "rising": [
            {
                "type": "skill",
                "name": "Experto Rust",
                "category": "development",
                "path": "development/rust-expert",
                "installersWeek": 120,
                "installersPrevWeek": 80,
                "downloadsTotal": 1500
            },
            {
                "type": "agents",
                "name": "Arquitecto Frontend",
                "category": "team",
                "path": "team/frontend",
                "installersWeek": 90,
                "installersPrevWeek": 10,
                "downloadsTotal": 2800
            },
            {
                "type": "commands",
                "name": "Revisar PR",
                "category": "git",
                "path": "git/review-pr",
                "installersWeek": 15,
                "installersPrevWeek": 0,
                "downloadsTotal": 90
            }
        ]
    })
}

fn empresas_json() -> serde_json::Value {
    json!({
        "companies": [
            {
                "slug": "anthropic",
                "name": "Anthropic",
                "description": "Colección oficial de referencia.",
                "website": "https://anthropic.com",
                "github": "anthropics",
                "components": ["skills/development/rust-expert", { "type": "command", "path": "git/review-pr" }],
                "official": true,
                "installs": 4200,
                "counts": { "skills": 1, "commands": 1 },
                "lastAdded": "2026-11-29"
            },
            {
                "slug": "parcial-org",
                "name": "Parcial Org",
                "description": "Mezcla de referencias válidas, ausentes y ambiguas.",
                "website": "https://parcial.dev",
                "github": "https://github.com/parcial/kit",
                "components": ["agents/team/frontend", "shared/common", "skills/no-existe/x"],
                "official": false,
                "installs": 1800,
                "counts": { "agents": 1, "skills": 2 },
                "lastAdded": "2026-11-28"
            },
            {
                "slug": "empresa-sin-lista",
                "name": "EmpresaSinLista",
                "description": "Solo publica conteo numérico de componentes.",
                "website": "https://sinlista.example",
                "github": "sinlista",
                "components": 5,
                "official": false,
                "installs": 900,
                "counts": { "skills": 5 },
                "lastAdded": "2026-11-30"
            }
        ]
    })
}

#[test]
fn parsea_tendencias_y_empresas_estricto_y_rechaza_rotos() {
    let t = parsear_tendencias(&serde_json::to_vec(&tendencias_json()).unwrap()).unwrap();
    assert_eq!(t.last_updated.as_deref(), Some("2026-11-30T10:00:00Z"));
    assert_eq!(t.rising[0].tipo, "skills");
    assert_eq!(t.trending["skills"][0].tipo.as_deref(), Some("skills"));

    assert!(parsear_tendencias(br#"{"trending":{"desconocida":[]}}"#).is_err());
    let mut bad_rising = tendencias_json();
    bad_rising["rising"][0]["type"] = json!("malware");
    assert!(parsear_tendencias(&serde_json::to_vec(&bad_rising).unwrap()).is_err());

    let mut bad_path = tendencias_json();
    bad_path["trending"]["skills"][0]["path"] = json!("../secreto");
    assert!(parsear_tendencias(&serde_json::to_vec(&bad_path).unwrap()).is_err());

    let e = parsear_empresas(&serde_json::to_vec(&empresas_json()).unwrap()).unwrap();
    assert_eq!(e.companies.len(), 3);
    assert_eq!(e.companies[0].components, vec!["skills/development/rust-expert", "commands/git/review-pr"]);
    assert_eq!(e.companies[2].components, Vec::<String>::new());
    assert_eq!(e.companies[2].total_componentes, Some(5));

    let mut bad_slug = empresas_json();
    bad_slug["companies"][0]["slug"] = json!("../mal");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_slug).unwrap()).is_err());

    let mut bad_web = empresas_json();
    bad_web["companies"][0]["website"] = json!("javascript:alert(1)");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_web).unwrap()).is_err());

    bad_web["companies"][0]["website"] = json!("http://127.0.0.1:8080/panel");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_web).unwrap()).is_err());

    bad_web["companies"][0]["website"] = json!("https://localhost/interno");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_web).unwrap()).is_err());

    let mut bad_gh = empresas_json();
    bad_gh["companies"][0]["github"] = json!("https://evil.example/org");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_gh).unwrap()).is_err());

    let mut bad_counts = empresas_json();
    bad_counts["companies"][0]["counts"] = json!("no-objeto");
    assert!(parsear_empresas(&serde_json::to_vec(&bad_counts).unwrap()).is_err());
}

#[test]
fn consulta_cuatro_rankings_enriquece_sin_inventar_y_soporta_respaldo_catalogo() {
    let datos = parsear_tendencias(&serde_json::to_vec(&tendencias_json()).unwrap()).unwrap();
    let cat = catalogo_prueba();

    let dia = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("dia".into()), tipo: None, limite: Some(10), ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        false,
        String::new(),
    )
    .unwrap();
    assert_eq!(dia.fuente, "https://aitmpl.com/trending-data.json");
    assert_eq!(dia.fecha_dato.as_deref(), Some("2026-11-30T10:00:00Z"));
    assert_eq!(dia.alcance_cifras, NOTA_ALCANCE_CIFRAS);
    assert_eq!(dia.items.len(), 3);
    assert_eq!(dia.items[0].name, "Experto Rust");
    assert_eq!(dia.items[0].posicion, 1);
    assert!(dia.items[0].disponible_en_catalogo);
    assert_eq!(dia.items[0].license.as_deref(), Some("MIT"));
    // Elemento con ruta compartida por skill y agente en trending.all: no se inventa el tipo.
    assert_eq!(dia.items[2].name, "Elemento Ambiguo");
    assert_eq!(dia.items[2].tipo, None);
    assert_eq!(dia.items[2].catalogo_id, None);
    assert!(!dia.items[2].disponible_en_catalogo);

    let solo_skills_dia = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("dia".into()), tipo: Some("skills".into()), limite: None, ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(solo_skills_dia.items.len(), 1);

    let semana = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("semana".into()), tipo: None, limite: None, ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(semana.items[0].name, "Arquitecto Frontend");
    assert_eq!(semana.items[0].tipo, Some(TipoElemento::Agents));

    let subida = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("subida".into()), tipo: None, limite: None, ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(subida.items[0].name, "Arquitecto Frontend");
    assert_eq!(subida.items[0].delta_instaladores, Some(80));
    assert_eq!(subida.items[0].crecimiento_porcentaje, Some(800.0));
    assert_eq!(subida.items[2].name, "Revisar PR");
    assert_eq!(subida.items[2].crecimiento_porcentaje, None);

    let instalados = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("instalados".into()), tipo: None, limite: Some(2), ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(instalados.total, 3);
    assert_eq!(instalados.items.len(), 2);
    assert_eq!(instalados.items[0].name, "Arquitecto Frontend");

    let resumen = consultar_resumen_rankings(
        &datos,
        Some(&cat),
        None,
        Some(5),
        false,
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        false,
        String::new(),
    )
    .unwrap();
    assert_eq!(resumen.dia[0].name, "Experto Rust");
    assert_eq!(resumen.semana[0].name, "Arquitecto Frontend");
    assert_eq!(resumen.subida[0].name, "Arquitecto Frontend");
    assert_eq!(resumen.instalados[0].name, "Arquitecto Frontend");

    let desde_cat = consultar_mas_instalados_catalogo(
        &cat,
        None,
        Some(2),
        false,
        "https://aitmpl.com/components.json".into(),
        1_796_032_800,
        true,
        "respaldo".into(),
    )
    .unwrap();
    assert_eq!(desde_cat.fuente, "https://aitmpl.com/components.json");
    assert_eq!(desde_cat.items[0].name, "Arquitecto Frontend");

    assert!(consultar_ranking(
        &datos,
        None,
        &FiltroRanking { lista: Some("desconocida".into()), ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_000,
        true,
        String::new(),
    )
    .is_err());
}

#[test]
fn consulta_empresas_distingue_oficial_y_comunidad_y_nunca_inventa_componentes() {
    let datos = parsear_empresas(&serde_json::to_vec(&empresas_json()).unwrap()).unwrap();
    let cat = catalogo_prueba();

    let todas = consultar_empresas(
        &datos,
        Some(&cat),
        &FiltroEmpresas::default(),
        "https://aitmpl.com/companies.json".into(),
        1_796_032_800,
        false,
        String::new(),
    )
    .unwrap();
    assert_eq!(todas.total_empresas, 3);
    assert_eq!(todas.total_oficiales, 1);
    assert_eq!(todas.total_comunidad, 2);
    assert_eq!(todas.fecha_dato.as_deref(), Some("2026-11-30"));
    assert_eq!(todas.items[0].slug, "anthropic");
    assert_eq!(todas.items[0].origen, "oficial");
    assert_eq!(todas.items[0].estado_componentes, EstadoComponentesEmpresa::Completos);
    assert_eq!(todas.items[0].github_url.as_deref(), Some("https://github.com/anthropics"));

    let solo_comunidad = consultar_empresas(
        &datos,
        Some(&cat),
        &FiltroEmpresas { origen: Some("comunidad".into()), orden: Some("recientes".into()), ..Default::default() },
        "https://aitmpl.com/companies.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(solo_comunidad.total_filtradas, 2);
    assert_eq!(solo_comunidad.items[0].slug, "empresa-sin-lista");

    // Empresa con solo conteo numérico: aunque exista una skill con author="EmpresaSinLista", NO se inventa.
    let sin_lista = detalle_empresa(
        &datos,
        Some(&cat),
        "empresa-sin-lista",
        false,
        "https://aitmpl.com/companies.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(sin_lista.empresa.estado_componentes, EstadoComponentesEmpresa::NoDisponibles);
    assert_eq!(sin_lista.empresa.total_componentes, Some(5));
    assert!(sin_lista.componentes.is_empty());
    assert!(sin_lista.componentes_declarados.is_empty());

    // Empresa con 1 ID válido, 1 ruta ambigua y 1 inexistente: solo resuelve el inequívoco.
    let parcial = detalle_empresa(
        &datos,
        Some(&cat),
        "parcial-org",
        false,
        "https://aitmpl.com/companies.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(parcial.empresa.estado_componentes, EstadoComponentesEmpresa::Parciales);
    assert_eq!(parcial.componentes.len(), 1);
    assert_eq!(parcial.componentes[0].id, "agents/team/frontend");
    assert_eq!(parcial.componentes_no_resueltos, vec!["shared/common", "skills/no-existe/x"]);

    // Sin catálogo cargado, declara referencias pero indica estado sin_catalogo.
    let sin_cat = detalle_empresa(
        &datos,
        None,
        "anthropic",
        false,
        "https://aitmpl.com/companies.json".into(),
        1_796_032_800,
        true,
        String::new(),
    )
    .unwrap();
    assert_eq!(sin_cat.empresa.estado_componentes, EstadoComponentesEmpresa::SinCatalogo);
    assert!(sin_cat.componentes.is_empty());
    assert_eq!(sin_cat.componentes_declarados.len(), 2);
}

#[test]
fn cache_y_comandos_puros_de_rankings_y_empresas() {
    let dir = temporal();
    let cat = catalogo_prueba();
    let tend = parsear_tendencias(&serde_json::to_vec(&tendencias_json()).unwrap()).unwrap();
    let emps = parsear_empresas(&serde_json::to_vec(&empresas_json()).unwrap()).unwrap();

    assert!(comando(&dir, "ranking_cache", json!({})).is_err());
    assert!(comando(&dir, "empresas_cache", json!({})).is_err());

    guardar_catalogo(&dir, "https://aitmpl.com/components.json", 1_000, &cat).unwrap();
    guardar_tendencias(&dir, "https://aitmpl.com/trending-data.json", 2_000, &tend).unwrap();
    guardar_empresas(&dir, "https://aitmpl.com/companies.json", 3_000, &emps).unwrap();

    assert!(es_vigente(2_000, 2_000 + TTL_TENDENCIAS_SEGS - 1, TTL_TENDENCIAS_SEGS));
    assert!(!es_vigente(2_000, 2_000 + TTL_TENDENCIAS_SEGS, TTL_TENDENCIAS_SEGS));
    assert!(es_vigente(3_000, 3_000 + TTL_EMPRESAS_SEGS - 1, TTL_EMPRESAS_SEGS));

    let estado = comando(&dir, "estado_cache", json!({})).unwrap();
    assert_eq!(estado["tendencias"]["disponible"], true);
    assert_eq!(estado["empresas"]["disponible"], true);
    assert_eq!(estado["empresas"]["total"], 3);

    let r = comando(&dir, "ranking_cache", json!({ "lista": "subida" })).unwrap();
    assert_eq!(r["lista"], "subida");
    assert_eq!(r["items"][0]["name"], "Arquitecto Frontend");

    let res = comando(&dir, "rankings_resumen_cache", json!({ "limite": 2 })).unwrap();
    assert_eq!(res["dia"][0]["name"], "Experto Rust");

    let e = comando(&dir, "empresas_cache", json!({ "origen": "oficial" })).unwrap();
    assert_eq!(e["totalFiltradas"], 1);
    assert_eq!(e["items"][0]["slug"], "anthropic");

    let det = comando(&dir, "empresa_detalle_cache", json!({ "slug": "anthropic" })).unwrap();
    assert_eq!(det["empresa"]["estadoComponentes"], "completos");
    assert_eq!(det["componentes"].as_array().unwrap().len(), 2);

    comando(&dir, "limpiar_cache", json!({})).unwrap();
    assert!(leer_tendencias(&dir).is_none());
    assert!(leer_empresas(&dir).is_none());

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("otro.json"), dir.join("tendencias.json")).unwrap();
        assert!(leer_tendencias(&dir).is_none());
        assert!(guardar_tendencias(&dir, "https://aitmpl.com/trending-data.json", 2_000, &tend).is_err());
    }

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn agente_de_tendencias_sin_md_se_enlaza_con_el_catalogo() {
    let mut catalogo = serde_json::to_value(json!({
        "agents": [{
            "name": "Arquitecto Frontend", "path": "team/frontend.md", "category": "team",
            "description": "Especialista frontend.", "downloads": 2800
        }]
    })).unwrap();
    let cat = parsear_catalogo(&serde_json::to_vec(&catalogo.take()).unwrap()).unwrap();
    let datos = parsear_tendencias(&serde_json::to_vec(&tendencias_json()).unwrap()).unwrap();
    let r = consultar_ranking(
        &datos,
        Some(&cat),
        &FiltroRanking { lista: Some("dia".into()), tipo: Some("agents".into()), limite: None, ..Default::default() },
        "https://aitmpl.com/trending-data.json".into(),
        1_796_032_800,
        false,
        String::new(),
    )
    .unwrap();
    let agente = r.items.iter().find(|i| i.name == "Arquitecto Frontend").unwrap();
    assert_eq!(agente.catalogo_id.as_deref(), Some("agents/team/frontend.md"));
    assert!(agente.disponible_en_catalogo);
}
