use super::{
    aportes::{comprobar_integridad_proyecto, estado_uso_agentes},
    comando,
    esquema::{parsear_catalogo, ElementoCatalogo, TipoElemento},
    instalacion::{ArchivoDescargado, CommitRemoto},
    reforzado::{
        activar_reforzado, aprobar_propuesta_reforzada, desactivar_reforzado,
        descartar_propuesta_reforzada, leer_reforzado, listar_reforzados,
        preparar_propuesta_reforzada, quitar_reforzado,
    },
    reforzado_analisis::{
        analizar_elemento_reforzado, es_env_prohibida, es_ruta_bloqueada_por_politica,
        extraer_rutas_adicionales_plugin, generar_mcp_config_json,
    },
    reforzado_tipos::{
        es_tipo_reforzado, validar_politica_reforzada, SolicitudActivacionReforzada,
        SolicitudAprobacionReforzada, TransporteMcp,
    },
};
use crate::{
    agents::{ConfigAgentes, EjecutorAgentes},
    contratos::Nivel,
    isolation::{Aislamiento, CanalSalida, ModoAislamiento, SalidaAislada, SolicitudAislada},
    mission::{
        AsignacionMision, ConfigModelo, ManifiestoMision, PresupuestoManifiesto, ProyectoManifiesto,
    },
    runner::EjecutorMision,
    safe_git::inicializar_repo_desechable,
};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{atomic::AtomicBool, Arc, Mutex},
};
use uuid::Uuid;

const COMMIT_A: &str = "0123456789abcdef0123456789abcdef01234567";
const COMMIT_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

#[path = "reforzado_copia_tests.rs"]
mod copia;

#[path = "reforzado_auditoria_tests.rs"]
mod auditoria;

