//! Credenciales por invocación. El escritorio proporciona el acceso al llavero.
use crate::isolation::{SalidaAislada, SolicitudAislada};
use std::{path::PathBuf, sync::OnceLock};

pub struct Credencial {
    pub llave: String,
    pub automatica: bool,
}

type LeerCredencial = dyn Fn(&str) -> Result<Option<Credencial>, String> + Send + Sync;
static LEER: OnceLock<Box<LeerCredencial>> = OnceLock::new();

pub fn conectar_llavero(leer: impl Fn(&str) -> Result<Option<Credencial>, String> + Send + Sync + 'static) {
    let _ = LEER.set(Box::new(leer));
}

pub fn usa_llave(agente: &str) -> bool {
    modo(agente) == Some(false)
}

pub(crate) fn tiene_respaldo(agente: &str) -> bool {
    modo(agente) == Some(true)
}

fn modo(agente: &str) -> Option<bool> {
    LEER.get().and_then(|leer| leer(agente).ok().flatten()).map(|c| c.automatica)
}

pub(crate) const CUOTA_CONOCIDA: &str = "QUIMERA_USAR_API_POR_CUOTA";

fn no_inicio_edicion(agente: &str, stdout: &str) -> bool {
    let objetos = crate::proveedor_real::evento_terminal::extraer_objetos_json(stdout);
    if agente == "codex" {
        // Se admite la salida de inicio o fallo de un turno sin eventos de herramientas ni archivos.
        !objetos.is_empty() && objetos.iter().all(|v|
            matches!(v["type"].as_str(), Some("thread.started" | "turn.started" | "turn.failed" | "error")))
    } else if agente == "claude" {
        objetos.iter().rev().find(|v| v["type"] == "result" || v.get("is_error").is_some()).is_some_and(|v|
            v["type"] == "result" && v["is_error"] == true && v["num_turns"].as_u64() == Some(0))
    } else { false }
}

struct Perfil(PathBuf);
impl Drop for Perfil {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn preparar(sol: &SolicitudAislada, agente: &str, llave: &str) -> Result<(SolicitudAislada, Perfil), String> {
    let raiz = std::env::temp_dir().canonicalize().map_err(|e| e.to_string())?;
    let perfil = Perfil(raiz.join(format!("quimera-api-{}", uuid::Uuid::new_v4())));
    crate::datos_locales::crear_directorio(&perfil.0).map_err(|e| e.to_string())?;
    let mut privada = sol.clone();
    let (variable, carpeta) = match agente {
        "claude" => ("ANTHROPIC_API_KEY", "CLAUDE_CONFIG_DIR"),
        "codex" => ("OPENAI_API_KEY", "CODEX_HOME"),
        "gemini" => ("GEMINI_API_KEY", "GEMINI_CLI_HOME"),
        _ => return Err("El agente no tiene autenticación por API key habilitada".into()),
    };
    if let Some((_, anterior)) = privada.env.iter().find(|(k, _)| k == carpeta) {
        let anterior = PathBuf::from(anterior);
        privada.escritura_rw.retain(|p| !p.starts_with(&anterior));
        privada.lectura_rx.retain(|p| !p.starts_with(&anterior));
        privada.denegadas.push(anterior);
    }
    privada.env.retain(|(k, _)| ![carpeta, crate::agents::CLAUDE_OAUTH, crate::agents::CLAUDE_TMPDIR, CUOTA_CONOCIDA].contains(&k.as_str()));
    privada.escritura_rw.retain(|p| p == &sol.cwd);
    let ruta = perfil.0.to_string_lossy().into_owned();
    privada.env.extend([
        (variable.into(), llave.into()),
        (carpeta.into(), ruta),
    ]);
    privada.escritura_rw.push(perfil.0.clone());
    if agente == "claude" {
        privada.env.push((crate::agents::CLAUDE_TMPDIR.into(), perfil.0.to_string_lossy().into_owned()));
        privada.args.insert(0, "--bare".into());
        if !privada.args.iter().any(|a| a == "--no-session-persistence") {
            privada.args.insert(0, "--no-session-persistence".into());
        }
    } else if agente == "codex" {
        // Codex carga la llave en el padre. Los comandos del modelo reciben el entorno de sistema mínimo.
        privada.args.splice(0..0, ["-c".into(), "shell_environment_policy.inherit=core".into(),
            "-c".into(), "shell_environment_policy.exclude=[\"OPENAI_API_KEY\"]".into()]);
    }
    Ok((privada, perfil))
}

fn invocar_con_llave(
    sol: &SolicitudAislada,
    agente: &str,
    llave: &str,
    invocar: &impl Fn(&SolicitudAislada, &(dyn Fn(&str) + Send + Sync)) -> Result<SalidaAislada, String>,
    emitir: &(dyn Fn(&str) + Send + Sync),
) -> Result<SalidaAislada, String> {
    let (privada, _perfil) = preparar(sol, agente, llave)?;
    let limpiar = |s: &str| s.replace(llave, "[redactado]");
    invocar(&privada, &|linea| emitir(&limpiar(linea))).map(|mut salida| {
        salida.stdout = limpiar(&salida.stdout);
        salida.stderr = limpiar(&salida.stderr);
        salida
    }).map_err(|e| limpiar(&e))
}

#[derive(Default)]
pub struct Informe {
    pub costo: Option<crate::api_costos::CostoApi>,
    pub rtk_tokens_ahorrados: Option<u64>,
    pub detener: Option<&'static str>,
}

pub struct Registro<'a> {
    pub datos: &'a std::path::Path,
    pub proyecto: &'a str,
    pub informe: &'a mut Informe,
}

