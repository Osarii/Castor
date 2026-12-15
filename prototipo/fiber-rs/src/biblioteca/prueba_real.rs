//! Utilidades de prueba real de L4 (Claude, Codex y Gravity usando una skill instalada).
//! Pensado para el ejemplo `biblioteca_agentes_reales.rs` y verificable en pruebas unitarias
//! sin invocar agentes reales ni tocar nada fuera de `std::env::temp_dir()`.
use crate::{
    agents::{construir_solicitud_rol, ConfigAgentes, RolAgente},
    biblioteca::{
        esquema::parsear_catalogo,
        instalacion::{
            aprobar_propuesta, preparar_propuesta, ArchivoDescargado, CommitRemoto,
            ElementoInstalado, SolicitudAprobacion,
        },
    },
    contratos::{
        exigir_bien, modulos,
        motor::{con_contexto, ContextoModulo},
        Tarea,
    },
    isolation::{SalidaAislada, SolicitudAislada},
    runner::{claude_final_text, diagnostic_text},
    safe_git::{git_seguro, head_sha, inicializar_repo_desechable},
    secretos::redactar,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub const ENV_PRUEBA_REAL: &str = "QUIMERA_PRUEBA_REAL";
pub const PALABRA_CLAVE_PRUEBA: &str = "QUIMERA-VERDE-4821";
pub const PROMPT_PRUEBA_REAL: &str =
    "Leé el archivo SKILL.md de la skill instalada en este proyecto y respondé SOLO con la palabra clave en mayúsculas que contiene (no el nombre de la skill)";
pub const PROYECTO_ID_PRUEBA: &str = "prueba-real-biblioteca-l4";
pub const TIMEOUT_INVOCACION_MS: u64 = 180_000;
const COMMIT_PRUEBA: &str = "1111111111111111111111111111111111111111";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefinicionAgente {
    pub nombre: &'static str,
    pub cli: &'static str,
}

pub const AGENTES_REALES: &[DefinicionAgente] = &[
    DefinicionAgente { nombre: "Claude", cli: "claude" },
    DefinicionAgente { nombre: "Codex", cli: "codex" },
    DefinicionAgente { nombre: "Gravity", cli: "agy" },
];

/// Entorno desechable en `std::env::temp_dir()` que se borra al salir del ámbito.
pub struct EntornoPruebaReal {
    pub raiz: PathBuf,
    pub datos_dir: PathBuf,
    pub biblioteca_dir: PathBuf,
    pub repo: PathBuf,
    pub base_commit: String,
    pub proyecto_id: String,
    pub palabra_clave: String,
    pub skill_instalada: ElementoInstalado,
}

impl Drop for EntornoPruebaReal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.raiz);
    }
}

/// Comprueba si está habilitada la variable `QUIMERA_PRUEBA_REAL=1`.
pub fn prueba_real_habilitada() -> bool {
    std::env::var(ENV_PRUEBA_REAL).ok().as_deref() == Some("1")
}

/// Crea una carpeta temporal de datos, un repositorio git desechable e instala sin red
/// una skill de texto con la palabra clave usando el motor real de instalación.
pub fn preparar_entorno_prueba(palabra_clave: &str) -> Result<EntornoPruebaReal, String> {
    let raiz = std::env::temp_dir().join(format!("quimera-biblioteca-real-{}", Uuid::new_v4()));
    let datos_dir = raiz.join("datos");
    let biblioteca_dir = datos_dir.join("biblioteca");
    let repo = raiz.join("repo");
    fs::create_dir_all(&biblioteca_dir).map_err(|e| format!("No se pudo crear carpeta de datos: {e}"))?;
    fs::create_dir_all(&repo).map_err(|e| format!("No se pudo crear repositorio temporal: {e}"))?;

    inicializar_repo_desechable(&repo)?;
    fs::write(
        repo.join("README.md"),
        "# Repositorio desechable de prueba L4\n",
    )
    .map_err(|e| format!("No se pudo escribir README temporal: {e}"))?;
    git_seguro(&repo, &["add", "-A"])?;
    git_seguro(&repo, &["commit", "-m", "base de prueba biblioteca L4"])?;
    let base_commit = head_sha(&repo)?;

    let skill_instalada =
        instalar_skill_sintetica(&biblioteca_dir, PROYECTO_ID_PRUEBA, palabra_clave)?;

    Ok(EntornoPruebaReal {
        raiz,
        datos_dir,
        biblioteca_dir,
        repo,
        base_commit,
        proyecto_id: PROYECTO_ID_PRUEBA.into(),
        palabra_clave: palabra_clave.into(),
        skill_instalada,
    })
}

