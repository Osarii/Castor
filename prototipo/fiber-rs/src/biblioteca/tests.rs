use super::{
    cache::{
        es_vigente, guardar_archivo, guardar_catalogo, leer_archivo, leer_catalogo, sha256_hex,
        CacheArchivo, TTL_CATALOGO_SEGS,
    },
    comando,
    consulta::{consultar, detalle, FiltroCatalogo},
    esquema::{
        construir_consulta_github, parsear_catalogo, parsear_empresas, parsear_repo_github,
        parsear_respuesta_github, parsear_tendencias, resolver_archivos_elemento,
        RecomendacionSeguridad, TipoElemento, VERSION_CATALOGO,
    },
};
use serde_json::json;
use std::{fs, path::PathBuf};

fn temporal() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quimera-biblioteca-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn catalogo_ejemplo_json() -> serde_json::Value {
    json!({
        "skills": [
            {
                "name": "Experto Rust",
                "path": "development/rust-expert",
                "category": "development",
                "type": "skill",
                "description": "Guía avanzada para Rust seguro y rendimiento.",
                "author": "comunidad",
                "repo": "davila7/claude-code-templates",
                "version": "1.2.0",
                "license": null,
                "keywords": ["rust", "cargo", "seguridad"],
                "downloads": 420,
                "references": ["references/borrowing.md", "scripts/check.txt"],
                "skillspector": { "score": 96, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
            },
            {
                "name": "Skill Bloqueada",
                "path": "security/riesgosa",
                "category": "security",
                "description": "Ejecuta comandos peligrosos sin pedir permiso.",
                "downloads": 12,
                "skillspector": { "score": 18, "severity": "critical", "recommendation": "DO_NOT_INSTALL", "issueCount": 4 }
            }
        ],
        "agents": [
            {
                "name": "Arquitecto Frontend",
                "path": "development-team/frontend-developer",
                "category": "development-team",
                "description": "Especialista en Svelte y accesibilidad.",
                "author": "equipo-ui",
                "repo": "https://github.com/equipo-ui/agentes",
                "downloads": 810,
                "skillspector": { "score": 74.5, "severity": "medium", "recommendation": "CAUTION", "issueCount": 2 }
            }
        ],
        "commands": [
            { "name": "Revisar PR", "path": "git/review-pr", "category": "git", "description": "Lista de revisión.", "downloads": 95 }
        ],
        "mcps": [
            { "name": "Postgres MCP", "path": "database/postgres", "category": "database", "description": "Consulta SQL.", "license": "MIT", "downloads": 300 }
        ],
        "plugins": [
            {
                "name": "Suite Completa",
                "path": "bundles/suite-dev",
                "category": "bundles",
                "description": "Paquete con skills y MCP.",
                "license": "MIT",
                "downloads": 510,
                "installCommand": "npx claude-code-templates --plugin bundles/suite-dev",
                "contains": { "skills": ["rust-expert"], "mcps": 1 },
                "source": "davila7/claude-code-templates"
            }
        ],
        "settings": [
            { "name": "Modo estricto", "path": "security/strict", "category": "security", "description": "Ajuste de permisos.", "downloads": 45 }
        ],
        "hooks": [
            { "name": "Formatear al guardar", "path": "format/prettier", "category": "format", "description": "Hook post-edición.", "downloads": 88 }
        ],
        "mods": [
            { "name": "Tema compacto", "path": "ui/compact", "category": "ui", "description": "Mod visual.", "downloads": 33, "references": ["notes.md"] }
        ],
        "templates": [],
        "loops": [],
        "sandbox": []
    })
}

#[test]
fn parsea_catalogo_completo_y_resuelve_archivos_por_tipo() {
    let bytes = serde_json::to_vec(&catalogo_ejemplo_json()).unwrap();
    let cat = parsear_catalogo(&bytes).unwrap();
    assert_eq!(cat.version, VERSION_CATALOGO);
    assert_eq!(cat.elementos.len(), 9);
    assert_eq!(cat.conteos.get("skills"), Some(&2));
    assert_eq!(cat.conteos.get("agents"), Some(&1));
    assert_eq!(cat.conteos.get("plugins"), Some(&1));

    let skill = cat.elementos.iter().find(|e| e.id == "skills/development/rust-expert").unwrap();
    assert_eq!(skill.license, None);
    assert_eq!(skill.skillspector.as_ref().unwrap().recommendation, RecomendacionSeguridad::Safe);
    let archivos_skill = resolver_archivos_elemento(skill);
    assert_eq!(archivos_skill.len(), 3);
    assert_eq!(archivos_skill[0].ruta_repo, "cli-tool/components/skills/development/rust-expert/SKILL.md");
    assert_eq!(archivos_skill[1].ruta_repo, "cli-tool/components/skills/development/rust-expert/references/borrowing.md");
    assert_eq!(archivos_skill[2].ruta_repo, "cli-tool/components/skills/development/rust-expert/scripts/check.txt");

    let agent = cat.elementos.iter().find(|e| e.id == "agents/development-team/frontend-developer").unwrap();
    let archivos_agent = resolver_archivos_elemento(agent);
    assert_eq!(archivos_agent[0].ruta_repo, "cli-tool/components/agents/development-team/frontend-developer.md");

    let plugin = cat.elementos.iter().find(|e| e.tipo == TipoElemento::Plugins).unwrap();
    assert!(plugin.install_command.as_deref().unwrap().contains("suite-dev"));
    assert_eq!(plugin.source.as_deref(), Some("davila7/claude-code-templates"));
    assert_eq!(plugin.contains.as_ref().unwrap().resumen.get("mcps"), Some(&1));
}

#[test]
fn rechaza_formato_invalido_y_rutas_peligrosas() {
    assert!(parsear_catalogo(b"no-json").is_err());
    assert!(parsear_catalogo(b"[]").is_err());
    assert!(parsear_catalogo(br#"{"desconocido":[]}"#).is_err());
    assert!(parsear_catalogo(br#"{"skills":"no-lista"}"#).is_err());

    let mut sin_nombre = catalogo_ejemplo_json();
    sin_nombre["skills"][0]["name"] = json!("");
    assert!(parsear_catalogo(&serde_json::to_vec(&sin_nombre).unwrap()).is_err());

    // Una ruta peligrosa nunca se acepta: ese elemento se omite y el resto del catálogo sigue.
    let base = parsear_catalogo(&serde_json::to_vec(&catalogo_ejemplo_json()).unwrap()).unwrap();
    for ruta_mala in ["../secreto", "/etc/passwd", "a\\b", "dev/x?token=1", "dev//doble"] {
        let mut v = catalogo_ejemplo_json();
        v["agents"][0]["path"] = json!(ruta_mala);
        let c = parsear_catalogo(&serde_json::to_vec(&v).unwrap()).unwrap();
        assert_eq!(c.elementos.len(), base.elementos.len() - 1, "{ruta_mala}");
        assert!(c.elementos.iter().all(|e| !e.path.contains("..") && !e.path.starts_with('/')), "{ruta_mala}");
    }

    let mut rec_invalida = catalogo_ejemplo_json();
    rec_invalida["skills"][0]["skillspector"]["recommendation"] = json!("UNKNOWN");
    assert!(parsear_catalogo(&serde_json::to_vec(&rec_invalida).unwrap()).is_err());

    let mut score_malo = catalogo_ejemplo_json();
    score_malo["skills"][0]["skillspector"]["score"] = json!(150);
    assert!(parsear_catalogo(&serde_json::to_vec(&score_malo).unwrap()).is_err());

    let mut ref_mala = catalogo_ejemplo_json();
    ref_mala["skills"][0]["references"] = json!(["../../etc/passwd"]);
    let c = parsear_catalogo(&serde_json::to_vec(&ref_mala).unwrap()).unwrap();
    assert!(c.elementos.iter().all(|e| e.references.iter().all(|r| !r.contains(".."))));

    let mut descargas_neg = catalogo_ejemplo_json();
    descargas_neg["mcps"][0]["downloads"] = json!(-5);
    assert!(parsear_catalogo(&serde_json::to_vec(&descargas_neg).unwrap()).is_err());
}

#[test]
fn busca_filtra_y_pagina_catalogo_grande_sin_trabar() {
    let mut skills = Vec::with_capacity(1_200);
    for i in 0..1_200usize {
        skills.push(json!({
            "name": if i == 777 { "Especial Quimera".to_string() } else { format!("Skill {i:04}") },
            "path": format!("cat-{}/skill-{i:04}", i % 10),
            "category": format!("cat-{}", i % 10),
            "description": format!("Descripción de prueba número {i}"),
            "author": format!("autor-{}", i % 5),
            "downloads": i as u64,
            "skillspector": {
                "score": 90,
                "recommendation": if i % 20 == 0 { "DO_NOT_INSTALL" } else { "SAFE" },
                "issueCount": 0
            }
        }));
    }
    let bytes = serde_json::to_vec(&json!({ "skills": skills })).unwrap();
    let cat = parsear_catalogo(&bytes).unwrap();
    assert_eq!(cat.elementos.len(), 1_200);

    let pagina1 = consultar(
        None,
        "prueba",
        &cat,
        &FiltroCatalogo { tipo: Some("skills".into()), pagina: Some(1), limite: Some(48), ..Default::default() },
        "https://aitmpl.com/components.json".into(),
        1_795_910_400,
        true,
        String::new(),
    ).unwrap();
    assert_eq!(pagina1.total_filtrados, 1_140);
    assert_eq!(pagina1.items.len(), 48);
    assert_eq!(pagina1.total_paginas, 24);
    assert_eq!(pagina1.items[0].downloads, 1_199);

    let buscado = consultar(
        None,
        "prueba",
        &cat,
        &FiltroCatalogo { texto: Some("especial quimera".into()), ..Default::default() },
        "https://aitmpl.com/components.json".into(),
        1_795_910_400,
        true,
        String::new(),
    ).unwrap();
    assert_eq!(buscado.total_filtrados, 1);
    assert_eq!(buscado.items[0].name, "Especial Quimera");

    let bloqueados = consultar(
        None,
        "prueba",
        &cat,
        &FiltroCatalogo { seguridad: Some("DO_NOT_INSTALL".into()), mostrar_bloqueadas: true, ..Default::default() },
        "https://aitmpl.com/components.json".into(),
        1_795_910_400,
        true,
        String::new(),
    ).unwrap();
    assert_eq!(bloqueados.total_filtrados, 60);

    let det = detalle(&cat, "skills/cat-7/skill-0777").unwrap();
    assert_eq!(det.name, "Especial Quimera");
    assert_eq!(det.archivos[0].nombre, "SKILL.md");
}

#[test]
fn valida_tendencias_empresas_y_github() {
    let trending = json!({
        "lastUpdated": "2026-11-30T10:00:00Z",
        "trending": {
            "skills": [{
                "id": "s1", "name": "Rust", "category": "dev", "path": "dev/rust",
                "downloadsToday": 12, "downloadsWeek": 80, "downloadsMonth": 300,
                "downloadsTotal": 900, "installersWeek": 50, "installersPrevWeek": 30
            }]
        },
        "rising": [{
            "type": "skills", "name": "Rust", "category": "dev", "path": "dev/rust",
            "installersWeek": 50, "installersPrevWeek": 30, "downloadsTotal": 900
        }]
    });
    let t = parsear_tendencias(&serde_json::to_vec(&trending).unwrap()).unwrap();
    assert_eq!(t.trending["skills"].len(), 1);
    assert_eq!(t.rising.len(), 1);
    assert!(parsear_tendencias(b"{}").is_err());

    let companies = json!({
        "companies": [{
            "slug": "anthropic", "name": "Anthropic", "description": "Oficial",
            "website": "https://anthropic.com", "github": "anthropics",
            "components": ["skills/dev/a"], "official": true, "installs": 1000,
            "counts": { "skills": 5 }, "lastAdded": "2026-11-29"
        }]
    });
    let e = parsear_empresas(&serde_json::to_vec(&companies).unwrap()).unwrap();
    assert_eq!(e.companies.len(), 1);
    assert!(e.companies[0].official);
    assert!(parsear_empresas(br#"{"companies":"mal"}"#).is_err());

    assert_eq!(parsear_repo_github(Some("davila7/claude-code-templates")), Some(("davila7".into(), "claude-code-templates".into())));
    assert_eq!(parsear_repo_github(Some("https://github.com/openai/codex.git")), Some(("openai".into(), "codex".into())));
    assert_eq!(parsear_repo_github(Some("https://evil.example/a/b")), None);
    assert_eq!(parsear_repo_github(Some("autor/../mal")), None);

    let q = construir_consulta_github("recientes", None, None, "2026-11-22").unwrap();
    assert!(q.contains("pushed:>=2026-11-22"));
    assert!(construir_consulta_github("busqueda", None, Some("repo:privado/x"), "2026-11-22").is_err());
    let gh = json!({
        "incomplete_results": false,
        "items": [{
            "name": "mi-skill", "owner": { "login": "autor1" }, "description": "Texto seguro",
            "stargazers_count": 42, "license": { "spdx_id": "MIT" },
            "created_at": "2026-01-01T00:00:00Z", "pushed_at": "2026-11-29T00:00:00Z"
        }]
    });
    let (repos, parcial) = parsear_respuesta_github(&serde_json::to_vec(&gh).unwrap()).unwrap();
    assert!(!parcial);
    assert_eq!(repos.len(), 1);
    assert_eq!(repos[0].estrellas, 42);
}

#[test]
fn cache_en_disco_comandos_y_proteccion_de_enlaces() {
    let dir = temporal();
    let estado_inicial = comando(&dir, "estado_cache", json!({})).unwrap();
    assert_eq!(estado_inicial["disponible"], false);
    assert!(comando(&dir, "desconocida", json!({})).is_err());

    let cat = parsear_catalogo(&serde_json::to_vec(&catalogo_ejemplo_json()).unwrap()).unwrap();
    guardar_catalogo(&dir, "https://aitmpl.com/components.json", 1_000, &cat).unwrap();
    let leido = leer_catalogo(&dir).unwrap();
    assert_eq!(leido.catalogo.elementos.len(), 9);
    assert_eq!(TTL_CATALOGO_SEGS, 86_400);
    assert!(es_vigente(1_000, 1_000 + TTL_CATALOGO_SEGS - 1, TTL_CATALOGO_SEGS));
    assert!(!es_vigente(1_000, 1_000 + TTL_CATALOGO_SEGS, TTL_CATALOGO_SEGS));

    let buscado = comando(&dir, "buscar_cache", json!({ "tipo": "plugins" })).unwrap();
    assert_eq!(buscado["totalFiltrados"], 1);
    let det = comando(&dir, "detalle_cache", json!({ "id": "plugins/bundles/suite-dev" })).unwrap();
    assert_eq!(det["name"], "Suite Completa");

    let contenido = "# SKILL\nContenido de prueba";
    let reg = CacheArchivo {
        version: VERSION_CATALOGO,
        clave: "k1".into(),
        ruta_repo: "cli-tool/components/skills/dev/rust/SKILL.md".into(),
        nombre: "SKILL.md".into(),
        fuente: "https://raw.githubusercontent.com/davila7/claude-code-templates/main/cli-tool/components/skills/dev/rust/SKILL.md".into(),
        actualizado_en: 2_000,
        sha256: sha256_hex(contenido.as_bytes()),
        sha256_original: None,
        bytes: contenido.len(),
        contenido: contenido.into(),
    };
    guardar_archivo(&dir, &reg).unwrap();
    assert_eq!(leer_archivo(&dir, "k1").unwrap().contenido, contenido);

    comando(&dir, "limpiar_cache", json!({})).unwrap();
    assert!(leer_catalogo(&dir).is_none());

    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("otro.json"), dir.join("catalogo.json")).unwrap();
        assert!(leer_catalogo(&dir).is_none());
        assert!(guardar_catalogo(&dir, "https://aitmpl.com/components.json", 1_000, &cat).is_err());
    }

    fs::remove_dir_all(&dir).unwrap();
}