pub fn ejecutar(
    sol: &SolicitudAislada,
    agente: &str,
    registro: Option<Registro<'_>>,
    invocar: impl Fn(&SolicitudAislada, &(dyn Fn(&str) + Send + Sync)) -> Result<SalidaAislada, String>,
    emitir: &(dyn Fn(&str) + Send + Sync),
) -> Result<SalidaAislada, String> {
    ejecutar_con_modo(sol, agente, registro, invocar, emitir, Autenticacion::ConRespaldo)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Autenticacion {
    ConRespaldo,
    SinRespaldo,
    Suscripcion,
    Api,
}

pub(crate) fn ejecutar_con_modo(
    sol: &SolicitudAislada,
    agente: &str,
    registro: Option<Registro<'_>>,
    invocar: impl Fn(&SolicitudAislada, &(dyn Fn(&str) + Send + Sync)) -> Result<SalidaAislada, String>,
    emitir: &(dyn Fn(&str) + Send + Sync),
    modo: Autenticacion,
) -> Result<SalidaAislada, String> {
    let cuota_conocida = sol.env.iter().any(|(k, _)| k == CUOTA_CONOCIDA);
    if modo == Autenticacion::Suscripcion {
        if cuota_conocida {
            return Err(format!("CEREBRO_CUPOS_ESPERA: {agente} sin cuota en la cuenta de la sesión anterior"));
        }
        return invocar(sol, emitir);
    }
    let respaldo = cuota_conocida || modo == Autenticacion::Api;
    let credencial = LEER.get().map(|leer| leer(agente)).transpose()?.flatten();
    let Some(credencial) = credencial else {
        if respaldo { return Err("La API key dejó de estar disponible. Revisa Ajustes.".into()); }
        if agente == "gemini" { return Err("Configura una API key de Google en Ajustes para usar Gemini CLI".into()); }
        return invocar(sol, emitir);
    };
    if credencial.automatica && !respaldo {
        let salida = invocar(sol, emitir)?;
        let terminal = crate::proveedor_real::evento_terminal::analizar(agente, &salida);
        if modo != Autenticacion::ConRespaldo || !terminal.es_cuota()
            || (sol.escritura_rw.contains(&sol.cwd) && !no_inicio_edicion(agente, &salida.stdout))
        {
            return Ok(salida);
        }
    }
    let Some(registro) = registro else {
        return invocar_con_llave(sol, agente, &credencial.llave, &invocar, emitir);
    };
    let cuenta = crate::api_costos::Cuenta::abrir(registro.datos, registro.proyecto)?;
    let resultado = invocar_con_llave(sol, agente, &credencial.llave, &invocar, emitir);
    let salida = resultado.as_ref().map_or("", |s| s.stdout.as_str());
    let modelo = crate::provider_usage::modelo_reportado(agente, salida).or_else(|| sol.args.windows(2)
        .take_while(|par| par[0] != "-p" || agente == "codex")
        .find(|par| matches!(par[0].as_str(), "--model" | "-m")).map(|par| par[1].clone()));
    let uso = crate::provider_usage::parsear_uso_proveedor(agente, salida);
    let costo = cuenta.calcular(modelo.as_deref(), uso.as_ref());
    registro.informe.detener = cuenta.registrar(&costo)?;
    registro.informe.costo = Some(costo);
    resultado
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reintenta_una_implementacion_solo_si_la_salida_descarta_herramientas() {
        let inicio = r#"{"type":"thread.started"}"#;
        let fallo = r#"{"type":"turn.failed","error":{"message":"quota exhausted"}}"#;
        assert!(no_inicio_edicion("codex", &format!("{inicio}\n{fallo}")));
        assert!(!no_inicio_edicion("codex", &format!("{inicio}\n{{\"type\":\"item.completed\"}}\n{fallo}")));
        assert!(!no_inicio_edicion("claude", r#"{"type":"result","is_error":true,"num_turns":1}"#));
        assert!(no_inicio_edicion("claude", r#"{"type":"result","is_error":true,"num_turns":0}"#));
        assert!(no_inicio_edicion(
            "claude",
            "{\n  \"type\": \"result\",\n  \"is_error\": true,\n  \"num_turns\": 0,\n  \"result\": \"quota exceeded\"\n}\n",
        ));
    }

    #[test]
    fn respaldo_detecta_cuota_multilinea_con_codigo_cero() {
        let salida = SalidaAislada {
            exit_code: 0,
            stdout: "{\n  \"type\": \"result\",\n  \"is_error\": true,\n  \"num_turns\": 0,\n  \"result\": \"You've hit your limit\"\n}\n".into(),
            stderr: String::new(),
        };
        assert!(crate::proveedor_real::evento_terminal::analizar("claude", &salida).es_cuota());
        assert!(no_inicio_edicion("claude", &salida.stdout));
    }

    #[test]
    fn chat_nuevo_no_cambia_la_cuenta_de_suscripcion_al_agotar_cuota() {
        let mut sol = crate::agents::construir_solicitud_codex(&crate::agents::ConfigAgentes {
            claude_bin: "claude".into(), codex_bin: "codex".into(), agy_bin: "agy".into(),
            home_dir: "/tmp/demo".into(), codex_home: "/tmp/demo/cuenta".into(),
            claude_config_dir: "/tmp/demo".into(), agy_home: "/tmp/demo".into(),
            worktree: "/tmp/demo".into(), permitir_llavero_agy: false,
        }, "continúa").unwrap();
        let ejecutar = |sol: &SolicitudAislada, _: &(dyn Fn(&str) + Send + Sync)| {
            assert!(sol.env.iter().any(|(var, valor)| var == "CODEX_HOME" && valor == "/tmp/demo/cuenta"));
            Ok(SalidaAislada { exit_code: 1, stdout: String::new(), stderr: "usage limit".into() })
        };
        let salida = ejecutar_con_modo(&sol, "codex", None, ejecutar, &|_| {}, Autenticacion::Suscripcion).unwrap();
        assert_eq!(salida.stderr, "usage limit");
        sol.env.push((CUOTA_CONOCIDA.into(), "1".into()));
        let error = ejecutar_con_modo(&sol, "codex", None, |_, _| panic!("cuota agotada"), &|_| {},
            Autenticacion::Suscripcion).unwrap_err();
        assert!(error.starts_with("CEREBRO_CUPOS_ESPERA:"));
    }

    #[test]
    fn llave_solo_en_entorno_privado_y_salida_redactada() {
        let mut sol = SolicitudAislada {
            limpiar_descendientes: false,
            programa: "codex".into(), args: vec!["exec".into()], cwd: PathBuf::from("/tmp/demo"),
            lectura_rx: vec![], escritura_rw: vec![], denegadas: vec![], permitir_red: true,
            modo: crate::isolation::ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
            env: vec![], timeout_ms: None, silence_timeout_ms: None,
        };
        sol.env.push(("CODEX_HOME".into(), "/tmp/cuenta".into()));
        sol.escritura_rw.push("/tmp/cuenta".into());
        let llave = "secreto-de-prueba";
        let salida = invocar_con_llave(&sol, "codex", llave, &|privada, emitir| {
            assert!(privada.env.contains(&("OPENAI_API_KEY".into(), llave.into())));
            assert!(privada.args.iter().all(|a| !a.contains(llave)));
            assert!(!format!("{privada:?}").contains(llave));
            assert!(!privada.escritura_rw.contains(&PathBuf::from("/tmp/cuenta")));
            emitir(llave);
            Ok(SalidaAislada { exit_code: 0, stdout: llave.into(), stderr: llave.into() })
        }, &|linea| assert!(!linea.contains(llave))).unwrap();
        assert!(!serde_json::json!({"stdout": salida.stdout, "stderr": salida.stderr}).to_string().contains(llave));
    }
}