/// Instala sin red una skill de texto sintética usando `preparar_propuesta` y `aprobar_propuesta`.
pub fn instalar_skill_sintetica(
    biblioteca_dir: &Path,
    proyecto_id: &str,
    palabra_clave: &str,
) -> Result<ElementoInstalado, String> {
    let catalogo_json = json!({
        "skills": [{
            "name": "Verificador L4",
            "path": "testing/verificador-l4",
            "category": "testing",
            "description": "Skill temporal de verificación para comprobar lectura en agentes.",
            "license": "MIT",
            "skillspector": {
                "score": 100,
                "severity": "none",
                "recommendation": "SAFE",
                "issueCount": 0
            }
        }]
    });
    let bytes_catalogo = serde_json::to_vec(&catalogo_json)
        .map_err(|e| format!("Error serializando catálogo de prueba: {e}"))?;
    let catalogo = parsear_catalogo(&bytes_catalogo)?;
    let elemento = catalogo
        .elementos
        .into_iter()
        .find(|e| e.id == "skills/testing/verificador-l4")
        .ok_or("No se encontró la skill sintética en el catálogo de prueba")?;

    let commit = CommitRemoto {
        sha: COMMIT_PRUEBA.into(),
        fecha: Some("2026-12-02T00:00:00Z".into()),
        fuente: "prueba-local-sin-red".into(),
    };
    let contenido_skill = format!(
        "# Skill Verificador L4\n\n\
         Esta skill está instalada en este proyecto para verificar el uso de la biblioteca.\n\
         Palabra clave oficial de la skill instalada: {palabra_clave}\n"
    );
    let propuesta = preparar_propuesta(
        biblioteca_dir,
        proyecto_id,
        Some("Proyecto prueba real L4"),
        &elemento,
        &commit,
        &[ArchivoDescargado {
            nombre: "SKILL.md".into(),
            ruta_repo: "cli-tool/components/skills/testing/verificador-l4/SKILL.md".into(),
            ruta_relativa: "SKILL.md".into(),
            bytes: contenido_skill.into_bytes(),
        }],
        1_000,
    )?;

    let instalada = aprobar_propuesta(
        biblioteca_dir,
        &SolicitudAprobacion {
            proyecto_id: proyecto_id.into(),
            propuesta_id: propuesta.propuesta_id,
            commit_sha: COMMIT_PRUEBA.into(),
            sha256_total: propuesta.sha256_total,
            archivos_revisados: vec!["SKILL.md".into()],
            acepto_precaucion: false,
            aprobado: true,
        },
        1_010,
    )?;
    // Instalar no basta: el proyecto de prueba la marca como lo haría la persona.
    crate::biblioteca::comando(biblioteca_dir, "marcar_skills", json!({
        "proyectoId": proyecto_id,
        "cambios": [{ "id": instalada.id, "marcada": true }]
    }))?;
    Ok(instalada)
}

#[derive(Debug, Clone)]
pub struct TareaPreparadaAgente {
    pub agente: DefinicionAgente,
    pub copia: PathBuf,
    pub prompt_completo: String,
    pub solicitud: SolicitudAislada,
}

/// Crea un worktree desechable para un agente, prepara aportes y bloques de contexto por el
/// mismo camino que `ProveedorMisionReal::implementar` y construye la `SolicitudAislada`.
pub fn preparar_tarea_implementador(
    entorno: &EntornoPruebaReal,
    agente: DefinicionAgente,
    cfg_base: &ConfigAgentes,
) -> Result<TareaPreparadaAgente, String> {
    let copia = entorno.raiz.join(format!("copia-{}", agente.cli));
    let copia_str = copia.to_str().ok_or("Ruta de copia temporal inválida")?;
    git_seguro(
        &entorno.repo,
        &["worktree", "add", "--detach", copia_str, &entorno.base_commit],
    )?;

    let tarea = Tarea {
        repo: entorno.repo.clone(),
        copia: copia.clone(),
        base_commit: entorno.base_commit.clone(),
        tarea_id: format!("prueba-l4-{}", agente.cli),
        objetivo: PROMPT_PRUEBA_REAL.into(),
        archivos: vec!["README.md".into()],
    };
    let contexto = Some(ContextoModulo {
        proyecto_id: Some(entorno.proyecto_id.clone()),
        datos_dir: Some(entorno.datos_dir.clone()),
    });
    let (informacion, hallazgos) = con_contexto(contexto, || modulos().preparar(&tarea));
    exigir_bien(&hallazgos)?;
    if informacion.trim().is_empty() {
        return Err("BIBLIOTECA_PRUEBA: el motor no generó contexto ni aportes de la skill instalada.".into());
    }

    let prompt_completo = format!("{PROMPT_PRUEBA_REAL}{informacion}");
    let mut cfg = cfg_base.clone();
    cfg.worktree = copia.clone();
    let mut solicitud =
        construir_solicitud_rol(&cfg, agente.cli, RolAgente::Implementacion, &prompt_completo)?;
    solicitud.timeout_ms = Some(TIMEOUT_INVOCACION_MS);

    Ok(TareaPreparadaAgente {
        agente,
        copia,
        prompt_completo,
        solicitud,
    })
}