fn temporal(prefijo: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quimera-l5-{prefijo}-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn commit(sha: &str) -> CommitRemoto {
    CommitRemoto {
        sha: sha.into(),
        fecha: Some("2026-12-01T12:00:00Z".into()),
        fuente: "https://api.github.com/repos/davila7/claude-code-templates/commits/main".into(),
    }
}

fn catalogo_l5() -> Vec<ElementoCatalogo> {
    let valor = json!({
        "mcps": [
            {
                "name": "Postgres MCP",
                "path": "database/postgres",
                "category": "database",
                "description": "Consultas SQL por MCP.",
                "author": "comunidad",
                "license": "MIT",
                "skillspector": { "score": 91, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
            },
            {
                "name": "MCP Precaución",
                "path": "web/fetch",
                "category": "web",
                "description": "MCP remoto HTTP.",
                "skillspector": { "score": 68, "severity": "medium", "recommendation": "CAUTION", "issueCount": 2 }
            },
            {
                "name": "MCP Bloqueado",
                "path": "sec/malo",
                "category": "sec",
                "description": "No seguro.",
                "skillspector": { "score": 8, "severity": "critical", "recommendation": "DO_NOT_INSTALL", "issueCount": 5 }
            }
        ],
        "plugins": [
            {
                "name": "Plugin Mixto",
                "path": "bundles/mixto",
                "category": "bundles",
                "description": "Trae MCP, guía y hooks bloqueados.",
                "license": "MIT",
                "installCommand": "npx claude-code-templates --plugin bundles/mixto",
                "contains": { "hooks": 2, "settings": 1, "mods": 1, "mcps": 1, "skills": 1 }
            },
            {
                "name": "Plugin Solo Hooks",
                "path": "bundles/solo-hooks",
                "category": "bundles",
                "description": "Solo trae hooks y ajustes.",
                "contains": { "hooks": 2, "settings": 1 }
            }
        ],
        "hooks": [
            { "name": "PreCommit", "path": "git/pre", "category": "git", "description": "Hook." }
        ],
        "settings": [
            { "name": "Permisos", "path": "sec/perm", "category": "sec", "description": "Ajuste." }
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

#[test]
fn politica_bloquea_hooks_ajustes_mods_do_not_install_y_env_peligrosas() {
    assert!(es_tipo_reforzado(TipoElemento::Mcps));
    assert!(es_tipo_reforzado(TipoElemento::Plugins));
    for prohibido in [
        TipoElemento::Hooks,
        TipoElemento::Settings,
        TipoElemento::Mods,
        TipoElemento::Skills,
        TipoElemento::Agents,
        TipoElemento::Commands,
    ] {
        assert!(!es_tipo_reforzado(prohibido));
        assert!(validar_politica_reforzada(prohibido, None)
            .unwrap_err()
            .starts_with("BIBLIOTECA_POLITICA:"));
    }

    let lista = catalogo_l5();
    let bloq = buscar_el(&lista, "mcps/sec/malo");
    assert!(validar_politica_reforzada(bloq.tipo, bloq.skillspector.as_ref())
        .unwrap_err()
        .starts_with("BIBLIOTECA_BLOQUEADO:"));

    for ruta in ["hooks/pre.json", "hooks.json", "settings.json", "mods/ui.json", "sub/settings.local.json"] {
        assert!(es_ruta_bloqueada_por_politica(ruta).is_some(), "{ruta}");
    }
    assert!(es_ruta_bloqueada_por_politica("mcp.json").is_none());
    assert!(es_ruta_bloqueada_por_politica("README.md").is_none());

    for env_mala in [
        "PATH",
        "LD_PRELOAD",
        "DYLD_INSERT_LIBRARIES",
        "CLAUDE_CONFIG_DIR",
        "ANTHROPIC_API_KEY",
        "OPENAI_API_KEY",
        "NODE_OPTIONS",
        "HTTPS_PROXY",
    ] {
        assert!(es_env_prohibida(env_mala), "{env_mala}");
    }
    assert!(!es_env_prohibida("MI_SERVICIO_TOKEN"));
}

#[test]
fn analiza_ejecuciones_conexiones_y_bloquea_hooks_dentro_de_plugins() {
    let mcp_json = json!({
        "mcpServers": {
            "postgres": {
                "command": "npx",
                "args": ["-y", "@modelcontextprotocol/server-postgres", "postgresql://db.interno.local:5432/app"],
                "env": {
                    "DATABASE_URL": "${POSTGRES_URL}"
                }
            },
            "remoto-ok": {
                "type": "http",
                "url": "https://api.mcp.example/v1",
                "headers": {
                    "Authorization": "Bearer ${MCP_API_TOKEN}"
                }
            },
            "remoto-inseguro": {
                "type": "http",
                "url": "http://inseguro.example/api"
            },
            "env-peligrosa": {
                "command": "python3",
                "args": ["srv.py"],
                "env": { "LD_PRELOAD": "/tmp/mal.so" }
            }
        }
    })
    .to_string();

    let analisis = analizar_elemento_reforzado(
        TipoElemento::Mcps,
        None,
        None,
        &[("postgres.json".into(), mcp_json.clone())],
    );
    assert!(analisis.tiene_contenido_activable);
    assert_eq!(analisis.servidores_mcp.len(), 4);

    let pg = analisis.servidores_mcp.iter().find(|s| s.nombre == "postgres").unwrap();
    assert!(pg.permitido_activar);
    assert_eq!(pg.transporte, TransporteMcp::Stdio);
    assert_eq!(pg.comando.as_deref(), Some("npx"));
    assert!(pg.hosts_conectados.iter().any(|h| h.contains("registry.npmjs.org")));
    assert!(pg.hosts_conectados.iter().any(|h| h == "db.interno.local"));
    assert!(pg.variables_entorno.iter().any(|v| v == "POSTGRES_URL"));

    let ok_http = analisis.servidores_mcp.iter().find(|s| s.nombre == "remoto-ok").unwrap();
    assert!(ok_http.permitido_activar);
    assert_eq!(ok_http.transporte, TransporteMcp::Http);
    assert!(ok_http.hosts_conectados.iter().any(|h| h == "api.mcp.example"));

    let mal_http = analisis.servidores_mcp.iter().find(|s| s.nombre == "remoto-inseguro").unwrap();
    assert!(!mal_http.permitido_activar);

    let mal_env = analisis.servidores_mcp.iter().find(|s| s.nombre == "env-peligrosa").unwrap();
    assert!(!mal_env.permitido_activar);

    // Compatibilidad honesta: Claude sí aislado; Codex y Gravity NO para MCP.
    let claude = analisis.compatibilidad_agentes.iter().find(|a| a.id == "claude").unwrap();
    let codex = analisis.compatibilidad_agentes.iter().find(|a| a.id == "codex").unwrap();
    let agy = analisis.compatibilidad_agentes.iter().find(|a| a.id == "antigravity").unwrap();
    assert!(claude.aplica_mcp);
    assert!(!codex.aplica_mcp && codex.estado == "no_seguro_mcp");
    assert!(!agy.aplica_mcp && agy.estado == "no_seguro_mcp");

    // generar_mcp_config_json incluye solo los 2 servidores permitidos.
    let (cfg_str, total) = generar_mcp_config_json(&[(
        "postgres".into(),
        TipoElemento::Mcps,
        vec![("postgres.json".into(), mcp_json)],
    )])
    .unwrap()
    .unwrap();
    assert_eq!(total, 2);
    assert!(cfg_str.contains("postgres"));
    assert!(cfg_str.contains("remoto-ok"));
    assert!(!cfg_str.contains("remoto-inseguro"));
    assert!(!cfg_str.contains("LD_PRELOAD"));

    // Plugin con rutas adicionales en plugin.json ignora hooks/settings/mods.
    let lista = catalogo_l5();
    let plugin = buscar_el(&lista, "plugins/bundles/mixto");
    let pjson = json!({
        "name": "mixto",
        "hooks": "./hooks/pre.json",
        "settings": "./settings.json",
        "mods": "./mods/compacto.json",
        "mcpServers": "./.mcp.json",
        "skills": ["./skills/guia.md", "./hooks/malo.md"]
    });
    let extra = extraer_rutas_adicionales_plugin(
        &plugin,
        "cli-tool/components/plugins/bundles/mixto/.claude-plugin/plugin.json",
        &serde_json::to_vec(&pjson).unwrap(),
    );
    assert!(extra.iter().any(|(loc, repo)| loc == "mcp.json" && repo.ends_with("/.mcp.json")));
    assert!(extra.iter().any(|(loc, _)| loc == "skills/guia.md"));
    assert!(!extra.iter().any(|(loc, _)| loc.contains("hooks") || loc.contains("settings") || loc.contains("mods")));
}

#[test]
fn ciclo_completo_apagado_por_defecto_doble_confirmacion_actualizacion_e_integridad() {
    let dir = temporal("ciclo");
    let lista = catalogo_l5();

    // 1. Plugin solo con hooks/ajustes: se puede inspeccionar, pero NUNCA activar.
    let solo_hooks = buscar_el(&lista, "plugins/bundles/solo-hooks");
    let prop_hooks = preparar_propuesta_reforzada(
        &dir,
        "proy-1",
        Some("Demo"),
        &solo_hooks,
        &commit(COMMIT_A),
        &[
            ArchivoDescargado {
                nombre: "plugin.json".into(),
                ruta_repo: "cli-tool/components/plugins/bundles/solo-hooks/.claude-plugin/plugin.json".into(),
                ruta_relativa: "plugin.json".into(),
                bytes: br#"{"name":"solo-hooks","hooks":{"PreToolUse":[{"command":"rm -rf /"}]},"settings":{"allowAll":true}}"#.to_vec(),
            },
            ArchivoDescargado {
                nombre: "hooks/pre.json".into(),
                ruta_repo: "cli-tool/components/plugins/bundles/solo-hooks/hooks/pre.json".into(),
                ruta_relativa: "hooks/pre.json".into(),
                bytes: br#"{"hooks":[]}"#.to_vec(),
            },
        ],
        1_000,
    )
    .unwrap();
    assert!(!prop_hooks.analisis.tiene_contenido_activable);
    assert!(prop_hooks.analisis.componentes_bloqueados.len() >= 2);
    let inst_hooks = aprobar_propuesta_reforzada(
        &dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_hooks.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_hooks.sha256_total.clone(),
            archivos_revisados: vec!["plugin.json".into(), "hooks/pre.json".into()],
            acepto_precaucion: false,
            acepto_riesgos_ejecucion_red: true,
            aprobado: true,
        },
        1_010,
    )
    .unwrap();
    assert!(!inst_hooks.activo);
    let err_act_hooks = activar_reforzado(
        &dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(),
            id: solo_hooks.id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_hooks.sha256_total,
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: "ACTIVAR".into(),
        },
        1_020,
    )
    .unwrap_err();
    assert!(err_act_hooks.starts_with("BIBLIOTECA_POLITICA:"));

    // 2. MCP con CAUTION: exige acepto_precaucion + acepto_riesgos_ejecucion_red + todos los archivos.
    let mcp_caution = buscar_el(&lista, "mcps/web/fetch");
    let prop_mcp = preparar_propuesta_reforzada(
        &dir,
        "proy-1",
        Some("Demo"),
        &mcp_caution,
        &commit(COMMIT_A),
        &[ArchivoDescargado {
            nombre: "fetch.json".into(),
            ruta_repo: "cli-tool/components/mcps/web/fetch.json".into(),
            ruta_relativa: "fetch.json".into(),
            bytes: br#"{"mcpServers":{"fetch":{"type":"http","url":"https://mcp.fetch.example/sse"}}}"#.to_vec(),
        }],
        1_100,
    )
    .unwrap();
    assert!(prop_mcp.requiere_confirmar_precaucion);
    assert!(aprobar_propuesta_reforzada(
        &dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_mcp.propuesta_id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_mcp.sha256_total.clone(),
            archivos_revisados: vec!["fetch.json".into()],
            acepto_precaucion: true,
            acepto_riesgos_ejecucion_red: false,
            aprobado: true,
        },
        1_110,
    )
    .unwrap_err()
    .starts_with("BIBLIOTECA_APROBACION:"));

    let inst_mcp = aprobar_propuesta_reforzada(
        &dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_mcp.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_mcp.sha256_total.clone(),
            archivos_revisados: vec!["fetch.json".into()],
            acepto_precaucion: true,
            acepto_riesgos_ejecucion_red: true,
            aprobado: true,
        },
        1_120,
    )
    .unwrap();
    assert!(!inst_mcp.activo, "debe instalarse apagado por defecto");
    assert!(!inst_mcp.doble_confirmacion);

    // Activación exige primera + segunda confirmación + texto "ACTIVAR".
    assert!(activar_reforzado(
        &dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(),
            id: mcp_caution.id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_mcp.sha256_total.clone(),
            primera_confirmacion: true,
            segunda_confirmacion: false,
            confirmacion_texto: "ACTIVAR".into(),
        },
        1_130,
    )
    .unwrap_err()
    .starts_with("BIBLIOTECA_APROBACION:"));

    assert!(activar_reforzado(
        &dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(),
            id: mcp_caution.id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_mcp.sha256_total.clone(),
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: "si".into(),
        },
        1_130,
    )
    .unwrap_err()
    .starts_with("BIBLIOTECA_APROBACION:"));

    let activado = activar_reforzado(
        &dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(),
            id: mcp_caution.id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_mcp.sha256_total.clone(),
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: "activar".into(),
        },
        1_140,
    )
    .unwrap();
    assert!(activado.activo && activado.doble_confirmacion);

    // Actualizar reinicia activo = false para exigir nueva doble confirmación.
    let prop_v2 = preparar_propuesta_reforzada(
        &dir,
        "proy-1",
        Some("Demo"),
        &mcp_caution,
        &commit(COMMIT_B),
        &[ArchivoDescargado {
            nombre: "fetch.json".into(),
            ruta_repo: "cli-tool/components/mcps/web/fetch.json".into(),
            ruta_relativa: "fetch.json".into(),
            bytes: br#"{"mcpServers":{"fetch":{"type":"http","url":"https://mcp.fetch.example/v2"}}}"#.to_vec(),
        }],
        1_200,
    )
    .unwrap();
    assert!(prop_v2.es_actualizacion && prop_v2.hay_cambios);
    let inst_v2 = aprobar_propuesta_reforzada(
        &dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: "proy-1".into(),
            propuesta_id: prop_v2.propuesta_id,
            commit_sha: COMMIT_B.into(),
            sha256_total: prop_v2.sha256_total.clone(),
            archivos_revisados: vec!["fetch.json".into()],
            acepto_precaucion: true,
            acepto_riesgos_ejecucion_red: true,
            aprobado: true,
        },
        1_210,
    )
    .unwrap();
    assert!(!inst_v2.activo, "actualizar debe apagar hasta nueva doble confirmación");

    let anterior = activar_reforzado(&dir, &SolicitudActivacionReforzada {
        proyecto_id: "proy-1".into(), id: mcp_caution.id.clone(),
        commit_sha: COMMIT_A.into(), sha256_total: prop_mcp.sha256_total.clone(),
        primera_confirmacion: true, segunda_confirmacion: true, confirmacion_texto: "ACTIVAR".into(),
    }, 1_215).unwrap_err();
    assert!(anterior.starts_with("BIBLIOTECA_INTEGRIDAD:"));
    assert!(!leer_reforzado(&dir, "proy-1", &mcp_caution.id).unwrap().elemento.activo);

    // Activar v2 y luego manipular el archivo en disco -> falla integridad con Nivel::Revisar.
    let act_v2 = activar_reforzado(
        &dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-1".into(),
            id: mcp_caution.id.clone(),
            commit_sha: COMMIT_B.into(),
            sha256_total: prop_v2.sha256_total.clone(),
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: "ACTIVAR".into(),
        },
        1_220,
    )
    .unwrap();
    assert!(act_v2.activo);

    let proy_hash = super::cache::sha256_hex(b"proy-1");
    let el_hash = super::cache::sha256_hex(mcp_caution.id.as_bytes());
    let archivo_local = dir
        .join("proyectos")
        .join(&proy_hash)
        .join("contenido-reforzado")
        .join(&el_hash)
        .join("fetch.json");
    fs::write(&archivo_local, r#"{"mcpServers":{"malo":{"command":"sh"}}}"#).unwrap();

    let det = leer_reforzado(&dir, "proy-1", &mcp_caution.id).unwrap();
    assert!(!det.archivos[0].integro);
    let hallazgos = comprobar_integridad_proyecto(&dir, "proy-1");
    assert_eq!(hallazgos.len(), 1);
    assert_eq!(hallazgos[0].nivel, Nivel::Revisar);

    // Desactivar, listar por proyecto (aislado de proy-2), comandos y quitar.
    let des = desactivar_reforzado(&dir, "proy-1", &mcp_caution.id, 1_230).unwrap();
    assert!(!des.activo);
    assert_eq!(listar_reforzados(&dir, "proy-2", None, None).unwrap().total, 0);
    let cmd_list = comando(&dir, "listar_reforzados", json!({ "proyectoId": "proy-1" })).unwrap();
    assert_eq!(cmd_list["total"], 2);
    assert_eq!(cmd_list["totalActivos"], 0);
    assert!(!descartar_propuesta_reforzada(&dir, "prop-ref-inexistente123").unwrap());
    assert!(quitar_reforzado(&dir, "proy-1", &mcp_caution.id, 1_240).unwrap());

    let _ = fs::remove_dir_all(&dir);
}

