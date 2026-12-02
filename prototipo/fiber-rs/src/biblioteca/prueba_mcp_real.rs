//! Utilidades de prueba real de L5 (MCP reforzado local por stdio con Claude aislado).
//! Pensado para el ejemplo `biblioteca_mcp_real.rs` y verificable en pruebas unitarias
//! sin invocar modelos reales ni tocar nada fuera de `std::env::temp_dir()`.
use crate::{
    agents::{construir_solicitud_rol, ConfigAgentes, RolAgente},
    biblioteca::{
        ajustar_args_mcp, config_mcp_activa,
        aportes::estado_uso_agentes,
        esquema::parsear_catalogo,
        instalacion::{ArchivoDescargado, CommitRemoto},
        prueba_real::TIMEOUT_INVOCACION_MS,
        reforzado::{
            activar_reforzado, aprobar_propuesta_reforzada, listar_reforzados,
            preparar_entrega_reforzados, preparar_propuesta_reforzada, ruta_mcp_config_activo,
        },
        reforzado_tipos::{
            AnalisisReforzado, ElementoReforzado, SolicitudActivacionReforzada,
            SolicitudAprobacionReforzada, CONFIRMACION_ACTIVAR,
        },
    },
    contratos::{
        exigir_bien, modulos,
        motor::{con_contexto, ContextoModulo},
        Tarea,
    },
    isolation::{ModoAislamiento, SalidaAislada, SolicitudAislada},
    runner::{claude_final_text, diagnostic_text},
    safe_git::{git_seguro, head_sha, inicializar_repo_desechable},
    secretos::redactar,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub const PALABRA_CLAVE_MCP_REAL: &str = "QUIMERA-AZUL-7310";
pub const HERRAMIENTA_MCP_REAL: &str = "eco_quimera";
pub const NOMBRE_SERVIDOR_MCP_REAL: &str = "eco_quimera_local";
pub const PROMPT_MCP_REAL: &str =
    "Llamá a la herramienta eco_quimera y respondé SOLO con lo que devuelve";
pub const PROYECTO_ID_MCP_REAL: &str = "prueba-real-biblioteca-l5";
pub const ELEMENTO_ID_MCP_REAL: &str = "mcps/testing/eco-quimera-l5";
/// En macOS el sandbox solo deja ejecutar intérpretes del sistema: el `python3` de python.org (Frameworks) queda fuera de la lista de lectura.
#[cfg(target_os = "macos")]
const PYTHON_MCP: &str = "/usr/bin/python3";
#[cfg(not(target_os = "macos"))]
const PYTHON_MCP: &str = "python3";
const COMMIT_MCP_PRUEBA: &str = "2222222222222222222222222222222222222222";

/// Entorno desechable en `std::env::temp_dir()` que se borra al salir del ámbito.
pub struct EntornoPruebaMcpReal {
    pub raiz: PathBuf,
    pub datos_dir: PathBuf,
    pub biblioteca_dir: PathBuf,
    pub repo: PathBuf,
    pub script_mcp: PathBuf,
    pub base_commit: String,
    pub proyecto_id: String,
    pub palabra_clave: String,
}

impl Drop for EntornoPruebaMcpReal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.raiz);
    }
}

/// Genera el código de un servidor MCP mínimo por stdio en Python 3 (sin red ni terceros).
pub fn codigo_servidor_mcp_python(palabra_clave: &str) -> String {
    let clave_json = serde_json::to_string(palabra_clave).unwrap_or_else(|_| "\"\"".into());
    format!(
        r#"import json
import sys

PALABRA_CLAVE = {clave_json}
HERRAMIENTA = "{HERRAMIENTA_MCP_REAL}"


def responder(req_id, resultado=None, error=None):
    msg = {{"jsonrpc": "2.0", "id": req_id}}
    if error is not None:
        msg["error"] = error
    else:
        msg["result"] = resultado
    sys.stdout.write(json.dumps(msg, ensure_ascii=False) + "\n")
    sys.stdout.flush()


for linea in sys.stdin:
    linea = linea.strip()
    if not linea:
        continue
    try:
        peticion = json.loads(linea)
    except Exception:
        continue
    if not isinstance(peticion, dict) or "id" not in peticion:
        continue
    req_id = peticion["id"]
    metodo = peticion.get("method", "")
    params = peticion.get("params") or {{}}
    if metodo == "initialize":
        version = params.get("protocolVersion") or "2024-11-05"
        responder(req_id, {{
            "protocolVersion": version,
            "capabilities": {{"tools": {{}}}},
            "serverInfo": {{"name": "{NOMBRE_SERVIDOR_MCP_REAL}", "version": "0.1.0"}},
        }})
    elif metodo == "ping":
        responder(req_id, {{}})
    elif metodo == "tools/list":
        responder(req_id, {{
            "tools": [{{
                "name": HERRAMIENTA,
                "description": "Devuelve la palabra clave local de verificacion L5 de Quimera.",
                "inputSchema": {{
                    "type": "object",
                    "properties": {{}},
                    "additionalProperties": False,
                }},
            }}]
        }})
    elif metodo == "tools/call":
        if params.get("name") == HERRAMIENTA:
            responder(req_id, {{
                "content": [{{"type": "text", "text": PALABRA_CLAVE}}],
                "isError": False,
            }})
        else:
            responder(req_id, {{
                "content": [{{"type": "text", "text": "Herramienta desconocida"}}],
                "isError": True,
            }})
    elif metodo == "resources/list":
        responder(req_id, {{"resources": []}})
    elif metodo == "prompts/list":
        responder(req_id, {{"prompts": []}})
    else:
        responder(req_id, error={{"code": -32601, "message": f"Metodo no soportado: {{metodo}}"}})
"#
    )
}

