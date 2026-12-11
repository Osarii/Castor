use super::{
    comando,
    esquema::{
        parsear_catalogo, resolver_archivos_elemento, ElementoCatalogo, RecomendacionSeguridad,
        TipoElemento,
    },
    instalacion::{
        aprobar_propuesta, descartar_propuesta, es_tipo_instalable, leer_instalado,
        listar_instalados, parsear_commit_github, preparar_propuesta, quitar_instalado,
        ruta_relativa_desde_archivo, validar_commit_sha, validar_contenido_texto,
        validar_politica_y_seguridad, validar_proyecto_id, validar_raiz_datos_quimera,
        validar_ruta_instalacion, ArchivoDescargado, CommitRemoto, EstadoCambioArchivo,
        SolicitudAprobacion, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO, MAX_BYTES_ELEMENTO,
        TTL_PROPUESTA_SEGS,
    },
};
use serde_json::json;
use std::{fs, path::PathBuf};

const COMMIT_A: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn huella_publica_v1_usa_utf8_lf_rutas_ordenadas_y_bytes_decimales() {
    let archivos = vec![("z.md".into(), "b".repeat(64), 12), ("a.md".into(), "a".repeat(64), 3)];
    assert_eq!(super::instalacion_tipos::calcular_sha256_conjunto(COMMIT_A, &archivos),
        "4698d4a94b89d0bce7a0d044e089251dcbd87cc7d7f4bfa6225e4b913ead3884");
}
const COMMIT_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

