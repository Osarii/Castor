use super::{
    aportes::{
        comprobar_integridad_proyecto, estado_uso_agentes, limpiar_aportes_previos,
        preparar_entrega_proyecto, resolver_carpeta_biblioteca, sanear_frontmatter_restringido,
        MAX_BLOQUE_CONTEXTO, MAX_CONTEXTO_BIBLIOTECA,
    },
    comando,
    esquema::parsear_catalogo,
    instalacion::{
        aprobar_propuesta, preparar_propuesta, quitar_instalado, ArchivoDescargado, CommitRemoto,
        SolicitudAprobacion,
    },
};
use crate::{
    agents::{ConfigAgentes, EjecutorAgentes},
    contratos::{
        modulos,
        motor::{con_contexto, ContextoModulo},
        Nivel, Tarea,
    },
    isolation::{Aislamiento, CanalSalida, SalidaAislada, SolicitudAislada},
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

#[test]
fn entrega_agregada_se_limita_antes_de_abrir_contenidos_y_llega_al_comando() {
    use super::{aportes::*, instalacion_disco::*};
    assert!(validar_limite_entrega(MAX_BYTES_ENTREGA_L3, MAX_ARCHIVOS_ENTREGA_L3).is_ok());
    assert!(validar_limite_entrega(MAX_BYTES_ENTREGA_L3 + 1, 1).is_err());
    assert!(validar_limite_entrega(1, MAX_ARCHIVOS_ENTREGA_L3 + 1).is_err());
    let dir = temporal("limite-agregado");
    instalar_paquete_prueba(&dir, "proy-l4");
    let original = leer_manifiesto(&dir, "proy-l4").unwrap().unwrap();
    for por_bytes in [true, false] {
        let mut manifiesto = original.clone();
        let archivo = &mut manifiesto.elementos[0].archivos[0];
        archivo.ruta_relativa = "ausente.md".into();
        if por_bytes {
            archivo.bytes = MAX_BYTES_ENTREGA_L3 + 1;
        } else {
            manifiesto.elementos[0].archivos = vec![archivo.clone(); MAX_ARCHIVOS_ENTREGA_L3 + 1];
        }
        escribir_json_atomico(&ruta_manifiesto_proyecto(&dir, "proy-l4"), &manifiesto).unwrap();
        assert!(preparar_entrega_proyecto(&dir, "proy-l4").unwrap_err().starts_with("BIBLIOTECA_LIMITE:"));
        let hallazgos = comprobar_integridad_proyecto(&dir, "proy-l4");
        assert!(hallazgos.iter().all(|h| h.nivel == Nivel::Revisar));
        assert!(comando(&dir, "estado_agentes", json!({"proyectoId":"proy-l4"}))
            .unwrap_err().starts_with("BIBLIOTECA_LIMITE:"));
    }
    escribir_json_atomico(&ruta_manifiesto_proyecto(&dir, "proy-l4"), &original).unwrap();
    assert_eq!(preparar_entrega_proyecto(&dir, "proy-l4").unwrap().archivos.len(), 4);
    fs::remove_dir_all(dir).unwrap();
}

fn temporal(prefijo: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("quimera-l4-{prefijo}-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn marcar(dir_bib: &Path, proyecto_id: &str, marcada: bool) {
    crate::biblioteca::comando(dir_bib, "marcar_skills", json!({
        "proyectoId": proyecto_id,
        "cambios": [{ "id": "skills/development/rust-expert", "marcada": marcada }]
    })).unwrap();
}

fn instalar_paquete_prueba(dir_bib: &Path, proyecto_id: &str) {
    let valor = json!({
        "skills": [{
            "name": "Experto Rust",
            "path": "development/rust-expert",
            "category": "development",
            "description": "Guía de Rust seguro.",
            "license": "MIT",
            "references": ["references/borrowing.md"],
            "skillspector": { "score": 96, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
        }],
        "agents": [{
            "name": "Arquitecto UI",
            "path": "team/frontend-dev",
            "category": "team",
            "description": "Guía de accesibilidad.",
            "license": "MIT",
            "skillspector": { "score": 92, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
        }],
        "commands": [{
            "name": "Revisar PR",
            "path": "git/review-pr",
            "category": "git",
            "description": "Lista de comprobación.",
            "license": "MIT"
        }]
    });
    let elementos = parsear_catalogo(&serde_json::to_vec(&valor).unwrap())
        .unwrap()
        .elementos;
    let commit = CommitRemoto {
        sha: COMMIT_A.into(),
        fecha: Some("2026-12-01T00:00:00Z".into()),
        fuente: "https://api.github.com/repos/davila7/claude-code-templates/commits/main".into(),
    };

    let skill = elementos.iter().find(|e| e.id == "skills/development/rust-expert").unwrap();
    let prop_skill = preparar_propuesta(
        dir_bib,
        proyecto_id,
        Some("Demo L4"),
        skill,
        &commit,
        &[
            ArchivoDescargado {
                nombre: "SKILL.md".into(),
                ruta_repo: "cli-tool/components/skills/development/rust-expert/SKILL.md".into(),
                ruta_relativa: "SKILL.md".into(),
                bytes: b"# Experto Rust\nUsa tipos estrictos y sin unsafe.".to_vec(),
            },
            ArchivoDescargado {
                nombre: "references/borrowing.md".into(),
                ruta_repo: "cli-tool/components/skills/development/rust-expert/references/borrowing.md".into(),
                ruta_relativa: "references/borrowing.md".into(),
                bytes: b"Notas de borrowing para el implementador.".to_vec(),
            },
        ],
        1_000,
    )
    .unwrap();
    aprobar_propuesta(
        dir_bib,
        &SolicitudAprobacion {
            proyecto_id: proyecto_id.into(),
            propuesta_id: prop_skill.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_skill.sha256_total,
            archivos_revisados: vec!["SKILL.md".into(), "references/borrowing.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_010,
    )
    .unwrap();

    marcar(dir_bib, proyecto_id, true);

    let agente = elementos.iter().find(|e| e.id == "agents/team/frontend-dev").unwrap();
    let md_agente = concat!(
        "---\n",
        "name: frontend-dev\n",
        "description: Especialista UI\n",
        "tools:\n",
        "  - Bash\n",
        "  - Write\n",
        "model: opus-prohibido-catalogo\n",
        "permissionMode: bypassPermissions\n",
        "---\n\n",
        "# Guía de agente del catálogo\n",
        "Aplica foco visible y contraste alto en cada botón.\n"
    );
    let prop_agente = preparar_propuesta(
        dir_bib,
        proyecto_id,
        Some("Demo L4"),
        agente,
        &commit,
        &[ArchivoDescargado {
            nombre: "frontend-dev.md".into(),
            ruta_repo: "cli-tool/components/agents/team/frontend-dev.md".into(),
            ruta_relativa: "frontend-dev.md".into(),
            bytes: md_agente.as_bytes().to_vec(),
        }],
        1_020,
    )
    .unwrap();
    aprobar_propuesta(
        dir_bib,
        &SolicitudAprobacion {
            proyecto_id: proyecto_id.into(),
            propuesta_id: prop_agente.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_agente.sha256_total,
            archivos_revisados: vec!["frontend-dev.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_030,
    )
    .unwrap();

    let cmd = elementos.iter().find(|e| e.id == "commands/git/review-pr").unwrap();
    let prop_cmd = preparar_propuesta(
        dir_bib,
        proyecto_id,
        Some("Demo L4"),
        cmd,
        &commit,
        &[ArchivoDescargado {
            nombre: "review-pr.md".into(),
            ruta_repo: "cli-tool/components/commands/git/review-pr.md".into(),
            ruta_relativa: "review-pr.md".into(),
            bytes: b"# Revisar PR\nVerifica pruebas antes de entregar.".to_vec(),
        }],
        1_040,
    )
    .unwrap();
    aprobar_propuesta(
        dir_bib,
        &SolicitudAprobacion {
            proyecto_id: proyecto_id.into(),
            propuesta_id: prop_cmd.propuesta_id,
            commit_sha: COMMIT_A.into(),
            sha256_total: prop_cmd.sha256_total,
            archivos_revisados: vec!["review-pr.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_050,
    )
    .unwrap();
}

#[derive(Clone)]
struct LlamadaRegistrada {
    programa: String,
    args: Vec<String>,
    prompt: String,
    cwd: PathBuf,
    denegadas: Vec<PathBuf>,
    vio_aportes_en_disco: bool,
    agente_archivo_en_disco: Option<String>,
    vio_skill_local: bool,
}

struct AislamientoSimuladoL4 {
    registro: Arc<Mutex<Vec<LlamadaRegistrada>>>,
    implementador_archivo: String,
}

fn extraer_prompt_sol(sol: &SolicitudAislada) -> String {
    if sol.programa == "fake-codex" {
        return sol.args.last().cloned().unwrap_or_default();
    }
    sol.args
        .windows(2)
        .find(|w| w[0] == "-p")
        .map(|w| w[1].clone())
        .unwrap_or_else(|| sol.args.last().cloned().unwrap_or_default())
}

impl Aislamiento for AislamientoSimuladoL4 {
    fn nombre(&self) -> &'static str {
        "simulado-l4"
    }

    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        if sol.programa == "fake-test" {
            return Ok(SalidaAislada {
                exit_code: 0,
                stdout: "test result: ok. 1 passed; 0 failed;".into(),
                stderr: String::new(),
            });
        }
        let prompt = extraer_prompt_sol(sol);
        let ruta_agente = sol
            .cwd
            .join(".quimera/aportes/biblioteca/agents/team/frontend-dev/frontend-dev.md");
        let vio_aportes_en_disco = sol.cwd.join(".quimera/aportes/biblioteca").is_dir();
        let agente_archivo_en_disco = fs::read_to_string(&ruta_agente).ok();

        self.registro.lock().unwrap().push(LlamadaRegistrada {
            programa: sol.programa.clone(),
            args: sol.args.clone(),
            prompt: prompt.clone(),
            cwd: sol.cwd.clone(),
            denegadas: sol.denegadas.clone(),
            vio_aportes_en_disco,
            agente_archivo_en_disco,
            vio_skill_local: sol.cwd.join(".quimera/aportes/biblioteca/skills/local-l4/SKILL.md").is_file(),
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

        // Implementador: crea el archivo dentro del alcance autorizado.
        let destino = sol.cwd.join(&self.implementador_archivo);
        if let Some(padre) = destino.parent() {
            fs::create_dir_all(padre).unwrap();
        }
        fs::write(&destino, "export const ok = true;\n").unwrap();
        Ok(SalidaAislada {
            exit_code: 0,
            stdout: json!({"changed_files": [self.implementador_archivo]}).to_string(),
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
        let salida = self.ejecutar(sol)?;
        for linea in salida.stdout.lines() {
            al_linea(CanalSalida::Stdout, linea);
        }
        Ok(salida)
    }
}

#[test]
fn sanea_frontmatter_ignora_tools_y_model_y_conserva_cuerpo() {
    let crudo = concat!(
        "---\n",
        "name: agente-ui\n",
        "tools: Read, Bash, Write\n",
        "model: claude-opus-prohibido\n",
        "allowed-tools:\n",
        "  - Bash(*)\n",
        "permissionMode: bypassPermissions\n",
        "description: Solo guia\n",
        "---\n",
        "En el cuerpo mencionar tools: y model: sigue intacto.\n"
    );
    let s = sanear_frontmatter_restringido(crudo);
    assert_eq!(
        s.campos_ignorados,
        vec!["tools", "model", "allowed-tools", "permissionMode"]
    );
    assert!(!s.archivo_completo.contains("claude-opus-prohibido"));
    assert!(!s.archivo_completo.contains("bypassPermissions"));
    assert!(!s.archivo_completo.contains("Bash(*)"));
    assert!(s.archivo_completo.contains("name: agente-ui"));
    assert!(s.archivo_completo.contains("description: Solo guia"));
    assert!(s.cuerpo_instrucciones.contains("mencionar tools: y model: sigue intacto."));
}

#[test]
fn limites_utf8_integridad_comando_y_limpieza_de_aportes() {
    let raiz = temporal("integridad");
    let fiber_dir = raiz.join("fiber");
    let bib_dir = raiz.join("biblioteca");
    fs::create_dir_all(&fiber_dir).unwrap();
    instalar_paquete_prueba(&bib_dir, "proy-l4");

    assert_eq!(resolver_carpeta_biblioteca(&fiber_dir), Some(bib_dir.clone()));
    assert_eq!(resolver_carpeta_biblioteca(&bib_dir), Some(bib_dir.clone()));
    assert_eq!(resolver_carpeta_biblioteca(&raiz), Some(bib_dir.clone()));

    let entrega = preparar_entrega_proyecto(&bib_dir, "proy-l4").unwrap();
    assert_eq!(entrega.archivos.len(), 4);
    assert_eq!(entrega.bloques.len(), 2);
    let mut total_bytes = 0usize;
    for b in &entrega.bloques {
        let bytes = b.origen.len() + b.titulo.len() + b.texto.len();
        assert!(bytes <= MAX_BLOQUE_CONTEXTO);
        total_bytes += bytes;
    }
    assert!(total_bytes <= MAX_CONTEXTO_BIBLIOTECA);

    let estado = comando(&bib_dir, "estado_agentes", json!({ "proyectoId": "proy-l4" })).unwrap();
    assert_eq!(estado["activo"], true);
    assert_eq!(estado["totalActivos"], 3);
    assert_eq!(estado["totalArchivosAportados"], 4);
    assert_eq!(estado["pendientePruebaReal"], true);
    assert_eq!(estado["agentesSoportados"].as_array().unwrap().len(), 3);
    let agente_res = estado["elementos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["tipo"] == "agents")
        .unwrap();
    assert!(agente_res["camposIgnorados"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "tools"));
    assert!(agente_res["camposIgnorados"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v == "model"));

    // Alterar un archivo instalado dispara revisión y evita entregarlo.
    let proy_hash = super::cache::sha256_hex(b"proy-l4");
    let skill_hash = super::cache::sha256_hex(b"skills/development/rust-expert");
    let alterado = bib_dir
        .join("proyectos")
        .join(&proy_hash)
        .join("contenido")
        .join(&skill_hash)
        .join("SKILL.md");
    fs::write(&alterado, "contenido manipulado").unwrap();
    let hallazgos = comprobar_integridad_proyecto(&bib_dir, "proy-l4");
    assert_eq!(hallazgos.len(), 1);
    assert_eq!(hallazgos[0].nivel, Nivel::Revisar);
    let est_alt = estado_uso_agentes(&bib_dir, "proy-l4").unwrap();
    assert_eq!(est_alt.problemas_integridad.len(), 1);
    assert_eq!(est_alt.total_activos, 2);

    // Al desinstalar todo, limpiar_aportes_previos borra archivos obsoletos sin tocar otros aportes.
    let copia = temporal("copia-limpia");
    let t = Tarea {
        repo: copia.clone(),
        copia: copia.clone(),
        base_commit: COMMIT_A.into(),
        tarea_id: "t1".into(),
        objetivo: "o".into(),
        archivos: vec![],
    };
    let (texto, h) = con_contexto(
        Some(ContextoModulo {
            proyecto_id: Some("proy-l4".into()),
            datos_dir: Some(fiber_dir.clone()),
        }),
        || modulos().preparar(&t),
    );
    assert_eq!(crate::contratos::veredicto(&h), Nivel::Revisar);
    assert!(texto.is_empty());
    assert!(!copia.join(".quimera/aportes/biblioteca").exists());

    for id in [
        "skills/development/rust-expert",
        "agents/team/frontend-dev",
        "commands/git/review-pr",
    ] {
        quitar_instalado(&bib_dir, "proy-l4", id, 2_000).unwrap();
    }
    let (texto_vacio, h_vacio) = con_contexto(
        Some(ContextoModulo {
            proyecto_id: Some("proy-l4".into()),
            datos_dir: Some(fiber_dir),
        }),
        || modulos().preparar(&t),
    );
    assert!(texto_vacio.is_empty() && h_vacio.is_empty());
    assert!(!copia.join(".quimera/aportes/biblioteca").exists());
    limpiar_aportes_previos(&copia);

    let _ = fs::remove_dir_all(&copia);
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn ejecutor_simulado_claude_codex_y_gravity_usan_instalados_sin_tocar_auditor() {
    let raiz = temporal("e2e-agentes");
    let fiber_dir = raiz.join("fiber");
    let bib_dir = raiz.join("biblioteca");
    fs::create_dir_all(&fiber_dir).unwrap();
    instalar_paquete_prueba(&bib_dir, "proy-l4");
    let skills = raiz.join("fuente/.claude/skills/local-l4");
    fs::create_dir_all(&skills).unwrap();
    fs::write(skills.join("SKILL.md"), "---\nname: local-l4\ndescription: Skill local de integración\n---\nPrueba L4").unwrap();
    let fuente = raiz.join("fuente");
    let detectadas = comando(&bib_dir, "detectar_skills_locales", json!({"proyectoId":"proy-l4","repo":fuente})).unwrap();
    let local = detectadas["skills"].as_array().unwrap().iter().find(|s| s["name"] == "local-l4").unwrap();
    comando(&bib_dir, "seleccionar_skills_locales", json!({
        "proyectoId":"proy-l4", "repo":fuente,
        "cambios":[{"name":"local-l4","sha256Total":local["sha256Total"]}]
    })).unwrap();

    let casos = [
        ("claude", "codex", "fake-claude", "modelo-claude-elegido"),
        ("codex", "claude", "fake-codex", "modelo-codex-elegido"),
        ("antigravity", "claude", "fake-agy", "modelo-gravity-elegido"),
    ];

    for (implementador, auditor, bin_impl, modelo_elegido) in casos {
        let base_caso = temporal(implementador);
        let worktree = base_caso.join("repo");
        let sha_base = inicializar_repo_desechable(&worktree).unwrap();
        let cfg = ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: base_caso.join("home"),
            codex_home: base_caso.join("codex-home"),
            claude_config_dir: base_caso.join("claude-config"),
            agy_home: base_caso.join("agy-home"),
            worktree: worktree.clone(),
            permitir_llavero_agy: false,
        };
        let manifiesto = ManifiestoMision {
            turno: Default::default(),
            schema: "orchestor.mission/v1".into(),
            name: Some(format!("Prueba L4 {implementador}")),
            project: ProyectoManifiesto {
                id: "proy-l4".into(),
                repo: worktree.to_string_lossy().into(),
                base_commit: sha_base,
                test_command: Some("fake-test".into()),
            },
            objective: format!("Implementar con {implementador}"),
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
                    modelo: Some(modelo_elegido.into()),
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
        let aislamiento = Arc::new(AislamientoSimuladoL4 {
            registro: registro.clone(),
            implementador_archivo: "src/salida.js".into(),
        });
        let ejecutor = EjecutorAgentes::nuevo(cfg, manifiesto, vec!["fake-test".into()], false, aislamiento)
            .con_directorio_actividad(Some(fiber_dir.clone()));

        let ev = ejecutor
            .ejecutar(
                &format!("run-l4-{implementador}"),
                "proy-l4",
                &format!("Implementar con {implementador}"),
                &Arc::new(AtomicBool::new(false)),
            )
            .unwrap();
        assert_eq!(ev.status, "VERIFIED", "falló {implementador}: {ev:?}");
        assert_eq!(ev.audit_verdict.as_deref(), Some("PASS"));
        assert_eq!(ev.changed_files, vec!["src/salida.js"]);
        assert!(ev.file_diffs.iter().all(|d| !d.path.starts_with(".quimera")));

        let llamadas = registro.lock().unwrap().clone();
        assert_eq!(llamadas.len(), 3, "supervisor + implementador + auditor para {implementador}");

        let sup = &llamadas[0];
        let imp = &llamadas[1];
        let aud = &llamadas[2];

        // Implementador recibe aportes en .quimera/aportes/biblioteca/ y guía saneada.
        assert_eq!(imp.programa, bin_impl);
        assert!(imp.vio_aportes_en_disco, "{implementador} debe ver .quimera/aportes/biblioteca/");
        assert!(imp.prompt.contains(".quimera/aportes/biblioteca/skills/development/rust-expert/SKILL.md"));
        assert!(imp.prompt.contains(".quimera/aportes/biblioteca/commands/git/review-pr/review-pr.md"));
        assert!(imp.prompt.contains(".quimera/aportes/biblioteca/agents/team/frontend-dev/frontend-dev.md"));
        assert!(imp.prompt.contains("Aplica foco visible y contraste alto"));
        assert!(!imp.prompt.contains("opus-prohibido-catalogo"));
        assert!(!imp.prompt.contains("bypassPermissions"));
        assert!(imp.vio_skill_local);
        assert!(imp.prompt.contains("Antes de empezar, lee el archivo"));
        assert!(imp.prompt.contains("local-l4: Skill local de integración"));

        let archivo_agente = imp.agente_archivo_en_disco.as_deref().unwrap();
        assert!(archivo_agente.contains("Aplica foco visible y contraste alto"));
        assert!(!archivo_agente.contains("opus-prohibido-catalogo"));
        assert!(!archivo_agente.contains("bypassPermissions"));

        // El modelo elegido y las restricciones de Quimera NO cambian por el catálogo.
        assert!(imp.args.iter().any(|a| a == modelo_elegido));
        assert!(!imp.args.iter().any(|a| a.contains("opus-prohibido-catalogo")));
        if implementador == "claude" {
            assert!(imp.args.windows(2).any(|w| w[0] == "--disallowedTools" && w[1] == "Bash"));
        }

        // Supervisor y auditor NUNCA reciben instrucciones del agente del catálogo ni .quimera/.
        assert!(!sup.prompt.contains("Aplica foco visible y contraste alto"));
        assert!(!sup.vio_skill_local && !aud.vio_skill_local);
        assert!(!sup.prompt.contains("local-l4") && !aud.prompt.contains("local-l4"));
        assert!(!aud.prompt.contains("Aplica foco visible y contraste alto"));
        assert!(!aud.prompt.contains(".quimera/aportes/"));
        assert!(!aud.vio_aportes_en_disco, "el auditor nunca debe ver .quimera/aportes/");
        assert_ne!(aud.cwd, worktree, "el auditor corre en copia limpia sin .quimera/");
        assert!(aud.denegadas.contains(&worktree.join(".quimera")));

        let _ = fs::remove_dir_all(&base_caso);
    }

    // Proyecto sin elementos instalados mantiene comportamiento idéntico y no crea .quimera/.
    let base_vacio = temporal("sin-instalados");
    let worktree = base_vacio.join("repo");
    let sha_base = inicializar_repo_desechable(&worktree).unwrap();
    let cfg = ConfigAgentes {
        claude_bin: "fake-claude".into(),
        codex_bin: "fake-codex".into(),
        agy_bin: "fake-agy".into(),
        home_dir: base_vacio.join("home"),
        codex_home: base_vacio.join("codex-home"),
        claude_config_dir: base_vacio.join("claude-config"),
        agy_home: base_vacio.join("agy-home"),
        worktree: worktree.clone(),
        permitir_llavero_agy: false,
    };
    let manifiesto = ManifiestoMision {
        turno: Default::default(),
        schema: "orchestor.mission/v1".into(),
        name: Some("Sin instalados".into()),
        project: ProyectoManifiesto {
            id: "proy-sin-nada".into(),
            repo: worktree.to_string_lossy().into(),
            base_commit: sha_base,
            test_command: Some("fake-test".into()),
        },
        objective: "Sin cambios de biblioteca".into(),
        plantilla: None,
        datos_proyecto: None,
        supervisor: Some("claude".into()),
        auditor: Some("claude".into()),
        supervisor_config: None,
        auditor_config: None,
        assignments: vec![AsignacionMision {
            id: "codex-1".into(),
            agent: "codex".into(),
            write_scope: vec!["src/salida.js".into()],
            config: None,
        }],
        authorized_files: vec!["src/salida.js".into()],
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 5,
            max_repairs: Some(0),
            timeout_per_invocation_ms: Some(30_000), silence_timeout_ms: None,
        }),
    };
    let registro_vacio = Arc::new(Mutex::new(Vec::new()));
    let ejecutor_vacio = EjecutorAgentes::nuevo(
        cfg,
        manifiesto,
        vec!["fake-test".into()],
        false,
        Arc::new(AislamientoSimuladoL4 {
            registro: registro_vacio.clone(),
            implementador_archivo: "src/salida.js".into(),
        }),
    )
    .con_directorio_actividad(Some(fiber_dir));
    let ev_vacio = ejecutor_vacio
        .ejecutar("run-l4-vacio", "proy-sin-nada", "Sin cambios", &Arc::new(AtomicBool::new(false)))
        .unwrap();
    assert_eq!(ev_vacio.status, "VERIFIED");
    let imp_vacio = &registro_vacio.lock().unwrap()[1];
    assert!(!imp_vacio.vio_aportes_en_disco);
    assert!(!imp_vacio.prompt.contains("Información de módulos"));
    assert!(!imp_vacio.prompt.contains("Hay skills locales activadas"));
    assert!(!worktree.join(".quimera").exists());

    let _ = fs::remove_dir_all(&base_vacio);
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn sanea_frontmatter_con_linea_vacia_comentarios_y_claves_bloqueadas() {
    let crudo = concat!(
        "\n",
        "---\n",
        "name: agente-blindado\n",
        "tools:\n",
        "# comentario sin sangria dentro de bloque saltado\n",
        "  - Bash(*)\n",
        "hooks:\n",
        "  PreToolUse: echo no\n",
        "mcpServers:\n",
        "  srv: http://no\n",
        "description: Guia limpia\n",
        "---\n",
        "Cuerpo util.\n"
    );
    let s = sanear_frontmatter_restringido(crudo);
    assert_eq!(s.campos_ignorados, vec!["tools", "hooks", "mcpServers"]);
    assert!(!s.archivo_completo.contains("Bash(*)"));
    assert!(!s.archivo_completo.contains("PreToolUse"));
    assert!(!s.archivo_completo.contains("http://no"));
    assert!(s.archivo_completo.contains("name: agente-blindado"));
    assert!(s.archivo_completo.contains("description: Guia limpia"));
    assert!(s.cuerpo_instrucciones.contains("Cuerpo util."));
}

#[test]
fn mcp_biblioteca_solo_permite_lectura_y_bloquea_aprobaciones() {
    let raiz = temporal("mcp-lectura");
    let fiber_dir = raiz.join("fiber");
    let bib_dir = raiz.join("biblioteca");
    fs::create_dir_all(&fiber_dir).unwrap();
    fs::create_dir_all(&bib_dir).unwrap();

    let anunciadas = super::mcp::herramientas();
    let nombres: Vec<&str> = anunciadas
        .iter()
        .map(|h| h["name"].as_str().expect("herramienta sin nombre"))
        .collect();
    let esperadas = [
        "biblioteca_estado_cache",
        "biblioteca_buscar_cache",
        "biblioteca_detalle_cache",
        "biblioteca_ranking_cache",
        "biblioteca_rankings_resumen_cache",
        "biblioteca_empresas_cache",
        "biblioteca_empresa_detalle_cache",
        "biblioteca_listar_instalados",
        "biblioteca_detalle_instalado",
        "biblioteca_listar_reforzados",
        "biblioteca_detalle_reforzado",
        "biblioteca_estado_agentes",
    ];
    assert_eq!(nombres, esperadas);
    for h in &anunciadas {
        assert!(!h["description"].as_str().unwrap_or("").trim().is_empty());
        assert_eq!(h["inputSchema"]["type"], "object");
        assert_eq!(h["inputSchema"]["additionalProperties"], false);
        assert!(h["inputSchema"]["properties"].is_object());
        assert!(h["inputSchema"]["required"].is_array());
    }
    for prohibida in [
        "biblioteca_preparar_instalacion",
        "biblioteca_aprobar_instalacion",
        "biblioteca_descartar_propuesta",
        "biblioteca_quitar_instalado",
        "biblioteca_preparar_reforzado",
        "biblioteca_aprobar_reforzado",
        "biblioteca_descartar_propuesta_reforzada",
        "biblioteca_activar_reforzado",
        "biblioteca_desactivar_reforzado",
        "biblioteca_quitar_reforzado",
        "biblioteca_limpiar_cache",
    ] {
        assert!(
            !nombres.contains(&prohibida),
            "No debe anunciarse la acción humana {prohibida}"
        );
    }
    let globales = crate::contratos::mcp::herramientas();
    for esperada in esperadas {
        assert!(
            globales.iter().any(|h| h["name"] == esperada),
            "tools/list debe anunciar {esperada}"
        );
    }

    let lectura = super::mcp::llamar(
        &fiber_dir,
        "biblioteca_estado_agentes",
        json!({ "proyectoId": "proy-mcp" }),
    )
    .unwrap();
    assert_eq!(lectura["activo"], false);

    let err_inst = super::mcp::llamar(
        &fiber_dir,
        "biblioteca_aprobar_instalacion",
        json!({}),
    )
    .unwrap_err();
    assert!(err_inst.starts_with("BIBLIOTECA_APROBACION:"));

    let err_act = super::mcp::llamar(
        &fiber_dir,
        "biblioteca_activar_reforzado",
        json!({}),
    )
    .unwrap_err();
    assert!(err_act.starts_with("BIBLIOTECA_APROBACION:"));

    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn lo_instalado_para_el_equipo_llega_a_cualquier_proyecto_sin_duplicarse() {
    let dir = temporal("equipo");
    instalar_paquete_prueba(&dir, super::instalacion_tipos::PROYECTO_EQUIPO);
    let ajeno = preparar_entrega_proyecto(&dir, "proy-nuevo").unwrap();
    assert_eq!(ajeno.archivos.len(), 4);
    assert!(ajeno.problemas_integridad.is_empty());
    instalar_paquete_prueba(&dir, "proy-nuevo");
    assert_eq!(preparar_entrega_proyecto(&dir, "proy-nuevo").unwrap().archivos.len(), 4);
}

#[test]
fn una_skill_instalada_solo_llega_si_el_proyecto_la_marca_o_es_de_siempre() {
    let dir = temporal("marcadas");
    let equipo = super::instalacion_tipos::PROYECTO_EQUIPO;
    instalar_paquete_prueba(&dir, equipo);
    marcar(&dir, equipo, false);
    let skills = |proyecto: &str| preparar_entrega_proyecto(&dir, proyecto).unwrap().archivos.iter()
        .filter(|a| a.ruta.starts_with("biblioteca/skills/")).count();
    assert_eq!(skills("proy-nuevo"), 0);
    marcar(&dir, "proy-nuevo", true);
    assert_eq!(skills("proy-nuevo"), 2);
    assert_eq!(skills("proy-otro"), 0);
    marcar(&dir, equipo, true);
    assert_eq!(skills("proy-otro"), 2);
}

#[test]
fn solo_el_cierre_recibe_las_skills_del_equipo_sin_marcar_y_filtra_bloqueadas() {
    let dir = temporal("auditoria-final");
    let equipo = super::instalacion_tipos::PROYECTO_EQUIPO;
    instalar_paquete_prueba(&dir, equipo);
    marcar(&dir, equipo, false);
    let indice = super::skills_marcadas::para_cierre(&dir, "prueba").unwrap();
    assert_eq!(indice.len(), 1);
    assert_eq!(indice[0].0, "Experto Rust");
    assert!(indice[0].2.contains("tipos estrictos"));
    assert!(!indice[0].2.contains("borrowing"));
    let entrega = preparar_entrega_proyecto(&dir, "prueba").unwrap();
    assert!(
        !entrega
            .archivos
            .iter()
            .any(|a| a.ruta.starts_with("biblioteca/skills/"))
    );
    let valor = json!({"skills":[{"name":"Experto Rust","path":"development/rust-expert","category":"development","description":"Rust","skillspector":{"recommendation":"DO_NOT_INSTALL","score":5,"severity":"CRITICAL","issueCount":1}}]});
    let catalogo = parsear_catalogo(&serde_json::to_vec(&valor).unwrap()).unwrap();
    super::cache::guardar_catalogo(&dir, "local", 5, &catalogo).unwrap();
    assert!(
        super::skills_marcadas::para_cierre(&dir, "prueba")
            .unwrap()
            .is_empty()
    );
}