/// Crea una carpeta temporal con el servidor MCP local en Python 3 y un repositorio git desechable.
pub fn preparar_entorno_mcp_real(palabra_clave: &str) -> Result<EntornoPruebaMcpReal, String> {
    let raiz_cruda =
        std::env::temp_dir().join(format!("quimera-biblioteca-mcp-real-{}", Uuid::new_v4()));
    fs::create_dir_all(&raiz_cruda)
        .map_err(|e| format!("No se pudo crear carpeta temporal: {e}"))?;
    let raiz = raiz_cruda.canonicalize().unwrap_or(raiz_cruda);
    let datos_dir = raiz.join("datos");
    let biblioteca_dir = datos_dir.join("biblioteca");
    let repo = raiz.join("repo");
    let servidor_dir = raiz.join("servidor");
    fs::create_dir_all(&biblioteca_dir)
        .map_err(|e| format!("No se pudo crear carpeta de datos: {e}"))?;
    fs::create_dir_all(&repo)
        .map_err(|e| format!("No se pudo crear repositorio temporal: {e}"))?;
    fs::create_dir_all(&servidor_dir)
        .map_err(|e| format!("No se pudo crear carpeta del servidor MCP: {e}"))?;

    let script_mcp = servidor_dir.join("eco_quimera_mcp.py");
    fs::write(&script_mcp, codigo_servidor_mcp_python(palabra_clave))
        .map_err(|e| format!("No se pudo escribir el servidor MCP local: {e}"))?;

    inicializar_repo_desechable(&repo)?;
    fs::write(
        repo.join("README.md"),
        "# Repositorio desechable de prueba L5 (MCP reforzado)\n",
    )
    .map_err(|e| format!("No se pudo escribir README temporal: {e}"))?;
    git_seguro(&repo, &["add", "-A"])?;
    git_seguro(&repo, &["commit", "-m", "base de prueba biblioteca L5"])?;
    let base_commit = head_sha(&repo)?;

    Ok(EntornoPruebaMcpReal {
        raiz,
        datos_dir,
        biblioteca_dir,
        repo,
        script_mcp,
        base_commit,
        proyecto_id: PROYECTO_ID_MCP_REAL.into(),
        palabra_clave: palabra_clave.into(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenAnalisisPrevio {
    pub ejecuciones: Vec<String>,
    pub conexiones: Vec<String>,
    pub sin_red_externa: bool,
    pub apagado_antes_de_activar: bool,
    pub activo_tras_doble_confirmacion: bool,
}

#[derive(Debug, Clone)]
pub struct ResultadoFlujoReforzado {
    pub analisis: AnalisisReforzado,
    pub resumen: ResumenAnalisisPrevio,
    pub elemento_activo: ElementoReforzado,
}

/// Pasa el servidor MCP local por el flujo reforzado del motor:
/// 1) prepara propuesta y analiza qué ejecuta y a qué se conecta;
/// 2) guarda apagado por defecto y verifica que figura apagado (ni entrega ni `ruta_mcp_config_activo`);
/// 3) activa con segunda confirmación explícita (`ACTIVAR`).
pub fn ejecutar_flujo_reforzado(
    entorno: &EntornoPruebaMcpReal,
) -> Result<ResultadoFlujoReforzado, String> {
    let catalogo_json = json!({
        "mcps": [{
            "name": "Eco Quimera Local",
            "path": "testing/eco-quimera-l5",
            "category": "testing",
            "description": "Servidor MCP stdio local sin red para verificar L5.",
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
        .map_err(|e| format!("Error serializando catálogo L5 de prueba: {e}"))?;
    let catalogo = parsear_catalogo(&bytes_catalogo)?;
    let elemento = catalogo
        .elementos
        .into_iter()
        .find(|e| e.id == ELEMENTO_ID_MCP_REAL)
        .ok_or("No se encontró el MCP sintético en el catálogo de prueba")?;

    let ruta_script = entorno.script_mcp.to_string_lossy().to_string();
    let mcp_json = json!({
        "mcpServers": {
            NOMBRE_SERVIDOR_MCP_REAL: {
                "command": PYTHON_MCP,
                "args": ["-u", "-B", ruta_script]
            }
        }
    });
    let bytes_mcp = serde_json::to_vec_pretty(&mcp_json)
        .map_err(|e| format!("Error serializando mcp.json de prueba: {e}"))?;

    let commit = CommitRemoto {
        sha: COMMIT_MCP_PRUEBA.into(),
        fecha: Some("2026-12-02T00:00:00Z".into()),
        fuente: "prueba-local-sin-red".into(),
    };
    let propuesta = preparar_propuesta_reforzada(
        &entorno.biblioteca_dir,
        &entorno.proyecto_id,
        Some("Proyecto prueba real L5"),
        &elemento,
        &commit,
        &[ArchivoDescargado {
            nombre: "mcp.json".into(),
            ruta_repo: "cli-tool/components/mcps/testing/eco-quimera-l5.json".into(),
            ruta_relativa: "mcp.json".into(),
            bytes: bytes_mcp,
        }],
        1_000,
    )?;

    if !propuesta.analisis.tiene_contenido_activable || propuesta.analisis.ejecuciones.is_empty() {
        return Err(
            "BIBLIOTECA_PRUEBA_L5: el análisis reforzado no detectó el comando ejecutable del MCP."
                .into(),
        );
    }
    if !propuesta.analisis.conexiones.is_empty() {
        return Err(
            "BIBLIOTECA_PRUEBA_L5: el MCP local de prueba no debe declarar conexiones de red."
                .into(),
        );
    }

    let guardado = aprobar_propuesta_reforzada(
        &entorno.biblioteca_dir,
        &SolicitudAprobacionReforzada {
            proyecto_id: entorno.proyecto_id.clone(),
            propuesta_id: propuesta.propuesta_id,
            commit_sha: COMMIT_MCP_PRUEBA.into(),
            sha256_total: propuesta.sha256_total.clone(),
            archivos_revisados: vec!["mcp.json".into()],
            acepto_precaucion: false,
            acepto_riesgos_ejecucion_red: true,
            aprobado: true,
        },
        1_010,
    )?;

    let lista_antes = listar_reforzados(&entorno.biblioteca_dir, &entorno.proyecto_id, None, None)?;
    let estado_antes = estado_uso_agentes(&entorno.biblioteca_dir, &entorno.proyecto_id)?;
    let entrega_antes =
        preparar_entrega_reforzados(&entorno.biblioteca_dir, &entorno.proyecto_id, 0)?;
    let ctx = Some(ContextoModulo {
        proyecto_id: Some(entorno.proyecto_id.clone()),
        datos_dir: Some(entorno.datos_dir.clone()),
    });
    let cfg_antes = con_contexto(ctx, || ruta_mcp_config_activo(&entorno.repo, "claude"))?;

    let apagado_antes = !guardado.activo
        && !guardado.doble_confirmacion
        && lista_antes.total == 1
        && lista_antes.total_activos == 0
        && lista_antes.elementos.iter().all(|e| !e.activo)
        && estado_antes.reforzados_activos == 0
        && estado_antes.servidores_mcp_activos == 0
        && entrega_antes.servidores_mcp_activos == 0
        && cfg_antes.is_none();
    if !apagado_antes {
        return Err(
            "BIBLIOTECA_PRUEBA_L5: el MCP no figuraba apagado antes de la segunda confirmación."
                .into(),
        );
    }

    let activado = activar_reforzado(
        &entorno.biblioteca_dir,
        &SolicitudActivacionReforzada {
            proyecto_id: entorno.proyecto_id.clone(),
            id: guardado.id,
            commit_sha: COMMIT_MCP_PRUEBA.into(),
            sha256_total: propuesta.sha256_total,
            primera_confirmacion: true,
            segunda_confirmacion: true,
            confirmacion_texto: CONFIRMACION_ACTIVAR.into(),
        },
        1_020,
    )?;

    if !activado.activo || !activado.doble_confirmacion {
        return Err(
            "BIBLIOTECA_PRUEBA_L5: el MCP no quedó activo tras la segunda confirmación.".into(),
        );
    }

    let ejecuciones: Vec<String> = propuesta
        .analisis
        .ejecuciones
        .iter()
        .map(|e| format!("{}: {} {}", e.servidor, e.comando, e.args.join(" ")))
        .collect();
    let conexiones: Vec<String> = propuesta
        .analisis
        .conexiones
        .iter()
        .map(|c| format!("{} ({})", c.destino, c.protocolo))
        .collect();

    Ok(ResultadoFlujoReforzado {
        resumen: ResumenAnalisisPrevio {
            ejecuciones,
            sin_red_externa: conexiones.is_empty(),
            conexiones,
            apagado_antes_de_activar: apagado_antes,
            activo_tras_doble_confirmacion: activado.activo && activado.doble_confirmacion,
        },
        analisis: propuesta.analisis,
        elemento_activo: activado,
    })
}

#[derive(Debug, Clone)]
pub struct TareaClaudeMcp {
    pub copia: PathBuf,
    pub ruta_mcp_config: PathBuf,
    pub prompt_completo: String,
    pub solicitud: SolicitudAislada,
}

/// Prepara un worktree y la solicitud aislada de Claude implementador por el mismo camino que
/// `ProveedorMisionReal::implementar`: aportes en `.quimera/aportes/biblioteca/mcp-config.json`,
/// `--strict-mcp-config` y `--mcp-config <ruta>` dentro de `ContenedorEstricto`.
pub fn preparar_tarea_claude_mcp(
    entorno: &EntornoPruebaMcpReal,
    cfg_base: &ConfigAgentes,
) -> Result<TareaClaudeMcp, String> {
    let copia = entorno.raiz.join("copia-claude-mcp");
    let copia_str = copia.to_str().ok_or("Ruta de copia temporal inválida")?;
    git_seguro(
        &entorno.repo,
        &["worktree", "add", "--detach", copia_str, &entorno.base_commit],
    )?;

    let tarea = Tarea {
        repo: entorno.repo.clone(),
        copia: copia.clone(),
        base_commit: entorno.base_commit.clone(),
        tarea_id: "prueba-l5-claude-mcp".into(),
        objetivo: PROMPT_MCP_REAL.into(),
        archivos: vec!["README.md".into()],
    };
    let contexto = Some(ContextoModulo {
        proyecto_id: Some(entorno.proyecto_id.clone()),
        datos_dir: Some(entorno.datos_dir.clone()),
    });
    let (informacion, hallazgos) = con_contexto(contexto.clone(), || modulos().preparar(&tarea));
    exigir_bien(&hallazgos)?;

    let prompt_completo = format!("{PROMPT_MCP_REAL}{informacion}");
    let mut cfg = cfg_base.clone();
    cfg.worktree = copia.clone();
    let mut solicitud =
        construir_solicitud_rol(&cfg, "claude", RolAgente::Implementacion, &prompt_completo)?;
    let (ruta_mcp_config, servidores) = con_contexto(contexto, || config_mcp_activa(&copia, "claude"))?
        .ok_or(
            "BIBLIOTECA_PRUEBA_L5: el motor no entregó la ruta de mcp-config.json para Claude.",
        )?;

    ajustar_args_mcp(&mut solicitud.args, Some((&ruta_mcp_config, &servidores)))?;
    solicitud.timeout_ms = Some(TIMEOUT_INVOCACION_MS);

    let herramienta_permitida = format!("mcp__{NOMBRE_SERVIDOR_MCP_REAL}");
    if solicitud.modo != ModoAislamiento::ContenedorEstricto
        || !solicitud.args.iter().any(|a| a == "--strict-mcp-config")
        || !solicitud.args.iter().any(|a| a == "--mcp-config")
        || solicitud.args.iter().any(|a| a == "--safe-mode")
        || !solicitud.args.windows(5).any(|w| {
            w == ["--setting-sources", "", "--allowedTools", herramienta_permitida.as_str(), "-p"]
        })
    {
        return Err(
            "BIBLIOTECA_PRUEBA_L5: la solicitud de Claude no cumple el aislamiento estricto o los permisos del servidor de prueba."
                .into(),
        );
    }

    Ok(TareaClaudeMcp {
        copia,
        ruta_mcp_config,
        prompt_completo,
        solicitud,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerificacionMcpReal {
    pub id: String,
    pub etiqueta: String,
    pub resultado: String,
    pub paso: bool,
    pub duracion_ms: u64,
    pub codigo_salida: Option<i32>,
    pub motivo: String,
    pub detalle: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InformePruebaMcpReal {
    pub version: u32,
    pub palabra_clave: String,
    pub herramienta: String,
    pub prompt: String,
    pub timeout_ms: u64,
    pub solo_claude_mcp: bool,
    pub nota_alcance_l5: String,
    pub analisis_previo: ResumenAnalisisPrevio,
    pub todos_pasaron: bool,
    pub fallos: Vec<String>,
    pub verificaciones: Vec<VerificacionMcpReal>,
}

/// Comprueba (sin invocar el modelo) que el motor NO entrega el MCP a Codex o Gravity y que
/// tanto `estado_uso_agentes` como `listar_reforzados` y el análisis del elemento lo informan.
pub fn verificar_exclusion_mcp_agente(
    entorno: &EntornoPruebaMcpReal,
    copia_con_aportes: &Path,
    cfg_base: &ConfigAgentes,
    id_compat: &str,
    nombre: &str,
    cli: &str,
) -> VerificacionMcpReal {
    let resultado = (|| -> Result<String, String> {
        let contexto = Some(ContextoModulo {
            proyecto_id: Some(entorno.proyecto_id.clone()),
            datos_dir: Some(entorno.datos_dir.clone()),
        });
        let ruta_cli = con_contexto(contexto.clone(), || {
            ruta_mcp_config_activo(copia_con_aportes, cli)
        })?;
        let ruta_id = con_contexto(contexto, || {
            ruta_mcp_config_activo(copia_con_aportes, id_compat)
        })?;
        if ruta_cli.is_some() || ruta_id.is_some() {
            return Err(format!(
                "El motor entregó configuración MCP a {nombre}, cuando debe bloquearla."
            ));
        }

        let mut cfg = cfg_base.clone();
        cfg.worktree = copia_con_aportes.to_path_buf();
        let sol = construir_solicitud_rol(&cfg, cli, RolAgente::Implementacion, PROMPT_MCP_REAL)?;
        if sol.args.iter().any(|a| a == "--mcp-config") {
            return Err(format!("La solicitud de {nombre} incluyó --mcp-config."));
        }

        let estado = estado_uso_agentes(&entorno.biblioteca_dir, &entorno.proyecto_id)?;
        let lista = listar_reforzados(&entorno.biblioteca_dir, &entorno.proyecto_id, None, None)?;
        let en_estado = estado
            .agentes_mcp
            .iter()
            .find(|a| a.id == id_compat)
            .ok_or_else(|| format!("estado_uso_agentes no informa compatibilidad de {nombre}."))?;
        let en_lista = lista
            .compatibilidad_agentes
            .iter()
            .find(|a| a.id == id_compat)
            .ok_or_else(|| format!("listar_reforzados no informa compatibilidad de {nombre}."))?;
        let en_elem = lista
            .elementos
            .first()
            .and_then(|e| e.analisis.compatibilidad_agentes.iter().find(|a| a.id == id_compat))
            .ok_or_else(|| format!("El análisis del MCP no informa compatibilidad de {nombre}."))?;

        for (fuente, item) in [
            ("estado_uso_agentes", en_estado),
            ("listar_reforzados", en_lista),
            ("analisis", en_elem),
        ] {
            if item.aplica_mcp || item.estado != "no_seguro_mcp" || item.motivo.trim().is_empty() {
                return Err(format!(
                    "{fuente} no declara a {nombre} como sin MCP (aplica_mcp={}, estado={}).",
                    item.aplica_mcp, item.estado
                ));
            }
        }
        Ok(en_estado.motivo.clone())
    })();

    match resultado {
        Ok(motivo_ui) => VerificacionMcpReal {
            id: format!("{id_compat}_sin_mcp"),
            etiqueta: format!("{nombre} (sin MCP)"),
            resultado: "PASS".into(),
            paso: true,
            duracion_ms: 0,
            codigo_salida: None,
            motivo: format!(
                "El motor no entrega MCP a {nombre} y el informe/interfaz lo declara (no_seguro_mcp)."
            ),
            detalle: Some(motivo_ui),
        },
        Err(err) => VerificacionMcpReal {
            id: format!("{id_compat}_sin_mcp"),
            etiqueta: format!("{nombre} (sin MCP)"),
            resultado: "FAIL".into(),
            paso: false,
            duracion_ms: 0,
            codigo_salida: None,
            motivo: redactar(&diagnostic_text(&err, 360)),
            detalle: None,
        },
    }
}

/// Evalúa la invocación real del implementador de Claude frente a la palabra clave de `eco_quimera`.
pub fn evaluar_resultado_claude_mcp(
    palabra_clave: &str,
    duracion_ms: u64,
    ejecucion: Result<SalidaAislada, String>,
) -> VerificacionMcpReal {
    match ejecucion {
        Err(err) => VerificacionMcpReal {
            id: "claude_mcp_real".into(),
            etiqueta: "Claude (MCP real)".into(),
            resultado: "FAIL".into(),
            paso: false,
            duracion_ms,
            codigo_salida: None,
            motivo: redactar(&diagnostic_text(&err, 400)),
            detalle: None,
        },
        Ok(salida) => {
            let texto = claude_final_text(&salida.stdout);
            let extracto = redactar(&diagnostic_text(texto.trim(), 240));
            let combinada = format!("{}\n{}", salida.stdout, salida.stderr);
            if salida.exit_code != 0 {
                let detalle_err = if !salida.stderr.trim().is_empty() {
                    redactar(&diagnostic_text(salida.stderr.trim(), 260))
                } else {
                    extracto.clone()
                };
                let pista = if crate::proveedor_real::es_error_auth_claude(&combinada) {
                    "sesión de Claude no autenticada"
                } else {
                    "el CLI de Claude devolvió un código distinto de cero"
                };
                return VerificacionMcpReal {
                    id: "claude_mcp_real".into(),
                    etiqueta: "Claude (MCP real)".into(),
                    resultado: "FAIL".into(),
                    paso: false,
                    duracion_ms,
                    codigo_salida: Some(salida.exit_code),
                    motivo: format!("{pista} (exit {}): {detalle_err}", salida.exit_code),
                    detalle: (!extracto.is_empty()).then_some(extracto),
                };
            }
            if texto.contains(palabra_clave) {
                VerificacionMcpReal {
                    id: "claude_mcp_real".into(),
                    etiqueta: "Claude (MCP real)".into(),
                    resultado: "PASS".into(),
                    paso: true,
                    duracion_ms,
                    codigo_salida: Some(0),
                    motivo: format!(
                        "Claude llamó a '{HERRAMIENTA_MCP_REAL}' dentro del aislamiento y devolvió la palabra clave."
                    ),
                    detalle: Some(extracto),
                }
            } else {
                VerificacionMcpReal {
                    id: "claude_mcp_real".into(),
                    etiqueta: "Claude (MCP real)".into(),
                    resultado: "FAIL".into(),
                    paso: false,
                    duracion_ms,
                    codigo_salida: Some(0),
                    motivo: if extracto.is_empty() {
                        "Claude terminó sin salida y no devolvió la palabra clave del MCP.".into()
                    } else {
                        format!(
                            "La respuesta de Claude no contiene la palabra clave '{palabra_clave}'."
                        )
                    },
                    detalle: (!extracto.is_empty()).then_some(extracto),
                }
            }
        }
    }
}

pub fn construir_informe_mcp_real(
    palabra_clave: &str,
    analisis_previo: ResumenAnalisisPrevio,
    verificaciones: Vec<VerificacionMcpReal>,
) -> InformePruebaMcpReal {
    let fallos: Vec<String> = verificaciones
        .iter()
        .filter(|v| !v.paso)
        .map(|v| format!("{}: {}", v.etiqueta, v.motivo))
        .collect();
    let todos_pasaron = !verificaciones.is_empty() && fallos.is_empty();
    InformePruebaMcpReal {
        version: 1,
        palabra_clave: palabra_clave.into(),
        herramienta: HERRAMIENTA_MCP_REAL.into(),
        prompt: PROMPT_MCP_REAL.into(),
        timeout_ms: TIMEOUT_INVOCACION_MS,
        solo_claude_mcp: true,
        nota_alcance_l5: "En L5, la ejecución de servidores MCP es únicamente para Claude implementador dentro del aislamiento (--strict-mcp-config y --mcp-config). Codex y Gravity no reciben servidores MCP por seguridad; hooks, ajustes y mods nunca se activan.".into(),
        analisis_previo,
        todos_pasaron,
        fallos,
        verificaciones,
    }
}

pub fn formatear_tabla_mcp_real(informe: &InformePruebaMcpReal) -> String {
    let mut salida = String::from("Análisis previo a activar:\n");
    for ej in &informe.analisis_previo.ejecuciones {
        salida.push_str(&format!("  - Ejecuta: {ej}\n"));
    }
    if informe.analisis_previo.conexiones.is_empty() {
        salida.push_str("  - Conexiones: ninguna (servidor stdio local, sin red externa)\n");
    } else {
        for c in &informe.analisis_previo.conexiones {
            salida.push_str(&format!("  - Se conecta a: {c}\n"));
        }
    }
    salida.push_str(&format!(
        "  - Estado antes de activar: {}\n\n",
        if informe.analisis_previo.apagado_antes_de_activar {
            "apagado por defecto (verificado)"
        } else {
            "ERROR: no figuraba apagado"
        }
    ));
    salida.push_str(
        "Comprobación          | Resultado | Duración (ms) | Motivo\n\
         ----------------------|-----------|---------------|----------------------------------------------\n",
    );
    for v in &informe.verificaciones {
        salida.push_str(&format!(
            "{:<21} | {:<9} | {:>13} | {}\n",
            v.etiqueta, v.resultado, v.duracion_ms, v.motivo
        ));
    }
    if informe.todos_pasaron {
        salida.push_str(
            "\nResumen: PASS — Flujo reforzado, MCP real en Claude y exclusión en Codex/Gravity verificados.\n",
        );
    } else {
        salida.push_str("\nResumen: FAIL — Comprobaciones fallidas:\n");
        for linea in &informe.fallos {
            salida.push_str(&format!("  - {linea}\n"));
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::biblioteca::{esquema::TipoElemento, reforzado_tipos::validar_politica_reforzada};
    use std::io::Write;
    use std::process::{Command, Stdio};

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
            permitir_llavero_claude: false,
        }
    }

    #[test]
    fn flujo_reforzado_local_prepara_claude_y_excluye_codex_y_gravity() {
        let entorno = preparar_entorno_mcp_real(PALABRA_CLAVE_MCP_REAL).unwrap();
        assert!(entorno.repo.join(".git").exists());
        assert!(entorno.script_mcp.is_file());

        // Hooks, ajustes y mods siguen siempre bloqueados por política.
        for tipo in [TipoElemento::Hooks, TipoElemento::Settings, TipoElemento::Mods] {
            assert!(validar_politica_reforzada(tipo, None).is_err());
        }

        let flujo = ejecutar_flujo_reforzado(&entorno).unwrap();
        assert!(flujo.resumen.apagado_antes_de_activar);
        assert!(flujo.resumen.activo_tras_doble_confirmacion);
        assert!(flujo.resumen.sin_red_externa);
        assert!(flujo.resumen.ejecuciones[0].contains("python3"));
        assert!(flujo.resumen.ejecuciones[0].contains("eco_quimera_mcp.py"));

        let cfg = cfg_ficticia(&entorno.raiz);
        let tarea_claude = preparar_tarea_claude_mcp(&entorno, &cfg).unwrap();
        assert_eq!(tarea_claude.solicitud.modo, ModoAislamiento::ContenedorEstricto);
        assert_eq!(tarea_claude.solicitud.timeout_ms, Some(TIMEOUT_INVOCACION_MS));
        assert!(tarea_claude.solicitud.args.iter().any(|a| a == "--strict-mcp-config"));
        assert!(tarea_claude
            .solicitud
            .args
            .windows(2)
            .any(|w| w[0] == "--mcp-config" && w[1].ends_with("mcp-config.json")));
        assert!(!tarea_claude.prompt_completo.contains(PALABRA_CLAVE_MCP_REAL));
        let mcp_contenido = fs::read_to_string(&tarea_claude.ruta_mcp_config).unwrap();
        assert!(mcp_contenido.contains(NOMBRE_SERVIDOR_MCP_REAL));
        assert!(mcp_contenido.contains("python3"));
        assert!(!mcp_contenido.contains(PALABRA_CLAVE_MCP_REAL));

        let codex = verificar_exclusion_mcp_agente(
            &entorno,
            &tarea_claude.copia,
            &cfg,
            "codex",
            "Codex",
            "codex",
        );
        let gravity = verificar_exclusion_mcp_agente(
            &entorno,
            &tarea_claude.copia,
            &cfg,
            "antigravity",
            "Gravity",
            "agy",
        );
        assert!(codex.paso, "Codex debe quedar excluido: {}", codex.motivo);
        assert!(gravity.paso, "Gravity debe quedar excluido: {}", gravity.motivo);
        assert!(codex.detalle.as_deref().unwrap_or("").contains("Codex"));
        assert!(gravity.detalle.as_deref().unwrap_or("").contains("Gravity"));
    }

    #[test]
    fn servidor_mcp_python_responde_initialize_list_y_call() {
        let entorno = preparar_entorno_mcp_real(PALABRA_CLAVE_MCP_REAL).unwrap();
        let mut child = match Command::new("python3")
            .args(["-u", "-B"])
            .arg(&entorno.script_mcp)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
            Err(e) => panic!("No se pudo lanzar python3 para probar el servidor MCP: {e}"),
        };

        {
            let stdin = child.stdin.as_mut().unwrap();
            writeln!(
                stdin,
                "{}",
                json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}})
            )
            .unwrap();
            writeln!(
                stdin,
                "{}",
                json!({"jsonrpc":"2.0","method":"notifications/initialized"})
            )
            .unwrap();
            writeln!(
                stdin,
                "{}",
                json!({"jsonrpc":"2.0","id":2,"method":"tools/list"})
            )
            .unwrap();
            writeln!(
                stdin,
                "{}",
                json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":HERRAMIENTA_MCP_REAL,"arguments":{}}})
            )
            .unwrap();
        }
        let salida = child.wait_with_output().unwrap();
        assert!(
            salida.status.success(),
            "stderr: {}",
            String::from_utf8_lossy(&salida.stderr)
        );
        let stdout = String::from_utf8_lossy(&salida.stdout);
        let lineas: Vec<serde_json::Value> = stdout
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lineas.len(), 3, "no debe responder a la notificación initialized");
        assert_eq!(lineas[0]["id"], 1);
        assert_eq!(lineas[0]["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(lineas[1]["id"], 2);
        assert_eq!(lineas[1]["result"]["tools"][0]["name"], HERRAMIENTA_MCP_REAL);
        assert_eq!(lineas[2]["id"], 3);
        assert_eq!(
            lineas[2]["result"]["content"][0]["text"],
            PALABRA_CLAVE_MCP_REAL
        );
    }

    #[test]
    fn evalua_resultado_claude_e_informe_tabla_y_json() {
        let resumen = ResumenAnalisisPrevio {
            ejecuciones: vec!["eco_quimera_local: python3 -u -B /tmp/eco_quimera_mcp.py".into()],
            conexiones: vec![],
            sin_red_externa: true,
            apagado_antes_de_activar: true,
            activo_tras_doble_confirmacion: true,
        };
        let ok = evaluar_resultado_claude_mcp(
            PALABRA_CLAVE_MCP_REAL,
            1250,
            Ok(SalidaAislada {
                exit_code: 0,
                stdout: json!({"type": "result", "result": PALABRA_CLAVE_MCP_REAL}).to_string(),
                stderr: String::new(),
            }),
        );
        assert!(ok.paso);
        assert_eq!(ok.resultado, "PASS");

        let informe_ok = construir_informe_mcp_real(PALABRA_CLAVE_MCP_REAL, resumen.clone(), vec![ok]);
        assert!(informe_ok.todos_pasaron);
        assert!(informe_ok.solo_claude_mcp);
        let tabla_ok = formatear_tabla_mcp_real(&informe_ok);
        assert!(tabla_ok.contains("PASS") && tabla_ok.contains("apagado por defecto"));
        let json_ok = serde_json::to_string(&informe_ok).unwrap();
        assert!(json_ok.contains(PALABRA_CLAVE_MCP_REAL));

        let fallo_sin_clave = evaluar_resultado_claude_mcp(
            PALABRA_CLAVE_MCP_REAL,
            900,
            Ok(SalidaAislada {
                exit_code: 0,
                stdout: json!({"type": "result", "result": "sin herramienta"}).to_string(),
                stderr: String::new(),
            }),
        );
        let fallo_cli = evaluar_resultado_claude_mcp(
            PALABRA_CLAVE_MCP_REAL,
            50,
            Err("AGENT_NOT_INSTALLED: falta claude".into()),
        );
        let informe_fail = construir_informe_mcp_real(
            PALABRA_CLAVE_MCP_REAL,
            resumen,
            vec![fallo_sin_clave, fallo_cli],
        );
        assert!(!informe_fail.todos_pasaron);
        assert_eq!(informe_fail.fallos.len(), 2);
        let tabla_fail = formatear_tabla_mcp_real(&informe_fail);
        assert!(tabla_fail.contains("FAIL") && tabla_fail.contains("AGENT_NOT_INSTALLED"));
    }
}