fn temporal() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quimera-l3-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn catalogo_l3() -> Vec<ElementoCatalogo> {
    let valor = json!({
        "skills": [
            {
                "name": "Experto Rust",
                "path": "development/rust-expert",
                "category": "development",
                "description": "Guía de Rust seguro.",
                "author": "comunidad",
                "repo": "davila7/claude-code-templates",
                "version": "1.0.0",
                "license": null,
                "references": ["references/borrowing.md"],
                "skillspector": { "score": 96, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
            },
            {
                "name": "Skill Bloqueada",
                "path": "security/peligrosa",
                "category": "security",
                "description": "No segura.",
                "skillspector": { "score": 15, "severity": "critical", "recommendation": "DO_NOT_INSTALL", "issueCount": 4 }
            }
        ],
        "agents": [
            {
                "name": "Arquitecto UI",
                "path": "team/frontend-dev",
                "category": "team",
                "description": "Especialista en interfaz.",
                "author": "equipo-ui",
                "license": "MIT",
                "skillspector": { "score": 72, "severity": "medium", "recommendation": "CAUTION", "issueCount": 2 }
            }
        ],
        "commands": [
            {
                "name": "Revisar PR",
                "path": "git/review-pr",
                "category": "git",
                "description": "Lista de revisión.",
                "license": "MIT"
            }
        ],
        "mcps": [
            { "name": "Postgres", "path": "db/postgres", "category": "db", "description": "MCP SQL." }
        ],
        "plugins": [
            { "name": "Suite", "path": "bundles/suite", "category": "bundles", "description": "Plugin." }
        ],
        "settings": [
            { "name": "Estricto", "path": "sec/strict", "category": "sec", "description": "Ajuste." }
        ],
        "hooks": [
            { "name": "Prettier", "path": "fmt/prettier", "category": "fmt", "description": "Hook." }
        ],
        "mods": [
            { "name": "Compacto", "path": "ui/compact", "category": "ui", "description": "Mod." }
        ]
    });
    parsear_catalogo(&serde_json::to_vec(&valor).unwrap())
        .unwrap()
        .elementos
}

fn buscar_el(lista: &[ElementoCatalogo], id: &str) -> ElementoCatalogo {
    lista.iter().find(|e| e.id == id).unwrap().clone()
}

fn commit(sha: &str) -> CommitRemoto {
    CommitRemoto {
        sha: sha.into(),
        fecha: Some("2026-12-01T00:00:00Z".into()),
        fuente: "https://api.github.com/repos/davila7/claude-code-templates/commits/main".into(),
    }
}

#[test]
fn politica_tipos_seguridad_y_commit_son_estrictos() {
    assert!(es_tipo_instalable(TipoElemento::Skills));
    assert!(es_tipo_instalable(TipoElemento::Agents));
    assert!(es_tipo_instalable(TipoElemento::Commands));
    for no_inst in [
        TipoElemento::Mcps,
        TipoElemento::Plugins,
        TipoElemento::Settings,
        TipoElemento::Hooks,
        TipoElemento::Mods,
        TipoElemento::Templates,
        TipoElemento::Loops,
        TipoElemento::Sandbox,
    ] {
        assert!(!es_tipo_instalable(no_inst));
        assert!(validar_politica_y_seguridad(no_inst, None)
            .unwrap_err()
            .starts_with("BIBLIOTECA_POLITICA:"));
    }

    let lista = catalogo_l3();
    let bloqueada = buscar_el(&lista, "skills/security/peligrosa");
    assert!(validar_politica_y_seguridad(bloqueada.tipo, bloqueada.skillspector.as_ref())
        .unwrap_err()
        .starts_with("BIBLIOTECA_BLOQUEADO:"));

    let agente = buscar_el(&lista, "agents/team/frontend-dev");
    assert_eq!(
        validar_politica_y_seguridad(agente.tipo, agente.skillspector.as_ref()).unwrap(),
        true
    );

    assert_eq!(validar_commit_sha(&COMMIT_A.to_uppercase()).unwrap(), COMMIT_A);
    assert!(validar_commit_sha("main").is_err());
    assert!(validar_commit_sha("1234").is_err());

    let gh_commit = json!({
        "sha": COMMIT_A,
        "commit": { "committer": { "date": "2026-11-30T18:00:00Z" } }
    });
    let parsed = parsear_commit_github(&serde_json::to_vec(&gh_commit).unwrap(), "https://api.github.com").unwrap();
    assert_eq!(parsed.sha, COMMIT_A);
    assert_eq!(parsed.fecha.as_deref(), Some("2026-11-30T18:00:00Z"));
    assert!(parsear_commit_github(br#"{"sha":"corto"}"#, "x").is_err());
    assert!(parsear_commit_github(b"[]", "x").is_err());
}

#[test]
fn rutas_seguras_solo_texto_limites_y_destinos_prohibidos() {
    assert!(validar_proyecto_id("proy-demo_01").is_ok());
    for malo in ["", "..", ".oculto", "~/.claude", "a/b", "a\\b", "proy:1", "con espacio"] {
        assert!(validar_proyecto_id(malo).is_err(), "{malo}");
    }

    assert!(validar_ruta_instalacion("SKILL.md").is_ok());
    assert!(validar_ruta_instalacion("references/borrowing.md").is_ok());
    for mala in [
        "../escape.md",
        "/etc/passwd",
        ".claude/settings.json",
        "sub/.git/config",
        "sub/.codex/a.md",
        "sub/.gemini/a.md",
        ".oculto.md",
        "CON.md",
        "binario.exe",
        "imagen.png",
        "modulo.wasm",
        "a/b/c/d/e/f/g/h/i.md",
    ] {
        assert!(validar_ruta_instalacion(mala).is_err(), "{mala}");
    }

    assert!(validar_contenido_texto("SKILL.md", b"# Hola\n\tTexto UTF-8 con acento: \xc3\xa1").is_ok());
    assert!(validar_contenido_texto("SKILL.md", &[0xFF, 0xFE]).is_err());
    assert!(validar_contenido_texto("SKILL.md", b"hola\0mundo").is_err());
    assert!(validar_contenido_texto("SKILL.md", b"hola\x07campana").is_err());
    assert!(validar_contenido_texto("SKILL.md", &vec![b'a'; MAX_BYTES_ARCHIVO + 1]).is_err());

    for prohibido in [
        PathBuf::from("/tmp/usuario/.claude/biblioteca"),
        PathBuf::from("/tmp/usuario/.codex/skills"),
        PathBuf::from("/tmp/usuario/.gemini/extensions"),
    ] {
        assert!(validar_raiz_datos_quimera(&prohibido)
            .unwrap_err()
            .starts_with("BIBLIOTECA_DESTINO:"));
    }
}

#[test]
fn flujo_completo_aprobar_actualizar_y_quitar_por_proyecto() {
    let dir = temporal();
    let lista = catalogo_l3();
    let skill = buscar_el(&lista, "skills/development/rust-expert");
    let archivos_res = resolver_archivos_elemento(&skill);
    assert_eq!(ruta_relativa_desde_archivo(&skill, &archivos_res[0]).unwrap(), "SKILL.md");
    assert_eq!(
        ruta_relativa_desde_archivo(&skill, &archivos_res[1]).unwrap(),
        "references/borrowing.md"
    );

    let prop = preparar_propuesta(
        &dir,
        "proy-alpha",
        Some("Proyecto Alpha"),
        &skill,
        &commit(COMMIT_A),
        &[
            ArchivoDescargado {
                nombre: "SKILL.md".into(),
                ruta_repo: archivos_res[0].ruta_repo.clone(),
                ruta_relativa: "SKILL.md".into(),
                bytes: b"# Experto Rust\nReglas v1".to_vec(),
            },
            ArchivoDescargado {
                nombre: "references/borrowing.md".into(),
                ruta_repo: archivos_res[1].ruta_repo.clone(),
                ruta_relativa: "references/borrowing.md".into(),
                bytes: b"Notas sobre borrowing v1".to_vec(),
            },
        ],
        1_000,
    )
    .unwrap();

    assert!(!prop.es_actualizacion);
    assert!(prop.hay_cambios);
    assert_eq!(prop.license, None);
    assert_eq!(prop.archivos.len(), 2);

    // Rechaza si no vio TODOS los archivos.
    let falta_archivo = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-alpha".into(),
            propuesta_id: prop.propuesta_id.clone(),
            commit_sha: prop.commit_sha.clone(),
            sha256_total: prop.sha256_total.clone(),
            archivos_revisados: vec!["SKILL.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_010,
    );
    assert!(falta_archivo.unwrap_err().starts_with("BIBLIOTECA_APROBACION:"));

    // Rechaza si el sha256 no coincide.
    let sha_malo = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-alpha".into(),
            propuesta_id: prop.propuesta_id.clone(),
            commit_sha: prop.commit_sha.clone(),
            sha256_total: "0".repeat(64),
            archivos_revisados: vec!["SKILL.md".into(), "references/borrowing.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_010,
    );
    assert!(sha_malo.unwrap_err().starts_with("BIBLIOTECA_INTEGRIDAD:"));

    // Aprueba viendo todos los archivos.
    let instalado = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-alpha".into(),
            propuesta_id: prop.propuesta_id.clone(),
            commit_sha: prop.commit_sha.clone(),
            sha256_total: prop.sha256_total.clone(),
            archivos_revisados: vec!["SKILL.md".into(), "references/borrowing.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_020,
    )
    .unwrap();
    assert_eq!(instalado.commit_sha, COMMIT_A);
    assert_eq!(instalado.archivos.len(), 2);

    // La propuesta es de un solo uso.
    assert!(aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-alpha".into(),
            propuesta_id: prop.propuesta_id.clone(),
            commit_sha: prop.commit_sha.clone(),
            sha256_total: prop.sha256_total.clone(),
            archivos_revisados: vec!["SKILL.md".into(), "references/borrowing.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_025,
    )
    .is_err());

    // Aislamiento por proyecto: proy-beta no tiene nada.
    assert_eq!(listar_instalados(&dir, "proy-alpha", None, None).unwrap().total, 1);
    assert_eq!(listar_instalados(&dir, "proy-beta", None, None).unwrap().total, 0);

    // Lectura local verifica integridad sha256.
    let leido = leer_instalado(&dir, "proy-alpha", &skill.id).unwrap();
    assert_eq!(leido.archivos.len(), 2);
    assert!(leido.archivos.iter().all(|a| a.integro));

    // Actualización con el mismo commit y contenido indica hay_cambios = false.
    let sin_cambios = preparar_propuesta(
        &dir,
        "proy-alpha",
        Some("Proyecto Alpha"),
        &skill,
        &commit(COMMIT_A),
        &[
            ArchivoDescargado {
                nombre: "SKILL.md".into(),
                ruta_repo: archivos_res[0].ruta_repo.clone(),
                ruta_relativa: "SKILL.md".into(),
                bytes: b"# Experto Rust\nReglas v1".to_vec(),
            },
            ArchivoDescargado {
                nombre: "references/borrowing.md".into(),
                ruta_repo: archivos_res[1].ruta_repo.clone(),
                ruta_relativa: "references/borrowing.md".into(),
                bytes: b"Notas sobre borrowing v1".to_vec(),
            },
        ],
        1_100,
    )
    .unwrap();
    assert!(sin_cambios.es_actualizacion);
    assert!(!sin_cambios.hay_cambios);
    assert!(descartar_propuesta(&dir, &sin_cambios.propuesta_id).unwrap());

    // Actualización con nuevo commit y archivo modificado + eliminado pide aprobar de nuevo.
    let prop_v2 = preparar_propuesta(
        &dir,
        "proy-alpha",
        Some("Proyecto Alpha"),
        &skill,
        &commit(COMMIT_B),
        &[ArchivoDescargado {
            nombre: "SKILL.md".into(),
            ruta_repo: archivos_res[0].ruta_repo.clone(),
            ruta_relativa: "SKILL.md".into(),
            bytes: b"# Experto Rust\nReglas v2".to_vec(),
        }],
        1_200,
    )
    .unwrap();
    assert!(prop_v2.es_actualizacion);
    assert!(prop_v2.hay_cambios);
    assert_eq!(prop_v2.commit_anterior.as_deref(), Some(COMMIT_A));
    assert_eq!(prop_v2.archivos[0].estado_cambio, EstadoCambioArchivo::Modificado);
    assert_eq!(prop_v2.archivos_eliminados, vec!["references/borrowing.md"]);

    // Mientras no se apruebe v2, sigue instalada v1.
    assert_eq!(
        leer_instalado(&dir, "proy-alpha", &skill.id).unwrap().elemento.commit_sha,
        COMMIT_A
    );

    let actualizado = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-alpha".into(),
            propuesta_id: prop_v2.propuesta_id.clone(),
            commit_sha: COMMIT_B.into(),
            sha256_total: prop_v2.sha256_total.clone(),
            archivos_revisados: vec!["SKILL.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_210,
    )
    .unwrap();
    assert_eq!(actualizado.commit_sha, COMMIT_B);
    assert_eq!(actualizado.instalado_en, 1_020);
    assert_eq!(actualizado.actualizado_en, 1_210);
    assert_eq!(actualizado.archivos.len(), 1);

    let leido_v2 = leer_instalado(&dir, "proy-alpha", &skill.id).unwrap();
    assert_eq!(leido_v2.archivos.len(), 1);
    assert!(leido_v2.archivos[0].contenido.contains("Reglas v2"));

    // Consulta y filtros mediante comando.
    let listado = comando(
        &dir,
        "listar_instalados",
        json!({ "proyectoId": "proy-alpha", "tipo": "skills", "texto": "rust" }),
    )
    .unwrap();
    assert_eq!(listado["total"], 1);
    let detalle_cmd = comando(
        &dir,
        "detalle_instalado",
        json!({ "proyectoId": "proy-alpha", "id": skill.id }),
    )
    .unwrap();
    assert_eq!(detalle_cmd["archivos"][0]["integro"], true);

    // Quitar mediante despacho de comando y verificar idempotencia directa.
    let res_quitar = comando(
        &dir,
        "quitar_instalado",
        json!({ "proyectoId": "proy-alpha", "id": skill.id }),
    )
    .unwrap();
    assert_eq!(res_quitar["quitado"], true);
    assert_eq!(quitar_instalado(&dir, "proy-alpha", &skill.id, 1_300).unwrap(), false);
    assert_eq!(listar_instalados(&dir, "proy-alpha", None, None).unwrap().total, 0);

    #[cfg(unix)]
    {
        let enlace = dir.join("enlace-proy");
        std::os::unix::fs::symlink(dir.join("proyectos"), &enlace).unwrap();
        assert!(listar_instalados(&enlace, "proy-alpha", None, None).is_err());
    }

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn caution_exige_confirmacion_y_bloquea_do_not_install_y_limites() {
    let dir = temporal();
    let lista = catalogo_l3();

    let bloqueada = buscar_el(&lista, "skills/security/peligrosa");
    let err_bloq = preparar_propuesta(
        &dir,
        "proy-1",
        None,
        &bloqueada,
        &commit(COMMIT_A),
        &[ArchivoDescargado {
            nombre: "SKILL.md".into(),
            ruta_repo: "cli-tool/components/skills/security/peligrosa/SKILL.md".into(),
            ruta_relativa: "SKILL.md".into(),
            bytes: b"# Malo".to_vec(),
        }],
        2_000,
    )
    .unwrap_err();
    assert!(err_bloq.starts_with("BIBLIOTECA_BLOQUEADO:"));

    let agente_caution = buscar_el(&lista, "agents/team/frontend-dev");
    assert_eq!(
        agente_caution.skillspector.as_ref().unwrap().recommendation,
        RecomendacionSeguridad::Caution
    );
    let prop_caution = preparar_propuesta(
        &dir,
        "proy-1",
        Some("Uno"),
        &agente_caution,
        &commit(COMMIT_A),
        &[ArchivoDescargado {
            nombre: "frontend-dev.md".into(),
            ruta_repo: "cli-tool/components/agents/team/frontend-dev.md".into(),
            ruta_relativa: "frontend-dev.md".into(),
            bytes: b"# Agente UI\nSolo texto".to_vec(),
        }],
        2_000,
    )
    .unwrap();
    assert!(prop_caution.requiere_confirmar_precaucion);

    // Sin acepto_precaucion falla.
    let sin_aviso = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_caution.propuesta_id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_caution.sha256_total.clone(),
            archivos_revisados: vec!["frontend-dev.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        2_010,
    )
    .unwrap_err();
    assert!(sin_aviso.starts_with("BIBLIOTECA_APROBACION:"));

    // Propuesta expirada falla.
    let expirada = aprobar_propuesta(
        &dir,
        &SolicitudAprobacion {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_caution.propuesta_id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_caution.sha256_total.clone(),
            archivos_revisados: vec!["frontend-dev.md".into()],
            acepto_precaucion: true,
            aprobado: true,
        },
        2_000 + TTL_PROPUESTA_SEGS,
    )
    .unwrap_err();
    assert!(expirada.starts_with("BIBLIOTECA_PROPUESTA:"));

    // Límite de cantidad de archivos y bytes totales.
    let cmd = buscar_el(&lista, "commands/git/review-pr");
    let demasiados: Vec<ArchivoDescargado> = (0..=MAX_ARCHIVOS_ELEMENTO)
        .map(|i| ArchivoDescargado {
            nombre: format!("f{i}.md"),
            ruta_repo: format!("cli-tool/components/commands/git/f{i}.md"),
            ruta_relativa: format!("f{i}.md"),
            bytes: b"ok".to_vec(),
        })
        .collect();
    assert!(preparar_propuesta(&dir, "proy-1", None, &cmd, &commit(COMMIT_A), &demasiados, 2_100)
        .unwrap_err()
        .starts_with("BIBLIOTECA_LIMITE:"));

    let permitidos = preparar_propuesta(&dir, "proy-1", None, &cmd, &commit(COMMIT_A), &demasiados[..256], 2_100).unwrap();
    assert_eq!(permitidos.archivos.len(), 256);

    let mucho_peso: Vec<ArchivoDescargado> = (0..17)
        .map(|i| ArchivoDescargado {
            nombre: format!("g{i}.md"),
            ruta_repo: format!("cli-tool/components/commands/git/g{i}.md"),
            ruta_relativa: format!("g{i}.md"),
            bytes: vec![b'x'; MAX_BYTES_ARCHIVO],
        })
        .collect();
    assert!(mucho_peso.len() * MAX_BYTES_ARCHIVO > MAX_BYTES_ELEMENTO);
    assert!(preparar_propuesta(&dir, "proy-1", None, &cmd, &commit(COMMIT_A), &mucho_peso, 2_100)
        .unwrap_err()
        .starts_with("BIBLIOTECA_LIMITE:"));

    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn instala_skill_de_cien_archivos_sin_perder_referencias() {
    let referencias: Vec<String> = (1..100).map(|i| format!("rules/regla-{i}.md")).collect();
    let catalogo = parsear_catalogo(&serde_json::to_vec(&json!({"skills": [{
        "name": "React", "path": "development/react", "category": "development",
        "description": "Reglas React", "references": referencias
    }]})).unwrap()).unwrap();
    let el = &catalogo.elementos[0];
    let archivos = resolver_archivos_elemento(el);
    assert_eq!(archivos.len(), 100);
    assert_eq!(super::consulta::resumen_elemento(el).archivos_cantidad, 100);
    let descargados: Vec<_> = archivos.iter().map(|a| ArchivoDescargado {
        nombre: a.nombre.clone(), ruta_repo: a.ruta_repo.clone(),
        ruta_relativa: ruta_relativa_desde_archivo(el, a).unwrap(), bytes: b"Regla segura de texto".to_vec(),
    }).collect();
    instalar_y_verificar_grande(el, &descargados);
}

#[test]
fn instala_cuatro_mib_inclusivos_aun_con_json_escapado() {
    let el = buscar_el(&catalogo_l3(), "skills/development/rust-expert");
    let archivos: Vec<_> = (0..16).map(|i| ArchivoDescargado {
        nombre: format!("regla-{i}.md"), ruta_repo: format!("skills/rust/regla-{i}.md"),
        ruta_relativa: format!("regla-{i}.md"), bytes: vec![b'"'; MAX_BYTES_ARCHIVO],
    }).collect();
    assert_eq!(archivos.len() * MAX_BYTES_ARCHIVO, MAX_BYTES_ELEMENTO);
    assert_eq!(MAX_BYTES_ELEMENTO, super::aportes::MAX_BYTES_ENTREGA_L3);
    assert_eq!(MAX_ARCHIVOS_ELEMENTO, super::aportes::MAX_ARCHIVOS_ENTREGA_L3);
    instalar_y_verificar_grande(&el, &archivos);
}

fn instalar_y_verificar_grande(el: &ElementoCatalogo, archivos: &[ArchivoDescargado]) {
    let dir = temporal();
    let propuesta = preparar_propuesta(&dir, "grande", None, el, &commit(COMMIT_A), archivos, 1_000).unwrap();
    let instalado = aprobar_propuesta(&dir, &SolicitudAprobacion {
        proyecto_id: "grande".into(), propuesta_id: propuesta.propuesta_id,
        commit_sha: propuesta.commit_sha, sha256_total: propuesta.sha256_total,
        archivos_revisados: propuesta.archivos.iter().map(|a| a.ruta_relativa.clone()).collect(),
        acepto_precaucion: false, aprobado: true,
    }, 1_001).unwrap();
    assert_eq!(instalado.archivos.len(), archivos.len());
    let detalle = leer_instalado(&dir, "grande", &el.id).unwrap();
    assert_eq!(detalle.archivos.len(), archivos.len());
    assert!(detalle.archivos.iter().all(|a| a.integro));
    assert_eq!(detalle.archivos.iter().map(|a| a.bytes).sum::<usize>(), archivos.iter().map(|a| a.bytes.len()).sum::<usize>());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn catalogo_informa_todos_los_archivos_aunque_no_quepan() {
    let referencias: Vec<String> = (1..300).map(|i| format!("rules/regla-{i}.md")).collect();
    let catalogo = parsear_catalogo(&serde_json::to_vec(&json!({"skills": [{
        "name": "Grande", "path": "development/grande", "category": "development",
        "description": "Reglas", "references": referencias
    }]})).unwrap()).unwrap();
    assert_eq!(catalogo.elementos[0].references.len(), 299);
    assert_eq!(super::consulta::resumen_elemento(&catalogo.elementos[0]).archivos_cantidad, 300);
}

#[test]
fn bytes_del_cache_son_desconocidos_hasta_tener_todos_los_archivos() {
    use super::{cache::{guardar_archivo, CacheArchivo}, consulta::bytes_cacheados, esquema::VERSION_CATALOGO};
    let dir = temporal();
    let el = buscar_el(&catalogo_l3(), "skills/development/rust-expert");
    let archivos = resolver_archivos_elemento(&el);
    assert_eq!(bytes_cacheados(&dir, &el.id, &archivos), None);
    for (i, a) in archivos.iter().enumerate() {
        guardar_archivo(&dir, &CacheArchivo {
            version: VERSION_CATALOGO, clave: format!("{}:{}", el.id, a.ruta_repo),
            ruta_repo: a.ruta_repo.clone(), nombre: a.nombre.clone(), fuente: "prueba".into(),
            actualizado_en: 1_000, sha256: "a".repeat(64), sha256_original: None,
            bytes: 7, contenido: "pruebas".into(),
        }).unwrap();
        if i == 0 { assert_eq!(bytes_cacheados(&dir, &el.id, &archivos), None); }
    }
    assert_eq!(bytes_cacheados(&dir, &el.id, &archivos), Some(14));
    fs::remove_dir_all(dir).unwrap();
}