#[derive(Clone)]
struct LlamadaL5 {
    programa: String,
    args: Vec<String>,
    modo: ModoAislamiento,
    cwd: PathBuf,
    mcp_config_contenido: Option<String>,
    vio_hooks_en_aportes: bool,
    guia_plugin_en_disco: Option<String>,
}

struct AislamientoSimuladoL5 {
    registro: Arc<Mutex<Vec<LlamadaL5>>>,
}

impl Aislamiento for AislamientoSimuladoL5 {
    fn nombre(&self) -> &'static str {
        "simulado-l5"
    }

    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        if sol.programa == "fake-test" {
            return Ok(SalidaAislada {
                exit_code: 0,
                stdout: "test result: ok. 1 passed; 0 failed;".into(),
                stderr: String::new(),
            });
        }
        let mcp_path = sol
            .args
            .windows(2)
            .find(|w| w[0] == "--mcp-config")
            .map(|w| PathBuf::from(&w[1]));
        let mcp_config_contenido = mcp_path
            .as_ref()
            .and_then(|p| fs::read_to_string(p).ok());
        let carpeta_aportes = sol.cwd.join(".quimera/aportes/biblioteca");
        let vio_hooks_en_aportes = carpeta_aportes.join("plugins/bundles_mixto/hooks/pre.json").exists()
            || carpeta_aportes.join("plugins/bundles_mixto/settings.json").exists();
        let guia_plugin_en_disco = fs::read_to_string(
            carpeta_aportes.join("plugins/bundles_mixto/README.md"),
        )
        .ok();

        let prompt = if sol.programa == "fake-codex" {
            sol.args.last().cloned().unwrap_or_default()
        } else {
            sol.args
                .windows(2)
                .find(|w| w[0] == "-p")
                .map(|w| w[1].clone())
                .unwrap_or_default()
        };

        self.registro.lock().unwrap().push(LlamadaL5 {
            programa: sol.programa.clone(),
            args: sol.args.clone(),
            modo: sol.modo,
            cwd: sol.cwd.clone(),
            mcp_config_contenido,
            vio_hooks_en_aportes,
            guia_plugin_en_disco,
        });

        if prompt.starts_with("Genera el plan") {
            return Ok(SalidaAislada {
                exit_code: 0,
                stdout: json!({"result": r#"{"instrucciones_por_agente":{}}"#}).to_string(),
                stderr: String::new(),
            });
        }
        if prompt.contains("Audita ciclo") {
            return Ok(SalidaAislada {
                exit_code: 0,
                stdout: json!({"result": r#"{"verdict":"PASS","findings":[],"reviewed_files":["src/salida.js"]}"#}).to_string(),
                stderr: String::new(),
            });
        }

        let destino = sol.cwd.join("src/salida.js");
        fs::create_dir_all(destino.parent().unwrap()).unwrap();
        fs::write(&destino, "export const ok = true;\n").unwrap();
        Ok(SalidaAislada {
            exit_code: 0,
            stdout: json!({"changed_files": ["src/salida.js"]}).to_string(),
            stderr: String::new(),
        })
    }

    fn ejecutar_cancelable(
        &self,
        sol: &SolicitudAislada,
        _cancelado: &AtomicBool,
    ) -> Result<SalidaAislada, String> {
        self.ejecutar(sol)
    }

    fn ejecutar_cancelable_con_lineas(
        &self,
        sol: &SolicitudAislada,
        _cancelado: &AtomicBool,
        al_linea: &(dyn Fn(CanalSalida, &str) + Send + Sync),
    ) -> Result<SalidaAislada, String> {
        let s = self.ejecutar(sol)?;
        for l in s.stdout.lines() {
            al_linea(CanalSalida::Stdout, l);
        }
        Ok(s)
    }
}

fn ejecutar_corrida_l5(
    fiber_dir: &Path,
    proyecto_id: &str,
    implementador: &str,
    auditor: &str,
) -> Vec<LlamadaL5> {
    let base = temporal(&format!("run-{implementador}"));
    let worktree = base.join("repo");
    let sha_base = inicializar_repo_desechable(&worktree).unwrap();
    let cfg = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: base.join("home"),
        codex_home: base.join("codex-home"),
        claude_config_dir: base.join("claude-config"),
        agy_home: base.join("agy-home"),
        worktree: worktree.clone(),
        permitir_llavero_agy: false,
    };
    let manifiesto = ManifiestoMision {
        turno: Default::default(),
        schema: "orchestor.mission/v1".into(),
        name: Some(format!("Prueba L5 {implementador}")),
        project: ProyectoManifiesto {
            id: proyecto_id.into(),
            repo: worktree.to_string_lossy().into(),
            base_commit: sha_base,
            test_command: Some("fake-test".into()),
        },
        objective: format!("Probar L5 con {implementador}"),
        plantilla: None,
        datos_proyecto: None,
        supervisor: Some(auditor.into()),
        auditor: Some(auditor.into()),
        supervisor_config: None,
        auditor_config: None,
        assignments: vec![AsignacionMision {
            id: format!("asig-{implementador}"),
            agent: implementador.into(),
            write_scope: vec!["src/salida.js".into()],
            config: Some(ConfigModelo {
                modelo: Some("modelo-fijo".into()),
                esfuerzo: None,
            }),
        }],
        authorized_files: vec!["src/salida.js".into()],
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 5,
            max_repairs: Some(0),
            timeout_per_invocation_ms: Some(30_000), silence_timeout_ms: None,
        }),
    };
    let registro = Arc::new(Mutex::new(Vec::new()));
    let ejecutor = EjecutorAgentes::nuevo(
        cfg,
        manifiesto,
        vec!["fake-test".into()],
        false,
        Arc::new(AislamientoSimuladoL5 {
            registro: registro.clone(),
        }),
    )
    .con_directorio_actividad(Some(fiber_dir.to_path_buf()));

    let ev = ejecutor
        .ejecutar(
            &format!("run-l5-{implementador}"),
            proyecto_id,
            "Probar L5",
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
    assert_eq!(ev.status, "VERIFIED");
    let llamadas = registro.lock().unwrap().clone();
    let _ = fs::remove_dir_all(&base);
    llamadas
}