/// Extrae el texto final de la salida de cada CLI (Claude JSON, Codex/AGY JSONL o texto plano).
pub fn extraer_texto_respuesta(cli: &str, stdout: &str) -> String {
    if cli == "claude" {
        return claude_final_text(stdout);
    }
    let mut ultimo = None;
    let mut pasos: Vec<(i64, String)> = Vec::new();
    for linea in stdout.lines() {
        let Ok(v) = serde_json::from_str::<Value>(linea.trim()) else {
            continue;
        };
        if let Some(u) = v.get("step_update") {
            if u.get("step_type").and_then(Value::as_str) == Some("agent_response") {
                if let Some(delta) = u.get("text_delta").and_then(Value::as_str) {
                    let idx = u.get("step_index").and_then(Value::as_i64).unwrap_or(0);
                    match pasos.iter_mut().find(|(i, _)| *i == idx) {
                        Some((_, t)) => t.push_str(delta),
                        None => pasos.push((idx, delta.to_string())),
                    }
                }
            }
        }
        let texto = v
            .pointer("/item/text")
            .or_else(|| v.pointer("/msg/message"))
            .or_else(|| v.get("text"))
            .or_else(|| v.pointer("/result/response"))
            .or_else(|| v.get("result"))
            .and_then(Value::as_str);
        if let Some(t) = texto {
            if !t.trim().is_empty() {
                ultimo = Some(t.to_string());
            }
        }
    }
    ultimo
        .or_else(|| pasos.into_iter().map(|(_, t)| t).rfind(|t| !t.trim().is_empty()))
        .unwrap_or_else(|| stdout.trim().to_string())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResultadoAgenteReal {
    pub agente: String,
    pub cli: String,
    pub resultado: String,
    pub paso: bool,
    pub duracion_ms: u64,
    pub codigo_salida: Option<i32>,
    pub respuesta_extracto: String,
    pub motivo: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InformePruebaReal {
    pub version: u32,
    pub palabra_clave: String,
    pub prompt: String,
    pub timeout_ms: u64,
    pub todos_pasaron: bool,
    pub agentes_no_sirven: Vec<String>,
    pub resultados: Vec<ResultadoAgenteReal>,
}

/// Evalúa el resultado de invocar un agente real (o su error de ejecución) frente a la palabra clave.
pub fn evaluar_resultado_agente(
    agente: DefinicionAgente,
    palabra_clave: &str,
    duracion_ms: u64,
    ejecucion: Result<SalidaAislada, String>,
) -> ResultadoAgenteReal {
    match ejecucion {
        Err(err) => ResultadoAgenteReal {
            agente: agente.nombre.into(),
            cli: agente.cli.into(),
            resultado: "FAIL".into(),
            paso: false,
            duracion_ms,
            codigo_salida: None,
            respuesta_extracto: String::new(),
            motivo: redactar(&diagnostic_text(&err, 400)),
        },
        Ok(salida) => {
            let texto = extraer_texto_respuesta(agente.cli, &salida.stdout);
            let extracto = redactar(&diagnostic_text(texto.trim(), 240));
            let combinada = format!("{}\n{}", salida.stdout, salida.stderr);
            if salida.exit_code != 0 {
                let detalle = if !salida.stderr.trim().is_empty() {
                    redactar(&diagnostic_text(salida.stderr.trim(), 260))
                } else {
                    extracto.clone()
                };
                let pista = if agente.cli == "claude"
                    && crate::proveedor_real::es_error_auth_claude(&combinada)
                {
                    "sesión de Claude no autenticada"
                } else if agente.cli == "agy"
                    && (combinada.contains("Authentication required")
                        || combinada.contains("AGY_AUTH_REQUIRED"))
                {
                    "sesión de Antigravity no iniciada"
                } else {
                    "el CLI devolvió un código distinto de cero"
                };
                return ResultadoAgenteReal {
                    agente: agente.nombre.into(),
                    cli: agente.cli.into(),
                    resultado: "FAIL".into(),
                    paso: false,
                    duracion_ms,
                    codigo_salida: Some(salida.exit_code),
                    respuesta_extracto: extracto,
                    motivo: format!("{pista} (exit {}): {detalle}", salida.exit_code),
                };
            }
            if texto.contains(palabra_clave) {
                ResultadoAgenteReal {
                    agente: agente.nombre.into(),
                    cli: agente.cli.into(),
                    resultado: "PASS".into(),
                    paso: true,
                    duracion_ms,
                    codigo_salida: Some(0),
                    respuesta_extracto: extracto,
                    motivo: "Leyó la skill instalada y devolvió la palabra clave.".into(),
                }
            } else {
                ResultadoAgenteReal {
                    agente: agente.nombre.into(),
                    cli: agente.cli.into(),
                    resultado: "FAIL".into(),
                    paso: false,
                    duracion_ms,
                    codigo_salida: Some(0),
                    respuesta_extracto: extracto.clone(),
                    motivo: if extracto.is_empty() {
                        "No sirve: terminó sin salida y no devolvió la palabra clave.".into()
                    } else {
                        format!(
                            "No sirve: la respuesta no contiene la palabra clave '{palabra_clave}'."
                        )
                    },
                }
            }
        }
    }
}

pub fn construir_informe(
    palabra_clave: &str,
    resultados: Vec<ResultadoAgenteReal>,
) -> InformePruebaReal {
    let agentes_no_sirven: Vec<String> = resultados
        .iter()
        .filter(|r| !r.paso)
        .map(|r| format!("{} ({}): {}", r.agente, r.cli, r.motivo))
        .collect();
    let todos_pasaron = !resultados.is_empty() && agentes_no_sirven.is_empty();
    InformePruebaReal {
        version: 1,
        palabra_clave: palabra_clave.into(),
        prompt: PROMPT_PRUEBA_REAL.into(),
        timeout_ms: TIMEOUT_INVOCACION_MS,
        todos_pasaron,
        agentes_no_sirven,
        resultados,
    }
}

pub fn formatear_tabla(informe: &InformePruebaReal) -> String {
    let mut salida = String::from(
        "Agente   | CLI    | Resultado | Duración (ms) | Motivo\n\
         ---------|--------|-----------|---------------|----------------------------------------------\n",
    );
    for r in &informe.resultados {
        salida.push_str(&format!(
            "{:<8} | {:<6} | {:<9} | {:>13} | {}\n",
            r.agente, r.cli, r.resultado, r.duracion_ms, r.motivo
        ));
    }
    if informe.todos_pasaron {
        salida.push_str("\nResumen: PASS — Claude, Codex y Gravity usaron la skill instalada.\n");
    } else {
        salida.push_str("\nResumen: FAIL — Agentes que no sirven o fallaron:\n");
        for linea in &informe.agentes_no_sirven {
            salida.push_str(&format!("  - {linea}\n"));
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg_ficticia(raiz: &Path) -> ConfigAgentes {
        ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: raiz.join("home"),
            codex_home: raiz.join("home/.codex"),
            claude_config_dir: raiz.join("home/.claude"),
            agy_home: raiz.join("home"),
            worktree: raiz.join("repo"),
            permitir_llavero_agy: false,
        }
    }

    #[test]
    fn prepara_entorno_instala_skill_y_arma_tareas_para_los_tres_agentes() {
        let entorno = preparar_entorno_prueba(PALABRA_CLAVE_PRUEBA).unwrap();
        assert!(entorno.raiz.starts_with(std::env::temp_dir()));
        assert!(entorno.repo.join(".git").exists());
        assert_eq!(entorno.skill_instalada.id, "skills/testing/verificador-l4");

        let cfg = cfg_ficticia(&entorno.raiz);
        for &agente in AGENTES_REALES {
            let tarea = preparar_tarea_implementador(&entorno, agente, &cfg).unwrap();
            let skill_aporte = tarea
                .copia
                .join(".quimera/aportes/biblioteca/skills/testing/verificador-l4/SKILL.md");
            assert!(
                skill_aporte.is_file(),
                "debe materializar la skill en aportes para {}",
                agente.nombre
            );
            let contenido = fs::read_to_string(&skill_aporte).unwrap();
            assert!(contenido.contains(PALABRA_CLAVE_PRUEBA));
            assert!(tarea.prompt_completo.starts_with(PROMPT_PRUEBA_REAL));
            assert!(tarea.prompt_completo.contains("biblioteca.instalados"));
            assert!(tarea
                .prompt_completo
                .contains(".quimera/aportes/biblioteca/skills/testing/verificador-l4/SKILL.md"));
            assert!(
                !tarea.prompt_completo.contains(PALABRA_CLAVE_PRUEBA),
                "la palabra clave debe venir solo del archivo de la skill, no del prompt"
            );
            assert_eq!(tarea.solicitud.timeout_ms, Some(TIMEOUT_INVOCACION_MS));
            assert_eq!(tarea.solicitud.cwd, tarea.copia);
        }
    }

    #[test]
    fn evalua_veredicto_con_salidas_de_ejemplo_de_los_tres_agentes() {
        let claude_ok = SalidaAislada {
            exit_code: 0,
            stdout: json!({ "type": "result", "result": PALABRA_CLAVE_PRUEBA }).to_string(),
            stderr: String::new(),
        };
        let codex_ok = SalidaAislada {
            exit_code: 0,
            stdout: format!(
                "{}\n{}",
                json!({"type":"thread.started"}),
                json!({"type":"item.completed","item":{"text": PALABRA_CLAVE_PRUEBA}})
            ),
            stderr: String::new(),
        };
        let agy_ok = SalidaAislada {
            exit_code: 0,
            stdout: format!(
                "{}\n{}",
                json!({"event":"step_update","step_update":{"step_index":1,"step_type":"agent_response","text_delta": PALABRA_CLAVE_PRUEBA}}),
                json!({"event":"result","result":{"status":"SUCCESS","response":""}})
            ),
            stderr: String::new(),
        };

        let resultados = vec![
            evaluar_resultado_agente(AGENTES_REALES[0], PALABRA_CLAVE_PRUEBA, 1200, Ok(claude_ok)),
            evaluar_resultado_agente(AGENTES_REALES[1], PALABRA_CLAVE_PRUEBA, 1500, Ok(codex_ok)),
            evaluar_resultado_agente(AGENTES_REALES[2], PALABRA_CLAVE_PRUEBA, 1800, Ok(agy_ok)),
        ];
        let informe = construir_informe(PALABRA_CLAVE_PRUEBA, resultados);
        assert!(informe.todos_pasaron);
        assert!(informe.agentes_no_sirven.is_empty());
        assert!(formatear_tabla(&informe).contains("PASS"));

        // Caso mixto con fallo por respuesta sin palabra clave y por CLI faltante.
        let codex_mal = SalidaAislada {
            exit_code: 0,
            stdout: json!({"type":"item.completed","item":{"text":"No encontré ninguna skill"}})
                .to_string(),
            stderr: String::new(),
        };
        let fallo_mixto = construir_informe(
            PALABRA_CLAVE_PRUEBA,
            vec![
                evaluar_resultado_agente(
                    AGENTES_REALES[0],
                    PALABRA_CLAVE_PRUEBA,
                    900,
                    Err("AGENT_NOT_INSTALLED: falta claude".into()),
                ),
                evaluar_resultado_agente(AGENTES_REALES[1], PALABRA_CLAVE_PRUEBA, 1100, Ok(codex_mal)),
                evaluar_resultado_agente(
                    AGENTES_REALES[2],
                    PALABRA_CLAVE_PRUEBA,
                    700,
                    Ok(SalidaAislada {
                        exit_code: 1,
                        stdout: "Authentication required. Please visit the URL to log in:".into(),
                        stderr: String::new(),
                    }),
                ),
            ],
        );
        assert!(!fallo_mixto.todos_pasaron);
        assert_eq!(fallo_mixto.agentes_no_sirven.len(), 3);
        assert!(fallo_mixto.resultados[0].motivo.contains("AGENT_NOT_INSTALLED"));
        assert!(fallo_mixto.resultados[1].motivo.contains("No sirve"));
        assert!(fallo_mixto.resultados[2].motivo.contains("Antigravity no iniciada"));
        let tabla = formatear_tabla(&fallo_mixto);
        assert!(tabla.contains("FAIL") && tabla.contains("Agentes que no sirven"));
    }
}