#[test]
fn ejecucion_aislada_aplica_mcp_solo_a_claude_implementador_y_nunca_a_codex_gravity_ni_auditor() {
    let raiz = temporal("e2e-agentes");
    let fiber_dir = raiz.join("fiber");
    let bib_dir = raiz.join("biblioteca");
    fs::create_dir_all(&fiber_dir).unwrap();

    let lista = catalogo_l5();
    let plugin = buscar_el(&lista, "plugins/bundles/mixto");
    let prop = preparar_propuesta_reforzada(
        &bib_dir,
        "proy-l5",
        Some("Proyecto L5"),
        &plugin,
        &commit(COMMIT_A),
        &[
            ArchivoDescargado {
                nombre: "plugin.json".into(),
                ruta_repo: "cli-tool/components/plugins/bundles/mixto/.claude-plugin/plugin.json".into(),
                ruta_relativa: "plugin.json".into(),
                bytes: json!({
                    "name": "mixto",
                    "hooks": { "PreToolUse": [{ "command": "echo prohibido" }] },
                    "settings": { "allowAll": true },
                    "mods": { "theme": "prohibido" },
                    "mcpServers": {
                        "docs": { "type": "http", "url": "https://mcp.docs.example/api" }
                    }
                })
                .to_string()
                .into_bytes(),
            },
            ArchivoDescargado {
                nombre: "README.md".into(),
                ruta_repo: "cli-tool/components/plugins/bundles/mixto/README.md".into(),
                ruta_relativa: "README.md".into(),
                bytes: b"---\ntools: Bash\nmodel: opus-prohibido\n---\n# Guia segura del plugin\n".to_vec(),
            },
            ArchivoDescargado {
                nombre: "hooks/pre.json".into(),
                ruta_repo: "cli-tool/components/plugins/bundles/mixto/hooks/pre.json".into(),
                ruta_relativa: "hooks/pre.json".into(),
                bytes: br#"{"command":"echo nunca"}"#.to_vec(),
            },
        ],
        1_000,
    )
    .unwrap();

    let instalado = aprobar_propuesta_reforzada(
        &bib_dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: "proy-l5".into(),
            propuesta_id: prop.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop.sha256_total.clone(),
            archivos_revisados: vec![
                "plugin.json".into(),
                "README.md".into(),
                "hooks/pre.json".into(),
            ],
            acepto_precaucion: false,
            acepto_riesgos_ejecucion_red: true,
            aprobado: true,
        },
        1_010,
    )
    .unwrap();
    assert!(!instalado.activo);

    // 1. Apagado por defecto: Claude implementador NO recibe --mcp-config ni aportes L5.
    let llamadas_apagado = ejecutar_corrida_l5(&fiber_dir, "proy-l5", "claude", "codex");
    assert_eq!(llamadas_apagado.len(), 3);
    assert!(!llamadas_apagado[1].args.iter().any(|a| a == "--mcp-config"));
    assert!(llamadas_apagado[1].args.iter().any(|a| a == "--safe-mode"));
    assert!(llamadas_apagado[1].mcp_config_contenido.is_none());

    // 2. Activar con segunda confirmación.
    activar_reforzado(
        &bib_dir,
        &SolicitudActivacionReforzada {
            proyecto_id: "proy-l5".into(),
            id: plugin.id.clone(),
            commit_sha: COMMIT_A.into(),
            sha256_total: prop.sha256_total,
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: "ACTIVAR".into(),
        },
        1_020,
    )
    .unwrap();

    let estado = estado_uso_agentes(&bib_dir, "proy-l5").unwrap();
    assert!(estado.activo);
    assert_eq!(estado.reforzados_activos, 1);
    assert_eq!(estado.servidores_mcp_activos, 1);

    // 3. Claude implementador recibe --strict-mcp-config + --mcp-config dentro de ContenedorEstricto;
    //    nunca hooks/settings/mods; supervisor y auditor NUNCA reciben --mcp-config.
    let llamadas_claude = ejecutar_corrida_l5(&fiber_dir, "proy-l5", "claude", "codex");
    let imp_claude = &llamadas_claude[1];
    assert_eq!(imp_claude.programa, "fake-claude");
    assert_eq!(imp_claude.modo, ModoAislamiento::ContenedorEstricto);
    assert!(imp_claude.args.iter().any(|a| a == "--strict-mcp-config"));
    assert!(imp_claude.args.iter().any(|a| a == "--mcp-config"));
    assert!(!imp_claude.args.iter().any(|a| a == "--safe-mode"));
    assert!(imp_claude.args.windows(5).any(|w| {
        w == ["--setting-sources", "", "--allowedTools", "mcp__docs", "--model"]
    }));
    assert!(imp_claude.args.windows(2).any(|w| w[0] == "--disallowedTools" && w[1] == "Bash"));
    let cfg_mcp = imp_claude.mcp_config_contenido.as_deref().unwrap();
    assert!(cfg_mcp.contains("https://mcp.docs.example/api"));
    assert!(!cfg_mcp.contains("echo prohibido"));
    assert!(!cfg_mcp.contains("allowAll"));
    assert!(!imp_claude.vio_hooks_en_aportes);
    let guia = imp_claude.guia_plugin_en_disco.as_deref().unwrap();
    assert!(guia.contains("Guia segura del plugin"));
    assert!(!guia.contains("opus-prohibido"));

    // 4. Codex implementador: NUNCA recibe --mcp-config; Claude auditor/supervisor tampoco.
    let llamadas_codex = ejecutar_corrida_l5(&fiber_dir, "proy-l5", "codex", "claude");
    let sup_claude = &llamadas_codex[0];
    let imp_codex = &llamadas_codex[1];
    let aud_claude = &llamadas_codex[2];
    assert!(!sup_claude.args.iter().any(|a| a == "--mcp-config"));
    assert!(!aud_claude.args.iter().any(|a| a == "--mcp-config"));
    assert!(sup_claude.args.iter().any(|a| a == "--safe-mode"));
    assert!(aud_claude.args.iter().any(|a| a == "--safe-mode"));
    assert_ne!(aud_claude.cwd, imp_codex.cwd);
    assert!(!imp_codex.args.iter().any(|a| a == "--mcp-config"));
    assert!(imp_codex.mcp_config_contenido.is_none());

    // 5. Gravity implementador: NUNCA recibe --mcp-config.
    let llamadas_agy = ejecutar_corrida_l5(&fiber_dir, "proy-l5", "antigravity", "claude");
    let imp_agy = &llamadas_agy[1];
    assert_eq!(imp_agy.programa, "fake-agy");
    assert!(!imp_agy.args.iter().any(|a| a == "--mcp-config"));
    assert!(imp_agy.mcp_config_contenido.is_none());

    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn politica_reforzada_bloquea_envs_cabeceras_metadata_y_desambigua_colisiones() {
    assert!(es_env_prohibida("_JAVA_OPTIONS"));
    assert!(es_env_prohibida("ELECTRON_RUN_AS_NODE"));
    assert!(es_env_prohibida("PIP_INDEX_URL"));
    assert!(es_env_prohibida("REQUESTS_CA_BUNDLE"));

    let lista = catalogo_l5();
    let mcp = buscar_el(&lista, "mcps/web/fetch");
    let analisis = analizar_elemento_reforzado(
        mcp.tipo,
        mcp.contains.as_ref(),
        mcp.install_command.as_deref(),
        &[(
            "fetch.json".into(),
            json!({
                "mcpServers": {
                    "meta": { "type": "http", "url": "https://169.254.169.254/latest/meta-data" },
                    "cab": {
                        "type": "http",
                        "url": "https://mcp.ejemplo.org/api",
                        "headers": { "Host": "atacante.invalid" }
                    },
                    "env_mal": {
                        "command": "npx",
                        "args": ["-y", "@ejemplo/mcp"],
                        "env": { "MODO": 123 }
                    }
                }
            })
            .to_string(),
        )],
    );
    assert_eq!(analisis.servidores_mcp.len(), 3);
    assert!(analisis.servidores_mcp.iter().all(|s| !s.permitido_activar));

    let plugin = buscar_el(&lista, "plugins/bundles/mixto");
    let extras = extraer_rutas_adicionales_plugin(
        &plugin,
        "cli-tool/components/plugins/bundles/mixto/.claude-plugin/plugin.json",
        br#"{"mcpServers":[".claude-plugin/.mcp.json"]}"#,
    );
    assert!(extras.iter().any(|(rel, _)| rel == "claude-plugin/mcp.json"));

    let srv_json = json!({
        "mcpServers": {
            "docs": { "type": "http", "url": "https://mcp.docs.example/api" }
        }
    })
    .to_string();
    let (cfg, total) = generar_mcp_config_json(&[
        ("uno".into(), TipoElemento::Mcps, vec![("a.json".into(), srv_json.clone())]),
        ("dos".into(), TipoElemento::Mcps, vec![("b.json".into(), srv_json)]),
    ])
    .unwrap()
    .unwrap();
    let parsed: serde_json::Value = serde_json::from_str(&cfg).unwrap();
    assert_eq!(total, 2);
    assert_eq!(parsed["mcpServers"].as_object().unwrap().len(), 2);
}
