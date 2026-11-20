use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    sync::Mutex,
    time::{Duration, Instant},
};
use thiserror::Error;

pub use crate::config::DEFAULT_CASTOR_URL;
pub const ENGINE_CHECKPOINT: &str = "4ca7ce3edb7130b6742b5a74a6c350b0427646c1";
pub const ALLOWED_TEST_COMMANDS: &[&str] = &[
    "npm test (node --test)",
    "node --test --experimental-test-isolation=none",
];
pub const ALLOWED_SCOPE_ROOTS: &[&str] = &["src/", "tests/", "workflows/", "docs/"];
pub const ALLOWED_IMPLEMENTERS: &[&str] = &["codex", "antigravity"];

#[derive(Debug, Error, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(tag = "codigo", content = "mensaje")]
pub enum BackendError {
    #[error("Misión no encontrada: {0}")]
    MisionNoEncontrada(String),
    #[error("Proyecto no encontrado: {0}")]
    ProyectoNoEncontrado(String),
    #[error("Manifiesto S0 inválido: {0}")]
    ManifiestoInvalido(String),
    #[error("La misión no está activa: {0}")]
    MisionNoActiva(String),
    #[error("Error interno de estado: {0}")]
    EstadoInterno(String),
    #[error("Configuración inválida: {0}")]
    ConfiguracionInvalida(String),
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConfiguracionUsuario {
    pub castor_url: String,
    pub origen_castor: String,
    #[serde(default)]
    pub castor_token_configurado: bool,
    #[serde(default)]
    pub origen_castor_token: String,
    pub ollama_url: Option<String>,
    pub origen: String,
    pub archivo_ruta: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ResultadoPruebaConexion {
    pub disponible: bool,
    pub url: String,
    pub latencia_ms: Option<f64>,
    pub error: Option<String>,
    pub version: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EstadoServicios {
    pub motor: EstadoMotor,
    pub castor: EstadoCastor,
    pub pc: EstadoPc,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EstadoMotor {
    pub estado: String,
    pub modo: String,
    pub version: String,
    pub checkpoint: String,
    pub invocaciones_proveedor: u32,
    pub puente_castor: bool,
    pub agentes_configurados: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EstadoCastor {
    pub estado: String,
    pub url: String,
    pub version: Option<String>,
    pub casos: Option<u64>,
    pub vectores: Option<u64>,
    pub cobertura: Option<String>,
    pub modelo: Option<String>,
    pub latencia_ms: Option<u64>,
    pub detalle: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EstadoPc {
    pub accesible: bool,
    pub ollama: EstadoServicioPc,
    pub reranker: EstadoServicioPc,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct EstadoServicioPc {
    pub disponible: bool,
    pub url: Option<String>,
    pub modelo: Option<String>,
    pub modelo_descargado: Option<bool>,
    pub latencia_ms: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenProyecto {
    pub id: String,
    pub nombre: String,
    pub ruta_repo: String,
    pub rama: String,
    pub base_commit: String,
    pub estado: String,
    pub comando_pruebas: String,
    pub total_misiones: usize,
    pub ultima_mision_estado: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenMision {
    pub id: String,
    pub proyecto_id: String,
    pub proyecto_nombre: String,
    pub modo: String,
    pub estado: String,
    pub veredicto: String,
    pub motivo_veredicto: Option<String>,
    pub objetivo: String,
    pub iniciado_en: String,
    pub finalizado_en: Option<String>,
    pub duracion_ms: Option<u64>,
    pub supervisor: String,
    pub implementadores: Vec<String>,
    pub auditor: String,
    pub invocaciones_proveedor: u32,
    pub presupuesto_invocaciones: u32,
    pub ciclos_completados: u32,
    pub castor_consultado: bool,
    pub candidato_sha: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DetalleMision {
    pub resumen: ResumenMision,
    pub base_commit: String,
    pub ruta_repo: String,
    pub comando_pruebas: String,
    pub manifest_sha256: String,
    pub objective_sha256: String,
    pub asignaciones: Vec<AsignacionS0>,
    pub notas_integracion: Option<String>,
    pub archivos_modificados: Vec<String>,
    pub violaciones_alcance: Vec<String>,
    pub ciclos: Vec<CicloMision>,
    pub veredicto: VeredictoMision,
    pub recibos: Vec<ReciboInvocacion>,
    pub castor: InfoCastorMision,
    pub eventos: Vec<EventoMision>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AsignacionS0 {
    pub id: String,
    pub agent: String,
    pub write_scope: Vec<String>,
    pub instructions: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PresupuestoS0 {
    pub max_provider_invocations: u32,
    pub max_repairs: u32,
    pub timeout_per_invocation_ms: u64,
    pub presupuesto_calculado: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CicloMision {
    pub ciclo: u32,
    pub candidato: CandidatoCiclo,
    pub pruebas: ResultadoPruebasCiclo,
    pub auditoria: Option<AuditoriaCiclo>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CandidatoCiclo {
    pub candidate_sha: String,
    pub base_sha: String,
    pub branch: String,
    pub manifest_sha256: String,
    pub diff_sha256: String,
    pub inmutable: bool,
    pub alcance_limpio: bool,
    pub violaciones_alcance: Vec<String>,
    pub archivos: Vec<ArchivoCandidato>,
    pub diff_extracto: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivoCandidato {
    pub path: String,
    pub sha256: String,
    pub agent: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoPruebasCiclo {
    pub comando: String,
    pub contrato: String,
    pub exit_code: i32,
    pub total: u32,
    pub aprobadas: u32,
    pub falladas: u32,
    pub duracion_ms: u64,
    pub terminacion_confirmada: bool,
    pub procesos_huerfanos: bool,
    pub cola_salida: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuditoriaCiclo {
    pub veredicto: String,
    pub hallazgos: Vec<HallazgoAuditoria>,
    pub motivo_motor: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct HallazgoAuditoria {
    pub file: String,
    pub problem: String,
    pub fix: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct VeredictoMision {
    pub estado: String,
    pub verificado: bool,
    pub motivo: String,
    pub explicacion: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReciboInvocacion {
    pub id: String,
    pub proveedor: String,
    pub agente: String,
    pub rol: String,
    pub fase: String,
    pub ejecutable: String,
    pub ejecutable_sha256: String,
    pub prompt_sha256: String,
    pub sandbox_profile_sha256: Option<String>,
    pub iniciado_en: String,
    pub finalizado_en: String,
    pub duracion_ms: u64,
    pub exit_code: i32,
    pub senal: Option<String>,
    pub terminacion: String,
    pub hijos_sueltos: bool,
    pub stdout_bytes: u64,
    pub stdout_sha256: String,
    pub cola_salida: String,
    pub tokens: UsoTokens,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UsoTokens {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cache_read_tokens: u64,
    pub cache_write_tokens: u64,
    pub thinking_tokens: u64,
    pub total_tokens: u64,
    pub costo_usd: Option<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct InfoCastorMision {
    pub habilitado: bool,
    pub consultado: bool,
    pub consultas: Vec<ConsultaCastor>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ConsultaCastor {
    pub ciclo: u32,
    pub consultado: bool,
    pub motivo: String,
    pub consulta: Option<String>,
    pub codigos_error: Vec<String>,
    pub frases_herramienta: Vec<String>,
    pub fuente_puntaje: Option<String>,
    pub umbral: f64,
    pub latencia_total_ms: u64,
    pub agregado_al_prompt: bool,
    pub casos_evaluados: Vec<CasoCastorEvaluado>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CasoCastorEvaluado {
    pub id: u64,
    pub tool: String,
    pub error_code: String,
    pub mensaje: String,
    pub solucion: String,
    pub puntaje: f64,
    pub aceptado: bool,
    pub motivo_rechazo: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventoMision {
    pub id: u64,
    pub tipo: String,
    pub en: String,
    pub fase: Option<String>,
    pub agente: Option<String>,
    pub rol: Option<String>,
    pub ciclo: Option<u32>,
    pub resumen: String,
    pub detalle: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenManifiestoS0 {
    pub proyecto_id: String,
    pub repo: String,
    pub base_commit: String,
    pub comando_pruebas: String,
    pub objetivo: String,
    pub implementadores: Vec<String>,
    pub asignaciones: Vec<AsignacionS0>,
    pub presupuesto: PresupuestoS0,
    pub manifest_sha256: String,
    pub objective_sha256: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoValidacionManifiesto {
    pub valido: bool,
    pub errores: Vec<String>,
    pub resumen: Option<ResumenManifiestoS0>,
}

pub trait FiberBackend: Send + Sync {
    fn ejecutor_objetivos_habilitado(&self) -> bool {
        false
    }

    fn concurrencia_objetivos(&self) -> usize {
        1
    }

    fn preflight_objetivo(&self, _manifiesto: &Value, _agente: &str) -> Result<bool, BackendError> {
        Ok(true)
    }

    fn despachar_objetivo(&self, _id: &str, _manifiesto: &Value, _traspaso: Option<crate::objetivos::Traspaso>) -> Result<(), BackendError> {
        Err(BackendError::ConfiguracionInvalida("Despacho persistente no disponible".into()))
    }

    fn resultado_objetivo(
        &self,
        _id: &str,
        _manifiesto: &Value,
        _recuperar: bool,
    ) -> Result<Option<DetalleMision>, BackendError> {
        Ok(None)
    }

    fn verificar_base_integrada(&self, _proyecto: &str, _base: &str, _candidatos: &[String])
        -> Result<(), BackendError>
    {
        Err(BackendError::ConfiguracionInvalida("Verificación de integración no disponible".into()))
    }

    fn ordenar_memoria(&self, _consulta: &str, _documentos: &[String]) -> Result<Vec<usize>, BackendError> {
        Err(BackendError::EstadoInterno("Motor semántico no disponible".into()))
    }

    fn agrupar_alcance(&self, _consulta: &str, _archivos: &[String]) -> Result<Vec<usize>, BackendError> {
        Err(BackendError::EstadoInterno("Motor semántico no disponible".into()))
    }

    fn preparar_reversion(&self, _proyecto: &str, _base: &str, _candidato: &str, _mision: &str)
        -> Result<crate::objetivos::CandidatoReversion, BackendError>
    {
        Err(BackendError::ConfiguracionInvalida("Preparación de reversión no disponible".into()))
    }

    fn verificar_solucion_vigente(&self, _proyecto: &str, _base: &str, _candidato: &str)
        -> Result<(), BackendError>
    {
        Err(BackendError::ConfiguracionInvalida("Verificación de vigencia no disponible".into()))
    }

    fn objetivos(&self, _accion: &str, _datos: Value) -> Result<Value, BackendError> {
        Err(BackendError::ConfiguracionInvalida("Objetivos persistentes no disponibles en este backend".into()))
    }

    fn estado_servicios(&self) -> Result<EstadoServicios, BackendError>;
    fn listar_proyectos(&self) -> Result<Vec<ResumenProyecto>, BackendError>;
    fn listar_misiones(
        &self,
        proyecto_id: Option<&str>,
    ) -> Result<Vec<ResumenMision>, BackendError>;
    fn detalle_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError>;
    fn validar_manifiesto(
        &self,
        manifiesto_json: &str,
    ) -> Result<ResultadoValidacionManifiesto, BackendError>;
    fn crear_mision(&self, manifiesto_json: &str) -> Result<DetalleMision, BackendError>;
    /// Crea un repo desechable de ejemplo (app de tickets y citas) y devuelve un manifiesto S0 listo.
    fn crear_proyecto_tickets(&self) -> Result<String, BackendError> {
        Err(BackendError::EstadoInterno(
            "Este backend no puede crear proyectos de ejemplo.".into(),
        ))
    }
    fn cancelar_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError>;
    fn configurar_puente_castor(&self, activo: bool) -> Result<EstadoServicios, BackendError>;
    fn obtener_configuracion(&self) -> Result<ConfiguracionUsuario, BackendError> {
        Ok(ConfiguracionUsuario {
            castor_url: DEFAULT_CASTOR_URL.into(),
            origen_castor: "por_defecto".into(),
            castor_token_configurado: false,
            origen_castor_token: "por_defecto".into(),
            ollama_url: None,
            origen: "por_defecto".into(),
            archivo_ruta: None,
        })
    }
    fn guardar_configuracion_ollama(
        &self,
        _url: &str,
    ) -> Result<ConfiguracionUsuario, BackendError> {
        Ok(ConfiguracionUsuario {
            castor_url: DEFAULT_CASTOR_URL.into(),
            origen_castor: "por_defecto".into(),
            castor_token_configurado: false,
            origen_castor_token: "por_defecto".into(),
            ollama_url: None,
            origen: "archivo".into(),
            archivo_ruta: None,
        })
    }
    fn probar_conexion_ollama(&self, url: &str) -> Result<ResultadoPruebaConexion, BackendError> {
        Ok(ResultadoPruebaConexion {
            disponible: false,
            url: url.to_string(),
            latencia_ms: None,
            error: Some("No implementado".into()),
            version: None,
        })
    }
    fn guardar_configuracion_castor(
        &self,
        _url: &str,
    ) -> Result<ConfiguracionUsuario, BackendError> {
        self.obtener_configuracion()
    }
    fn guardar_token_castor(&self, _token: &str) -> Result<ConfiguracionUsuario, BackendError> {
        self.obtener_configuracion()
    }
    fn probar_token_castor(
        &self,
        url: &str,
        token: &str,
    ) -> Result<ResultadoPruebaConexion, BackendError> {
        let url =
            crate::config::validar_url_ollama(url).map_err(BackendError::ConfiguracionInvalida)?;
        let mut request = reqwest::blocking::Client::new().post(format!("{url}/search"));
        if !token.is_empty() {
            request = request.bearer_auth(token);
        }
        let response = request
            .json(&serde_json::json!({"texto":"conexion", "k":1}))
            .send();
        let (disponible, error) = match response {
            Ok(r) if r.status().is_success() => (true, None),
            Ok(r) if r.status().as_u16() == 401 => (
                false,
                Some("Castor pide cuenta: ponga su token en Avanzado".into()),
            ),
            Ok(r) if r.status().as_u16() == 403 => (false, Some("Su cuenta fue revocada".into())),
            Ok(r) => (false, Some(format!("Castor devolvió HTTP {}", r.status()))),
            Err(_) => (false, Some("Castor no responde".into())),
        };
        Ok(ResultadoPruebaConexion {
            disponible,
            url,
            latencia_ms: None,
            error,
            version: None,
        })
    }
    fn probar_conexion_castor(&self, url: &str) -> Result<ResultadoPruebaConexion, BackendError> {
        let estado = consultar_salud_castor(url, Duration::from_millis(750)).0;
        Ok(ResultadoPruebaConexion {
            disponible: estado.estado != "caido",
            url: estado.url,
            latencia_ms: estado.latencia_ms.map(|v| v as f64),
            error: if estado.estado == "caido" {
                Some(estado.detalle)
            } else {
                None
            },
            version: estado.version,
        })
    }
    fn set_event_sink(&self, _sink: std::sync::Arc<dyn Fn(EventoMision) + Send + Sync>) {}
}

pub fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn presupuesto_invocaciones(num_implementadores: u32, max_repairs: u32) -> u32 {
    1 + num_implementadores + 1 + max_repairs * (num_implementadores + 1)
}

pub fn ruta_alcance_valida(path: &str) -> bool {
    if path.is_empty() || path.len() > 200 || path.ends_with('/') {
        return false;
    }
    if !ALLOWED_SCOPE_ROOTS
        .iter()
        .any(|root| path.starts_with(root))
    {
        return false;
    }
    if path.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '*' | '?' | '[' | ']' | '{' | '}' | '\\' | '"' | '\'' | '`' | '$'
            )
    }) {
        return false;
    }
    path.split('/')
        .all(|part| !part.is_empty() && part != "." && part != ".." && !part.starts_with('.'))
}

fn id_asignacion_valido(id: &str) -> bool {
    let len = id.len();
    if !(2..=41).contains(&len) {
        return false;
    }
    let mut chars = id.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return false;
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn es_sha_git_40(s: &str) -> bool {
    s.len() == 40
        && s.chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

pub fn validar_manifiesto_s0(manifiesto_json: &str) -> ResultadoValidacionManifiesto {
    let trimmed = manifiesto_json.trim();
    if trimmed.is_empty() {
        return ResultadoValidacionManifiesto {
            valido: false,
            errores: vec!["El manifiesto está vacío.".into()],
            resumen: None,
        };
    }

    let parsed: Value = match serde_json::from_str(trimmed) {
        Ok(v) => v,
        Err(err) => {
            return ResultadoValidacionManifiesto {
                valido: false,
                errores: vec![format!("JSON inválido: {err}")],
                resumen: None,
            }
        }
    };

    let Some(obj) = parsed.as_object() else {
        return ResultadoValidacionManifiesto {
            valido: false,
            errores: vec!["El manifiesto debe ser un objeto JSON en la raíz.".into()],
            resumen: None,
        };
    };

    let mut errores = Vec::new();

    if let Some(schema) = obj.get("schema").and_then(Value::as_str) {
        if schema != "orchestor.e2e-manifest/v1" {
            errores.push(format!(
                "Esquema no reconocido: '{schema}' (se esperaba 'orchestor.e2e-manifest/v1')."
            ));
        }
    }

    // 1. project
    let mut proyecto_id = String::new();
    let mut repo = String::new();
    let mut base_commit = String::new();
    let mut comando_pruebas = String::from("npm test (node --test)");

    match obj.get("project").and_then(Value::as_object) {
        None => errores.push("Falta el objeto obligatorio 'project'.".into()),
        Some(proj) => {
            match proj.get("id").and_then(Value::as_str) {
                Some(id) if !id.trim().is_empty() => proyecto_id = id.trim().to_string(),
                _ => errores.push("Falta 'project.id' (cadena no vacía).".into()),
            }
            match proj.get("repo").and_then(Value::as_str) {
                Some(r) if !r.trim().is_empty() => repo = r.trim().to_string(),
                _ => errores.push("Falta 'project.repo' (ruta del repositorio).".into()),
            }
            match proj.get("base_commit").and_then(Value::as_str) {
                Some(sha) if es_sha_git_40(sha.trim()) => base_commit = sha.trim().to_string(),
                Some(_) => errores.push(
                    "'project.base_commit' debe ser un hash SHA-1 hexadecimal de 40 caracteres en minúsculas."
                        .into(),
                ),
                None => errores.push("Falta 'project.base_commit'.".into()),
            }
            if let Some(cmd_val) = proj.get("test_command") {
                match cmd_val.as_str() {
                    Some(cmd) if ALLOWED_TEST_COMMANDS.contains(&cmd) => {
                        comando_pruebas = cmd.to_string();
                    }
                    Some(cmd) => errores.push(format!(
                        "'project.test_command' no está en la lista cerrada: '{cmd}'."
                    )),
                    None => errores.push("'project.test_command' debe ser una cadena.".into()),
                }
            }
        }
    }

    // 2. objective
    let mut objetivo = String::new();
    match obj.get("objective").and_then(Value::as_str) {
        None => errores.push("Falta la clave obligatoria 'objective'.".into()),
        Some(raw_obj) => {
            let clean = raw_obj.trim();
            let char_count = clean.chars().count();
            if !(12..=1200).contains(&char_count) {
                errores.push(format!(
                    "'objective' debe tener entre 12 y 1200 caracteres (tiene {char_count})."
                ));
            }
            if clean
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                errores.push("'objective' contiene caracteres de control no permitidos.".into());
            }
            objetivo = clean.to_string();
        }
    }

    // 3. assignments (o authorized_files con un único implementador)
    let mut asignaciones = Vec::new();
    let mut implementadores = Vec::new();

    let raw_assignments: Option<Vec<Value>> = if let Some(arr) = obj.get("assignments") {
        if let Some(list) = arr.as_array() {
            Some(list.clone())
        } else {
            errores.push("'assignments' debe ser una lista de asignaciones.".into());
            None
        }
    } else if let (Some(impls), Some(auth_files)) = (
        obj.get("implementers").and_then(Value::as_array),
        obj.get("authorized_files").and_then(Value::as_array),
    ) {
        if impls.len() == 1 {
            if let Some(agent_str) = impls[0].as_str() {
                Some(vec![serde_json::json!({
                    "id": format!("{agent_str}-implementation"),
                    "agent": agent_str,
                    "write_scope": auth_files,
                })])
            } else {
                errores.push("Falta la clave obligatoria 'assignments'.".into());
                None
            }
        } else {
            errores.push(
                "Falta 'assignments' (obligatorio cuando hay más de un implementador).".into(),
            );
            None
        }
    } else {
        errores.push("Falta la lista obligatoria 'assignments' de S0.".into());
        None
    };

    if let Some(list) = raw_assignments {
        if list.is_empty() || list.len() > ALLOWED_IMPLEMENTERS.len() {
            errores.push(format!(
                "'assignments' debe tener entre 1 y {} asignaciones.",
                ALLOWED_IMPLEMENTERS.len()
            ));
        }
        let mut seen_ids = HashSet::new();
        let mut seen_agents = HashSet::new();
        let mut seen_files = HashSet::new();

        for (idx, item) in list.iter().enumerate() {
            let Some(entry) = item.as_object() else {
                errores.push(format!("assignments[{idx}] debe ser un objeto."));
                continue;
            };

            let id = match entry.get("id").and_then(Value::as_str) {
                Some(v) if id_asignacion_valido(v) => {
                    if !seen_ids.insert(v.to_string()) {
                        errores.push(format!("assignments[{idx}].id duplicado: '{v}'."));
                    }
                    v.to_string()
                }
                _ => {
                    errores.push(format!(
                        "assignments[{idx}].id inválido (use minúsculas, dígitos y guiones)."
                    ));
                    String::new()
                }
            };

            let agent = match entry.get("agent").and_then(Value::as_str) {
                Some(v) if ALLOWED_IMPLEMENTERS.contains(&v) => {
                    if !seen_agents.insert(v.to_string()) {
                        errores.push(format!(
                            "assignments[{idx}].agent duplicado: '{v}' (una asignación por implementador)."
                        ));
                    } else {
                        implementadores.push(v.to_string());
                    }
                    v.to_string()
                }
                Some(v) => {
                    errores.push(format!(
                        "assignments[{idx}].agent no permitido: '{v}' (permitidos: codex, antigravity)."
                    ));
                    String::new()
                }
                None => {
                    errores.push(format!("Falta assignments[{idx}].agent."));
                    String::new()
                }
            };

            let mut files = Vec::new();
            match entry.get("write_scope").and_then(Value::as_array) {
                None => errores.push(format!(
                    "Falta assignments[{idx}].write_scope (lista de archivos exactos)."
                )),
                Some(scope_arr) => {
                    if scope_arr.is_empty() || scope_arr.len() > 12 {
                        errores.push(format!(
                            "assignments[{idx}].write_scope debe contener entre 1 y 12 archivos."
                        ));
                    }
                    for (f_idx, f_val) in scope_arr.iter().enumerate() {
                        match f_val.as_str() {
                            Some(path) if ruta_alcance_valida(path) => {
                                if !seen_files.insert(path.to_string()) {
                                    errores.push(format!(
                                        "Archivo solapado entre asignaciones en assignments[{idx}].write_scope[{f_idx}]: '{path}'."
                                    ));
                                }
                                files.push(path.to_string());
                            }
                            Some(path) => errores.push(format!(
                                "Ruta no permitida en assignments[{idx}].write_scope[{f_idx}]: '{path}' (raíces permitidas: src/, tests/, workflows/, docs/; sin comodines)."
                            )),
                            None => errores.push(format!(
                                "assignments[{idx}].write_scope[{f_idx}] debe ser una cadena."
                            )),
                        }
                    }
                }
            }

            asignaciones.push(AsignacionS0 {
                id,
                agent,
                write_scope: files,
                instructions: None,
            });
        }
    }

    // 4. budget
    let mut presupuesto = PresupuestoS0 {
        max_provider_invocations: 0,
        max_repairs: 0,
        timeout_per_invocation_ms: 0,
        presupuesto_calculado: 0,
    };

    match obj.get("budget").and_then(Value::as_object) {
        None => errores.push("Falta el objeto obligatorio 'budget'.".into()),
        Some(b) => {
            let max_repairs = match b.get("max_repairs").and_then(Value::as_u64) {
                Some(r) if r <= 2 => r as u32,
                Some(r) => {
                    errores.push(format!(
                        "'budget.max_repairs' debe estar entre 0 y 2 (recibido: {r})."
                    ));
                    2
                }
                None => {
                    errores.push("Falta 'budget.max_repairs' (entero de 0 a 2).".into());
                    0
                }
            };

            let timeout_ms = match b.get("timeout_per_invocation_ms").and_then(Value::as_u64) {
                Some(t) if (60_000..=3_600_000).contains(&t) => t,
                Some(t) => {
                    errores.push(format!(
                        "'budget.timeout_per_invocation_ms' debe estar entre 60000 y 3600000 ms (recibido: {t})."
                    ));
                    t
                }
                None => {
                    errores.push("Falta 'budget.timeout_per_invocation_ms'.".into());
                    0
                }
            };

            let n_impl = asignaciones.len().max(1) as u32;
            let min_inv = presupuesto_invocaciones(n_impl, 0);
            let max_inv = presupuesto_invocaciones(n_impl, max_repairs);

            let max_provider_invocations = match b
                .get("max_provider_invocations")
                .and_then(Value::as_u64)
            {
                Some(inv) if (min_inv as u64..=max_inv as u64).contains(&inv) => inv as u32,
                Some(inv) => {
                    errores.push(format!(
                        "'budget.max_provider_invocations' ({inv}) fuera del rango permitido [{min_inv}..={max_inv}] para {n_impl} implementador(es) y {max_repairs} reparaciones."
                    ));
                    inv as u32
                }
                None => {
                    errores.push("Falta 'budget.max_provider_invocations'.".into());
                    0
                }
            };

            presupuesto = PresupuestoS0 {
                max_provider_invocations,
                max_repairs,
                timeout_per_invocation_ms: timeout_ms,
                presupuesto_calculado: max_inv,
            };
        }
    }

    if !errores.is_empty() {
        return ResultadoValidacionManifiesto {
            valido: false,
            errores,
            resumen: None,
        };
    }

    let manifest_sha256 = sha256_hex(trimmed);
    let objective_sha256 = sha256_hex(&objetivo);

    ResultadoValidacionManifiesto {
        valido: true,
        errores: Vec::new(),
        resumen: Some(ResumenManifiestoS0 {
            proyecto_id,
            repo,
            base_commit,
            comando_pruebas,
            objetivo,
            implementadores,
            asignaciones,
            presupuesto,
            manifest_sha256,
            objective_sha256,
        }),
    }
}

/// Verifica la salud de una instancia remota de Ollama (p. ej. en la PC vía Tailscale).
pub fn verificar_salud_ollama_remoto(ollama_url: &str, timeout: Duration) -> (bool, Option<f64>) {
    let url = ollama_url.trim_end_matches('/');
    let target = format!("{url}/api/version");
    let start = Instant::now();
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(timeout)
        .timeout(timeout)
        .build();
    if let Ok(c) = client {
        if let Ok(resp) = c.get(&target).send() {
            if resp.status().is_success() {
                let lat = start.elapsed().as_secs_f64() * 1000.0;
                return (true, Some((lat * 10.0).round() / 10.0));
            }
        }
    }
    (false, None)
}

/// Consulta `GET /health` de Castor con un timeout corto sin lanzar ni detener el servicio.
pub fn consultar_salud_castor(
    castor_base_url: &str,
    timeout: Duration,
) -> (EstadoCastor, EstadoPc) {
    let url = castor_base_url.trim_end_matches('/').to_string();
    let started = Instant::now();

    let pc_caida = || EstadoPc {
        accesible: false,
        ollama: EstadoServicioPc {
            disponible: false,
            url: None,
            modelo: None,
            modelo_descargado: None,
            latencia_ms: None,
        },
        reranker: EstadoServicioPc {
            disponible: false,
            url: None,
            modelo: None,
            modelo_descargado: None,
            latencia_ms: None,
        },
    };

    let Some(rest) = url.strip_prefix("http://") else {
        return (
            EstadoCastor {
                estado: "caido".into(),
                url,
                version: None,
                casos: None,
                vectores: None,
                cobertura: None,
                modelo: None,
                latencia_ms: None,
                detalle: "URL de Castor inválida (se requiere http://).".into(),
            },
            pc_caida(),
        );
    };

    let slash = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..slash];
    let prefix_path = if slash == rest.len() {
        ""
    } else {
        &rest[slash..]
    };
    let path = format!("{prefix_path}/health");

    let addr = match authority.to_socket_addrs().ok().and_then(|mut a| a.next()) {
        Some(a) => a,
        None => {
            return (
                EstadoCastor {
                    estado: "caido".into(),
                    url: url.clone(),
                    version: None,
                    casos: None,
                    vectores: None,
                    cobertura: None,
                    modelo: None,
                    latencia_ms: None,
                    detalle: "No se pudo resolver la dirección de Castor.".into(),
                },
                pc_caida(),
            )
        }
    };

    let mut stream = match TcpStream::connect_timeout(&addr, timeout) {
        Ok(s) => s,
        Err(_) => {
            return (
                EstadoCastor {
                    estado: "caido".into(),
                    url: url.clone(),
                    version: None,
                    casos: None,
                    vectores: None,
                    cobertura: None,
                    modelo: None,
                    latencia_ms: None,
                    detalle: format!(
                        "Castor no responde en {url} (servicio detenido o inaccesible)."
                    ),
                },
                pc_caida(),
            )
        }
    };

    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));

    if write!(
        stream,
        "GET {path} HTTP/1.0\r\nHost: {authority}\r\nConnection: close\r\n\r\n"
    )
    .is_err()
    {
        return (
            EstadoCastor {
                estado: "caido".into(),
                url,
                version: None,
                casos: None,
                vectores: None,
                cobertura: None,
                modelo: None,
                latencia_ms: None,
                detalle: "Error al enviar consulta /health a Castor.".into(),
            },
            pc_caida(),
        );
    }

    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    if reader.read_line(&mut status_line).is_err() {
        return (
            EstadoCastor {
                estado: "caido".into(),
                url,
                version: None,
                casos: None,
                vectores: None,
                cobertura: None,
                modelo: None,
                latencia_ms: None,
                detalle: "Castor cerró la conexión sin respuesta.".into(),
            },
            pc_caida(),
        );
    }

    let status_code = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(0);

    // Leer encabezados hasta línea vacía
    let mut content_length: Option<u64> = None;
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) => {
                if line == "\r\n" || line == "\n" {
                    break;
                }
                if let Some((k, v)) = line.split_once(':') {
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        content_length = v.trim().parse::<u64>().ok();
                    }
                }
            }
        }
    }

    let limit = content_length.unwrap_or(65_536).min(65_536);
    let mut body = String::new();
    let _ = reader.take(limit).read_to_string(&mut body);
    let elapsed_ms = started.elapsed().as_millis() as u64;

    if !(200..300).contains(&status_code) {
        return (
            EstadoCastor {
                estado: "caido".into(),
                url,
                version: None,
                casos: None,
                vectores: None,
                cobertura: None,
                modelo: None,
                latencia_ms: Some(elapsed_ms),
                detalle: format!("Castor devolvió HTTP {status_code}."),
            },
            pc_caida(),
        );
    }

    let Ok(json) = serde_json::from_str::<Value>(&body) else {
        return (
            EstadoCastor {
                estado: "degradado".into(),
                url,
                version: None,
                casos: None,
                vectores: None,
                cobertura: None,
                modelo: None,
                latencia_ms: Some(elapsed_ms),
                detalle: "Castor respondió HTTP 200 pero el cuerpo no es JSON válido.".into(),
            },
            pc_caida(),
        );
    };

    let raw_estado = json.get("estado").and_then(Value::as_str).unwrap_or("ok");
    let version = json
        .get("version")
        .and_then(Value::as_str)
        .map(String::from);

    let base_obj = json.get("base").and_then(Value::as_object);
    let casos = base_obj
        .and_then(|b| b.get("casos"))
        .and_then(Value::as_u64);
    let vectores = base_obj
        .and_then(|b| b.get("vectores"))
        .and_then(Value::as_u64);
    let cobertura = base_obj
        .and_then(|b| b.get("cobertura"))
        .and_then(Value::as_str)
        .map(String::from);
    let modelo = base_obj
        .and_then(|b| b.get("modelo"))
        .and_then(Value::as_str)
        .map(String::from);

    let ollama_obj = json.get("ollama").and_then(Value::as_object);
    let ollama_disp = ollama_obj
        .and_then(|o| o.get("disponible"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let ollama_url = ollama_obj
        .and_then(|o| o.get("url"))
        .and_then(Value::as_str)
        .map(String::from);
    let ollama_modelo_desc = ollama_obj
        .and_then(|o| o.get("modelo_descargado"))
        .and_then(Value::as_bool);
    let ollama_lat = ollama_obj
        .and_then(|o| o.get("latencia_ms"))
        .and_then(Value::as_f64);

    let reranker_obj = json.get("reranker").and_then(Value::as_object);
    let reranker_disp = reranker_obj
        .and_then(|r| r.get("disponible"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reranker_url = reranker_obj
        .and_then(|r| r.get("url"))
        .and_then(Value::as_str)
        .map(String::from);
    let reranker_lat = reranker_obj
        .and_then(|r| r.get("latencia_ms"))
        .and_then(Value::as_f64);

    let estado_castor = if raw_estado == "ok" && ollama_disp && reranker_disp {
        "ok"
    } else {
        "degradado"
    };

    let detalle = match (estado_castor, ollama_disp, reranker_disp) {
        ("ok", _, _) => format!(
            "Buscador operativo ({} casos, cobertura {}).",
            casos.unwrap_or(0),
            cobertura.as_deref().unwrap_or("n/a")
        ),
        (_, false, false) => {
            "Castor responde localmente, pero la PC (Ollama y reranker) está apagada o inaccesible."
                .into()
        }
        (_, false, true) => "Castor responde, pero Ollama no está disponible en la PC.".into(),
        (_, true, false) => "Castor responde, pero el reranker no está disponible en la PC.".into(),
        _ => format!("Castor en estado '{raw_estado}'."),
    };

    let castor = EstadoCastor {
        estado: estado_castor.into(),
        url,
        version,
        casos,
        vectores,
        cobertura,
        modelo: modelo.clone(),
        latencia_ms: Some(elapsed_ms),
        detalle,
    };

    let pc = EstadoPc {
        accesible: ollama_disp || reranker_disp,
        ollama: EstadoServicioPc {
            disponible: ollama_disp,
            url: ollama_url,
            modelo,
            modelo_descargado: ollama_modelo_desc,
            latencia_ms: ollama_lat,
        },
        reranker: EstadoServicioPc {
            disponible: reranker_disp,
            url: reranker_url,
            modelo: Some("bge-reranker-v2-m3".into()),
            modelo_descargado: Some(reranker_disp),
            latencia_ms: reranker_lat,
        },
    };

    (castor, pc)
}

struct EstadoMemoria {
    proyectos: Vec<ResumenProyecto>,
    misiones: Vec<DetalleMision>,
    puente_castor: bool,
    secuencia_misiones: u32,
    ollama_url: Option<String>,
}

pub struct MockFiberBackend {
    castor_url: String,
    timeout: Duration,
    estado: Mutex<EstadoMemoria>,
}

impl Default for MockFiberBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl MockFiberBackend {
    pub fn new() -> Self {
        Self::with_castor_url(DEFAULT_CASTOR_URL, Duration::from_millis(750))
    }

    pub fn with_castor_url(castor_url: &str, timeout: Duration) -> Self {
        let misiones = misiones_iniciales_prueba();
        let proyectos = proyectos_iniciales_prueba(&misiones);
        Self {
            castor_url: castor_url.to_string(),
            timeout,
            estado: Mutex::new(EstadoMemoria {
                proyectos,
                misiones,
                puente_castor: false,
                secuencia_misiones: 100,
                ollama_url: None,
            }),
        }
    }
}

impl FiberBackend for MockFiberBackend {
    fn estado_servicios(&self) -> Result<EstadoServicios, BackendError> {
        let guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        let invocaciones_proveedor: u32 = guard
            .misiones
            .iter()
            .map(|m| m.resumen.invocaciones_proveedor)
            .sum();
        let puente_castor = guard.puente_castor;
        let ollama_url = guard.ollama_url.clone();
        drop(guard);

        let (castor, mut pc) = consultar_salud_castor(&self.castor_url, self.timeout);
        if let Some(url) = ollama_url {
            pc.ollama.url = Some(url);
        }

        Ok(EstadoServicios {
            motor: EstadoMotor {
                estado: "ok".into(),
                modo: "prueba".into(),
                version: env!("CARGO_PKG_VERSION").into(),
                checkpoint: ENGINE_CHECKPOINT.into(),
                invocaciones_proveedor,
                puente_castor,
                agentes_configurados: vec![
                    "claude (Supervisor / Auditor)".into(),
                    "codex (Implementador)".into(),
                    "antigravity (Implementador)".into(),
                ],
            },
            castor,
            pc,
        })
    }

    fn listar_proyectos(&self) -> Result<Vec<ResumenProyecto>, BackendError> {
        let guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        Ok(guard.proyectos.clone())
    }

    fn listar_misiones(
        &self,
        proyecto_id: Option<&str>,
    ) -> Result<Vec<ResumenMision>, BackendError> {
        let guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        let filtro = proyecto_id.map(str::trim).filter(|s| !s.is_empty());
        let lista = guard
            .misiones
            .iter()
            .filter(|m| filtro.is_none_or(|pid| m.resumen.proyecto_id == pid))
            .map(|m| m.resumen.clone())
            .collect();
        Ok(lista)
    }

    fn detalle_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError> {
        let guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        let clean = mision_id.trim();
        guard
            .misiones
            .iter()
            .find(|m| m.resumen.id == clean)
            .cloned()
            .ok_or_else(|| BackendError::MisionNoEncontrada(clean.to_string()))
    }

    fn validar_manifiesto(
        &self,
        manifiesto_json: &str,
    ) -> Result<ResultadoValidacionManifiesto, BackendError> {
        Ok(validar_manifiesto_s0(manifiesto_json))
    }

    fn crear_mision(&self, manifiesto_json: &str) -> Result<DetalleMision, BackendError> {
        let validacion = validar_manifiesto_s0(manifiesto_json);
        let Some(s0) = validacion.resumen else {
            return Err(BackendError::ManifiestoInvalido(
                validacion.errores.join(" "),
            ));
        };

        let mut guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        guard.secuencia_misiones += 1;
        let seq = guard.secuencia_misiones;
        let run_id = format!(
            "a00000{seq:02}-fb40-4e00-9c00-{}",
            &s0.manifest_sha256[..12]
        );
        let timestamp = "2026-11-10T01:30:00.000Z".to_string();

        let proyecto_nombre = guard
            .proyectos
            .iter()
            .find(|p| p.id == s0.proyecto_id)
            .map(|p| p.nombre.clone())
            .unwrap_or_else(|| format!("Proyecto · {}", s0.proyecto_id));

        let archivos_modificados: Vec<String> = s0
            .asignaciones
            .iter()
            .flat_map(|a| a.write_scope.clone())
            .collect();

        let asignaciones_con_instrucciones: Vec<AsignacionS0> = s0
            .asignaciones
            .iter()
            .map(|a| AsignacionS0 {
                id: a.id.clone(),
                agent: a.agent.clone(),
                write_scope: a.write_scope.clone(),
                instructions: Some(format!(
                    "Implementar los cambios del contrato S0 exclusivamente en: {}.",
                    a.write_scope.join(", ")
                )),
            })
            .collect();

        let resumen = ResumenMision {
            id: run_id.clone(),
            proyecto_id: s0.proyecto_id.clone(),
            proyecto_nombre,
            modo: "mission".into(),
            estado: "RUNNING".into(),
            veredicto: "EN_CURSO".into(),
            motivo_veredicto: Some("PREFLIGHT_AND_PLANNING_COMPLETED".into()),
            objetivo: s0.objetivo.clone(),
            iniciado_en: timestamp.clone(),
            finalizado_en: None,
            duracion_ms: None,
            supervisor: "claude".into(),
            implementadores: s0.implementadores.clone(),
            auditor: "claude".into(),
            invocaciones_proveedor: 1,
            presupuesto_invocaciones: s0.presupuesto.max_provider_invocations,
            ciclos_completados: 0,
            castor_consultado: false,
            candidato_sha: None,
        };

        let nueva = DetalleMision {
            resumen,
            base_commit: s0.base_commit.clone(),
            ruta_repo: s0.repo.clone(),
            comando_pruebas: s0.comando_pruebas.clone(),
            manifest_sha256: s0.manifest_sha256.clone(),
            objective_sha256: s0.objective_sha256.clone(),
            asignaciones: asignaciones_con_instrucciones,
            notas_integracion: Some(
                "Misión creada en el backend de prueba tras validar el contrato S0.".into(),
            ),
            archivos_modificados,
            violaciones_alcance: Vec::new(),
            ciclos: Vec::new(),
            veredicto: VeredictoMision {
                estado: "EN_CURSO".into(),
                verificado: false,
                motivo: "MISSION_IN_PROGRESS".into(),
                explicacion: "La misión superó el preflight S0 y el plan del Supervisor; los implementadores están en ejecución.".into(),
            },
            recibos: vec![ReciboInvocacion {
                id: format!("{run_id}-sup-0"),
                proveedor: "claude".into(),
                agente: "claude".into(),
                rol: "supervisor".into(),
                fase: "planning".into(),
                ejecutable: "/Users/osariii/.local/share/claude/versions/2.1.312".into(),
                ejecutable_sha256:
                    "9534770e162cfd6e39301d9ab775affce214df032a68484085bdbab966a7f8cf".into(),
                prompt_sha256: sha256_hex(&s0.objetivo),
                sandbox_profile_sha256: Some(
                    "78089c129e591b1421f31c88127a8f2da545faa0feed30307a652547749376a1".into(),
                ),
                iniciado_en: timestamp.clone(),
                finalizado_en: "2026-11-10T01:30:18.420Z".into(),
                duracion_ms: 18_420,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 4_120,
                stdout_sha256: sha256_hex(&run_id),
                cola_salida: "{\"type\":\"result\",\"subtype\":\"success\",\"structured_output\":{\"assignments\":[...],\"integration_notes\":\"OK\"}}".into(),
                tokens: UsoTokens {
                    input_tokens: 110,
                    output_tokens: 1_840,
                    cache_read_tokens: 64_200,
                    cache_write_tokens: 8_100,
                    thinking_tokens: 540,
                    total_tokens: 74_250,
                    costo_usd: Some(0.0312),
                },
            }],
            castor: InfoCastorMision {
                habilitado: guard.puente_castor,
                consultado: false,
                consultas: Vec::new(),
            },
            eventos: vec![
                EventoMision {
                    id: 1,
                    tipo: "run_started".into(),
                    en: timestamp.clone(),
                    fase: Some("preflight".into()),
                    agente: None,
                    rol: None,
                    ciclo: None,
                    resumen: format!(
                        "Misión iniciada con presupuesto de {} invocaciones.",
                        s0.presupuesto.max_provider_invocations
                    ),
                    detalle: Some(format!("Proyecto: {} · Base: {}", s0.proyecto_id, &s0.base_commit[..12])),
                },
                EventoMision {
                    id: 2,
                    tipo: "plan_created".into(),
                    en: timestamp,
                    fase: Some("preflight".into()),
                    agente: None,
                    rol: None,
                    ciclo: None,
                    resumen: "Contrato S0 validado y fijado por hash SHA-256.".into(),
                    detalle: Some(format!("manifest_sha256: {}", s0.manifest_sha256)),
                },
                EventoMision {
                    id: 3,
                    tipo: "provider_started".into(),
                    en: "2026-11-10T01:30:00.150Z".into(),
                    fase: Some("planning".into()),
                    agente: Some("claude".into()),
                    rol: Some("supervisor".into()),
                    ciclo: Some(0),
                    resumen: "Supervisor (claude) iniciado en modo solo lectura.".into(),
                    detalle: None,
                },
                EventoMision {
                    id: 4,
                    tipo: "provider_completed".into(),
                    en: "2026-11-10T01:30:18.420Z".into(),
                    fase: Some("planning".into()),
                    agente: Some("claude".into()),
                    rol: Some("supervisor".into()),
                    ciclo: Some(0),
                    resumen: "Supervisor completó el plan técnico (exit 0).".into(),
                    detalle: None,
                },
                EventoMision {
                    id: 5,
                    tipo: "mission_planned".into(),
                    en: "2026-11-10T01:30:18.450Z".into(),
                    fase: Some("planning".into()),
                    agente: None,
                    rol: None,
                    ciclo: Some(0),
                    resumen: format!(
                        "Plan verificado contra S0 para {} asignación(es).",
                        s0.asignaciones.len()
                    ),
                    detalle: None,
                },
            ],
        };

        if let Some(proj) = guard.proyectos.iter_mut().find(|p| p.id == s0.proyecto_id) {
            proj.total_misiones += 1;
            proj.ultima_mision_estado = Some("RUNNING".into());
        } else {
            guard.proyectos.push(ResumenProyecto {
                id: s0.proyecto_id.clone(),
                nombre: format!("Proyecto · {}", s0.proyecto_id),
                ruta_repo: s0.repo.clone(),
                rama: "main".into(),
                base_commit: s0.base_commit.clone(),
                estado: "AVAILABLE".into(),
                comando_pruebas: s0.comando_pruebas.clone(),
                total_misiones: 1,
                ultima_mision_estado: Some("RUNNING".into()),
            });
        }

        guard.misiones.insert(0, nueva.clone());
        Ok(nueva)
    }

    fn cancelar_mision(&self, mision_id: &str) -> Result<DetalleMision, BackendError> {
        let mut guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        let clean = mision_id.trim();
        let Some(mision) = guard.misiones.iter_mut().find(|m| m.resumen.id == clean) else {
            return Err(BackendError::MisionNoEncontrada(clean.to_string()));
        };
        if mision.resumen.estado != "RUNNING" {
            return Err(BackendError::MisionNoActiva(clean.to_string()));
        }

        mision.resumen.estado = "CANCELLED".into();
        mision.resumen.veredicto = "CANCELLED".into();
        mision.resumen.motivo_veredicto = Some("OPERATOR_CANCELLED".into());
        mision.resumen.finalizado_en = Some("2026-11-10T01:31:00.000Z".into());
        mision.veredicto = VeredictoMision {
            estado: "CANCELLED".into(),
            verificado: false,
            motivo: "OPERATOR_CANCELLED".into(),
            explicacion: "Corrida cancelada por el operador. Una corrida cancelada o interrumpida nunca queda VERIFIED.".into(),
        };
        let next_id = mision.eventos.len() as u64 + 1;
        mision.eventos.push(EventoMision {
            id: next_id,
            tipo: "run_finished".into(),
            en: "2026-11-10T01:31:00.000Z".into(),
            fase: Some("cancelled".into()),
            agente: None,
            rol: None,
            ciclo: None,
            resumen: "Corrida cancelada; grupos de procesos terminados y confirmados.".into(),
            detalle: Some("Estado final: CANCELLED (nunca VERIFIED).".into()),
        });

        let updated = mision.clone();
        let pid = updated.resumen.proyecto_id.clone();
        if let Some(proj) = guard.proyectos.iter_mut().find(|p| p.id == pid) {
            proj.ultima_mision_estado = Some("CANCELLED".into());
        }
        Ok(updated)
    }

    fn configurar_puente_castor(&self, activo: bool) -> Result<EstadoServicios, BackendError> {
        {
            let mut guard = self
                .estado
                .lock()
                .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
            guard.puente_castor = activo;
        }
        self.estado_servicios()
    }

    fn obtener_configuracion(&self) -> Result<ConfiguracionUsuario, BackendError> {
        let guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        let origen = if guard.ollama_url.is_some() {
            "archivo".to_string()
        } else {
            "por_defecto".to_string()
        };
        Ok(ConfiguracionUsuario {
            castor_url: self.castor_url.clone(),
            origen_castor: "por_defecto".into(),
            castor_token_configurado: false,
            origen_castor_token: "por_defecto".into(),
            ollama_url: guard.ollama_url.clone(),
            origen,
            archivo_ruta: Some("~/.config/weir/config.json".into()),
        })
    }

    fn guardar_configuracion_ollama(
        &self,
        url: &str,
    ) -> Result<ConfiguracionUsuario, BackendError> {
        let url_validada =
            crate::config::validar_url_ollama(url).map_err(BackendError::ConfiguracionInvalida)?;
        let mut guard = self
            .estado
            .lock()
            .map_err(|_| BackendError::EstadoInterno("Candado envenenado".into()))?;
        guard.ollama_url = Some(url_validada.clone());
        Ok(ConfiguracionUsuario {
            castor_url: self.castor_url.clone(),
            origen_castor: "por_defecto".into(),
            castor_token_configurado: false,
            origen_castor_token: "por_defecto".into(),
            ollama_url: Some(url_validada),
            origen: "archivo".into(),
            archivo_ruta: Some("~/.config/weir/config.json".into()),
        })
    }

    fn probar_conexion_ollama(&self, url: &str) -> Result<ResultadoPruebaConexion, BackendError> {
        let url_validada = match crate::config::validar_url_ollama(url) {
            Ok(u) => u,
            Err(e) => {
                return Ok(ResultadoPruebaConexion {
                    disponible: false,
                    url: url.to_string(),
                    latencia_ms: None,
                    error: Some(format!("URL inválida: {e}")),
                    version: None,
                });
            }
        };

        if url_validada.contains("inaccesible") || url_validada.contains("error") {
            Ok(ResultadoPruebaConexion {
                disponible: false,
                url: url_validada,
                latencia_ms: None,
                error: Some("No se pudo conectar con Ollama en la dirección indicada.".into()),
                version: None,
            })
        } else {
            Ok(ResultadoPruebaConexion {
                disponible: true,
                url: url_validada,
                latencia_ms: Some(12.5),
                error: None,
                version: Some("0.5.1".into()),
            })
        }
    }
}

fn proyectos_iniciales_prueba(misiones: &[DetalleMision]) -> Vec<ResumenProyecto> {
    let pid_1 = "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b";
    let count_1 = misiones
        .iter()
        .filter(|m| m.resumen.proyecto_id == pid_1)
        .count();
    let pid_2 = "project-c41a08e2-119b-4a01-8c33-0f82d91bc210";
    let count_2 = misiones
        .iter()
        .filter(|m| m.resumen.proyecto_id == pid_2)
        .count();

    vec![
        ResumenProyecto {
            id: pid_1.into(),
            nombre: "MVP-REAL-001 · Mission Control Insights".into(),
            ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo".into(),
            rama: "mvp-integration-003".into(),
            base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
            estado: "AVAILABLE".into(),
            comando_pruebas: "npm test (node --test)".into(),
            total_misiones: count_1,
            ultima_mision_estado: Some("VERIFIED".into()),
        },
        ResumenProyecto {
            id: pid_2.into(),
            nombre: "Weir Sandbox · Adaptador de Eventos".into(),
            ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-c41a08e2-119b-4a01-8c33-0f82d91bc210/repo".into(),
            rama: "main".into(),
            base_commit: "57e9176429aa09f0c229bc1449a80e9911d4a021".into(),
            estado: "AVAILABLE".into(),
            comando_pruebas: "npm test (node --test)".into(),
            total_misiones: count_2,
            ultima_mision_estado: Some("RUNNING".into()),
        },
    ]
}

fn misiones_iniciales_prueba() -> Vec<DetalleMision> {
    let objetivo_006 = "Use the existing src/run-phases.js and src/run-markdown.js; do not modify any existing file. (1) src/mission-control-events.js exports toAgentEvents(runEvents): map ORCHESTOR events provider_started, provider_completed and provider_failed to { type: 'agent.invoked' | 'agent.completed' | 'agent.failed', agent, at, phase }. (2) src/run-insights.js exports runInsights(events): { agents, durations, markdown }.";

    // 1. Misión 006 real VERIFIED en ciclo 0 (run 79e410c6)
    let mision_verified = DetalleMision {
        resumen: ResumenMision {
            id: "79e410c6-3911-4f36-b9bd-1e907fc8e723".into(),
            proyecto_id: "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b".into(),
            proyecto_nombre: "MVP-REAL-001 · Mission Control Insights".into(),
            modo: "mission".into(),
            estado: "VERIFIED".into(),
            veredicto: "VERIFIED".into(),
            motivo_veredicto: Some("TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED".into()),
            objetivo: objetivo_006.into(),
            iniciado_en: "2026-11-09T23:12:12.340Z".into(),
            finalizado_en: Some("2026-11-09T23:17:43.241Z".into()),
            duracion_ms: Some(330_901),
            supervisor: "claude".into(),
            implementadores: vec!["codex".into(), "antigravity".into()],
            auditor: "claude".into(),
            invocaciones_proveedor: 4,
            presupuesto_invocaciones: 10,
            ciclos_completados: 1,
            castor_consultado: false,
            candidato_sha: Some("7a4fe1b3bdc968f9ee61c372677f1b4026081483".into()),
        },
        base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
        ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo".into(),
        comando_pruebas: "npm test (node --test)".into(),
        manifest_sha256: "b9723d26228a9c70f570214d873da9ed814cfc1d356036224cee5e6e1cfc08e8".into(),
        objective_sha256: "5b8ef7f80bf4af1c348c214ca96cfe77f53cb600e30e55864dbdbb33026b06f3".into(),
        asignaciones: vec![
            AsignacionS0 {
                id: "codex-events".into(),
                agent: "codex".into(),
                write_scope: vec![
                    "src/mission-control-events.js".into(),
                    "tests/mission-control-events.test.js".into(),
                ],
                instructions: Some("Export toAgentEvents(runEvents) from src/mission-control-events.js y cubrir mapeos, roles, fallbacks y entradas malformadas en tests/mission-control-events.test.js.".into()),
            },
            AsignacionS0 {
                id: "antigravity-insights".into(),
                agent: "antigravity".into(),
                write_scope: vec![
                    "src/run-insights.js".into(),
                    "tests/run-insights.test.js".into(),
                ],
                instructions: Some("Export runInsights(events) from src/run-insights.js reutilizando phaseDurations y renderRunMarkdown.".into()),
            },
        ],
        notas_integracion: Some("Las dos asignaciones transforman eventos de proveedores en eventos agent.* y agregan métricas de duración y resumen Markdown.".into()),
        archivos_modificados: vec![
            "src/mission-control-events.js".into(),
            "tests/mission-control-events.test.js".into(),
            "src/run-insights.js".into(),
            "tests/run-insights.test.js".into(),
        ],
        violaciones_alcance: Vec::new(),
        ciclos: vec![CicloMision {
            ciclo: 0,
            candidato: CandidatoCiclo {
                candidate_sha: "7a4fe1b3bdc968f9ee61c372677f1b4026081483".into(),
                base_sha: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                branch: "task/task-ba1fd0faad1c4d06a6b7a4c58c0a3e2d-candidate-0".into(),
                manifest_sha256: "c0669ac2f22e7bb5c994e5e17055db009d1978295b14f17d0529f298882d5d7e".into(),
                diff_sha256: "cd0d2e90847693999184312c6b07d705669a0b6332157d031b1619717b594888".into(),
                inmutable: true,
                alcance_limpio: true,
                violaciones_alcance: Vec::new(),
                archivos: vec![
                    ArchivoCandidato {
                        path: "src/mission-control-events.js".into(),
                        sha256: "c937303aa04e770a8ff664551c786f9e75623c8ed094bc633d420f46ee09c613".into(),
                        agent: "codex".into(),
                    },
                    ArchivoCandidato {
                        path: "tests/mission-control-events.test.js".into(),
                        sha256: "d24c5f10c76b53f861bd1907d59090fb53924808f7417f4df7f4e90b9b95698b".into(),
                        agent: "codex".into(),
                    },
                    ArchivoCandidato {
                        path: "src/run-insights.js".into(),
                        sha256: "e24bea4485e635cf3ea025163d3603a5f89c6bd5cda72903b2ca862d3992dc99".into(),
                        agent: "antigravity".into(),
                    },
                    ArchivoCandidato {
                        path: "tests/run-insights.test.js".into(),
                        sha256: "f175577e8f2fa482428676ad8c36d0677aed930a747baa409c0a29aafdfc133d".into(),
                        agent: "antigravity".into(),
                    },
                ],
                diff_extracto: Some("+export function toAgentEvents(runEvents) {\n+  if (!Array.isArray(runEvents)) return [];\n...\n+export function runInsights(events) {".into()),
            },
            pruebas: ResultadoPruebasCiclo {
                comando: "/usr/local/bin/node --test".into(),
                contrato: "npm test (node --test)".into(),
                exit_code: 0,
                total: 32,
                aprobadas: 32,
                falladas: 0,
                duracion_ms: 125,
                terminacion_confirmada: true,
                procesos_huerfanos: false,
                cola_salida: "TAP version 13\n1..32\n# tests 32\n# pass 32\n# fail 0\n# duration_ms 124.746647".into(),
            },
            auditoria: Some(AuditoriaCiclo {
                veredicto: "PASS".into(),
                hallazgos: Vec::new(),
                motivo_motor: None,
            }),
        }],
        veredicto: VeredictoMision {
            estado: "VERIFIED".into(),
            verificado: true,
            motivo: "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED".into(),
            explicacion: "Candidato 7a4fe1b inmutable, auditoría de alcance limpia (4 archivos autorizados), 32/32 pruebas aprobadas en sandbox y veredicto PASS del Auditor independiente.".into(),
        },
        recibos: vec![
            ReciboInvocacion {
                id: "79e410c6-rec-1".into(),
                proveedor: "claude".into(),
                agente: "claude".into(),
                rol: "supervisor".into(),
                fase: "planning".into(),
                ejecutable: "/Users/osariii/.local/share/claude/versions/2.1.312".into(),
                ejecutable_sha256: "9534770e162cfd6e39301d9ab775affce214df032a68484085bdbab966a7f8cf".into(),
                prompt_sha256: "c089d24f3190e71fbf95f66d18c29a5f7dba558ce95bd242b53e4b6696ec2042".into(),
                sandbox_profile_sha256: Some("78089c129e591b1421f31c88127a8f2da545faa0feed30307a652547749376a1".into()),
                iniciado_en: "2026-11-09T23:12:12.371Z".into(),
                finalizado_en: "2026-11-09T23:12:57.794Z".into(),
                duracion_ms: 45_423,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 8_694,
                stdout_sha256: "d74f92b64f8b0b792861119397659da9471b18f5639026d9a1025c2443cfd28b".into(),
                cola_salida: "{\"type\":\"result\",\"duration_ms\":44579,\"structured_output\":{\"assignments\":[...]}}".into(),
                tokens: UsoTokens {
                    input_tokens: 90,
                    output_tokens: 4_552,
                    cache_read_tokens: 128_680,
                    cache_write_tokens: 11_480,
                    thinking_tokens: 1_120,
                    total_tokens: 144_802,
                    costo_usd: Some(0.0587),
                },
            },
            ReciboInvocacion {
                id: "79e410c6-rec-2".into(),
                proveedor: "codex".into(),
                agente: "codex".into(),
                rol: "implementer".into(),
                fase: "implementation".into(),
                ejecutable: "/Users/osariii/.local/lib/node_modules/@openai/codex/bin/codex.js".into(),
                ejecutable_sha256: "61b0194f3bb6534439c8d26a3ed57d0805f84b884588b761795323eeb92fcf70".into(),
                prompt_sha256: "800b3fff99b862e218d77b2d0e5671676474f1debe830318d6d42ef72823ca4a".into(),
                sandbox_profile_sha256: None,
                iniciado_en: "2026-11-09T23:12:58.146Z".into(),
                finalizado_en: "2026-11-09T23:13:49.133Z".into(),
                duracion_ms: 50_987,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 1_967,
                stdout_sha256: "3adc537c486c084cde586f1ab2163a72e828bd83a676fa4e37f119ee98ab0778".into(),
                cola_salida: "{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":86478,\"cached_input_tokens\":67456,\"output_tokens\":1927}}".into(),
                tokens: UsoTokens {
                    input_tokens: 86_478,
                    output_tokens: 1_927,
                    cache_read_tokens: 67_456,
                    cache_write_tokens: 0,
                    thinking_tokens: 21,
                    total_tokens: 88_405,
                    costo_usd: None,
                },
            },
            ReciboInvocacion {
                id: "79e410c6-rec-3".into(),
                proveedor: "antigravity".into(),
                agente: "antigravity".into(),
                rol: "implementer".into(),
                fase: "implementation".into(),
                ejecutable: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/tools/agy/agy-fa85a90abded17bc".into(),
                ejecutable_sha256: "fa85a90abded17bcd1b185bbd1d6b1b82065f093ad4700d4dbacd3be2433294c".into(),
                prompt_sha256: "b565c400773794c02b04c5762ae9fbd1638a6a7fd270878b4d5e8c9cc2d3f70d".into(),
                sandbox_profile_sha256: Some("5c51835014a5b2ec5fbc0e1762bda292f4e6001e8566bb08770903be1710fb62".into()),
                iniciado_en: "2026-11-09T23:13:49.728Z".into(),
                finalizado_en: "2026-11-09T23:17:00.635Z".into(),
                duracion_ms: 190_907,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 38_153,
                stdout_sha256: "165d8129ef6420bea7227972d409f89613921e43351d3fefd3ceb5b8b674e64f".into(),
                cola_salida: "{\"type\":\"result\",\"status\":\"SUCCESS\",\"duration_seconds\":185.117,\"usage\":{\"input_tokens\":66066,\"output_tokens\":21516,\"total_tokens\":87582}}".into(),
                tokens: UsoTokens {
                    input_tokens: 66_066,
                    output_tokens: 21_516,
                    cache_read_tokens: 410_542,
                    cache_write_tokens: 0,
                    thinking_tokens: 17_236,
                    total_tokens: 87_582,
                    costo_usd: None,
                },
            },
            ReciboInvocacion {
                id: "79e410c6-rec-4".into(),
                proveedor: "claude".into(),
                agente: "claude".into(),
                rol: "auditor".into(),
                fase: "audit-0".into(),
                ejecutable: "/Users/osariii/.local/share/claude/versions/2.1.312".into(),
                ejecutable_sha256: "9534770e162cfd6e39301d9ab775affce214df032a68484085bdbab966a7f8cf".into(),
                prompt_sha256: "e5227222f9309061f81b8d2f77328bc0236a57c8bfdc9e90c7e3ac5e10309691".into(),
                sandbox_profile_sha256: Some("bdfd56bc823234b294b5663ffeb93f852c5fb8fbc5c6c40a0573f91043ed7bb9".into()),
                iniciado_en: "2026-11-09T23:17:01.802Z".into(),
                finalizado_en: "2026-11-09T23:17:43.104Z".into(),
                duracion_ms: 41_302,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 2_035,
                stdout_sha256: "a2e52d409d08cc597b6066021c7deace5c40445f01966324e0bbe55caac2a3c4".into(),
                cola_salida: "{\"structured_output\":{\"verdict\":\"PASS\",\"findings\":[]}}".into(),
                tokens: UsoTokens {
                    input_tokens: 20,
                    output_tokens: 5_742,
                    cache_read_tokens: 19_388,
                    cache_write_tokens: 13_526,
                    thinking_tokens: 5_647,
                    total_tokens: 38_676,
                    costo_usd: Some(0.0577),
                },
            },
        ],
        castor: InfoCastorMision {
            habilitado: false,
            consultado: false,
            consultas: Vec::new(),
        },
        eventos: vec![
            EventoMision {
                id: 1,
                tipo: "run_started".into(),
                en: "2026-11-09T23:12:12.340Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Misión iniciada (modo mission, presupuesto 10 invocaciones).".into(),
                detalle: None,
            },
            EventoMision {
                id: 2,
                tipo: "plan_created".into(),
                en: "2026-11-09T23:12:12.340Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Contrato S0 validado sobre commit base caec839121f9.".into(),
                detalle: None,
            },
            EventoMision {
                id: 3,
                tipo: "provider_started".into(),
                en: "2026-11-09T23:12:12.371Z".into(),
                fase: Some("planning".into()),
                agente: Some("claude".into()),
                rol: Some("supervisor".into()),
                ciclo: Some(0),
                resumen: "Supervisor claude iniciado con perfil write-deny.".into(),
                detalle: None,
            },
            EventoMision {
                id: 4,
                tipo: "provider_completed".into(),
                en: "2026-11-09T23:12:57.794Z".into(),
                fase: Some("planning".into()),
                agente: Some("claude".into()),
                rol: Some("supervisor".into()),
                ciclo: Some(0),
                resumen: "Supervisor claude terminó (exit 0, 45.4 s).".into(),
                detalle: None,
            },
            EventoMision {
                id: 5,
                tipo: "mission_planned".into(),
                en: "2026-11-09T23:12:57.810Z".into(),
                fase: Some("planning".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Instrucciones asignadas a codex-events y antigravity-insights.".into(),
                detalle: None,
            },
            EventoMision {
                id: 6,
                tipo: "worktree_created".into(),
                en: "2026-11-09T23:12:58.010Z".into(),
                fase: Some("implementation".into()),
                agente: Some("codex".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "Worktree aislado creado para codex y antigravity.".into(),
                detalle: None,
            },
            EventoMision {
                id: 7,
                tipo: "provider_completed".into(),
                en: "2026-11-09T23:13:49.133Z".into(),
                fase: Some("implementation".into()),
                agente: Some("codex".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "Implementador codex completó su asignación (exit 0).".into(),
                detalle: None,
            },
            EventoMision {
                id: 8,
                tipo: "provider_completed".into(),
                en: "2026-11-09T23:17:00.635Z".into(),
                fase: Some("implementation".into()),
                agente: Some("antigravity".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "Implementador antigravity completó su asignación (exit 0).".into(),
                detalle: None,
            },
            EventoMision {
                id: 9,
                tipo: "scope_checked".into(),
                en: "2026-11-09T23:17:00.890Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Auditoría de alcance limpia: 0 violaciones en ambos worktrees.".into(),
                detalle: None,
            },
            EventoMision {
                id: 10,
                tipo: "candidate_created".into(),
                en: "2026-11-09T23:17:01.120Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Candidato inmutable 7a4fe1b3bdc9 creado por ORCHESTOR Engine.".into(),
                detalle: None,
            },
            EventoMision {
                id: 11,
                tipo: "tests_completed".into(),
                en: "2026-11-09T23:17:01.650Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Pruebas deterministas en sandbox: 32/32 aprobadas (exit 0).".into(),
                detalle: None,
            },
            EventoMision {
                id: 12,
                tipo: "audit_completed".into(),
                en: "2026-11-09T23:17:43.110Z".into(),
                fase: Some("audit-0".into()),
                agente: Some("claude".into()),
                rol: Some("auditor".into()),
                ciclo: Some(0),
                resumen: "Auditor independiente (claude) emitió veredicto PASS sin hallazgos.".into(),
                detalle: None,
            },
            EventoMision {
                id: 13,
                tipo: "run_finished".into(),
                en: "2026-11-09T23:17:43.241Z".into(),
                fase: Some("complete".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Veredicto del motor: VERIFIED (TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED).".into(),
                detalle: None,
            },
        ],
    };

    // 2. Misión con reparación y consulta a Castor (run 0e0a32fb)
    let mision_castor_repair = DetalleMision {
        resumen: ResumenMision {
            id: "0e0a32fb-bafa-4469-a771-da37b2460fac".into(),
            proyecto_id: "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b".into(),
            proyecto_nombre: "MVP-REAL-001 · Mission Control Insights".into(),
            modo: "mission".into(),
            estado: "VERIFIED".into(),
            veredicto: "VERIFIED".into(),
            motivo_veredicto: Some("TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED".into()),
            objetivo: objetivo_006.into(),
            iniciado_en: "2026-11-10T00:24:10.112Z".into(),
            finalizado_en: Some("2026-11-10T00:28:51.904Z".into()),
            duracion_ms: Some(281_792),
            supervisor: "claude".into(),
            implementadores: vec!["codex".into(), "antigravity".into()],
            auditor: "claude".into(),
            invocaciones_proveedor: 6,
            presupuesto_invocaciones: 10,
            ciclos_completados: 2,
            castor_consultado: true,
            candidato_sha: Some("77905af80ef3155179e65c90b5b883fc8d2682ea".into()),
        },
        base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
        ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo".into(),
        comando_pruebas: "npm test (node --test)".into(),
        manifest_sha256: "b9723d26228a9c70f570214d873da9ed814cfc1d356036224cee5e6e1cfc08e8".into(),
        objective_sha256: "5b8ef7f80bf4af1c348c214ca96cfe77f53cb600e30e55864dbdbb33026b06f3".into(),
        asignaciones: mision_verified.asignaciones.clone(),
        notas_integracion: Some("Corrida con puente Fiber → Castor activo: el ciclo 0 falló por import de paquete inexistente ('zod'), Fiber consultó a Castor (puntaje 4.112 >= 3.0) y anexó la guía de error conocido a la reparación de codex.".into()),
        archivos_modificados: mision_verified.archivos_modificados.clone(),
        violaciones_alcance: Vec::new(),
        ciclos: vec![
            CicloMision {
                ciclo: 0,
                candidato: CandidatoCiclo {
                    candidate_sha: "56decc288b8f5562ab667bc4854dc31221cf39e0".into(),
                    base_sha: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                    branch: "task/task-eeec7c8a098246b0bea35e895c9bd26a-candidate-0".into(),
                    manifest_sha256: "a1992c3e18b72a0155a9c1130e8891224a1019b120c318a90212233445566778".into(),
                    diff_sha256: "b2881d4f29c83b1266b0d2241f9902335b2120c231d429b01323344556677889".into(),
                    inmutable: true,
                    alcance_limpio: true,
                    violaciones_alcance: Vec::new(),
                    archivos: mision_verified.ciclos[0].candidato.archivos.clone(),
                    diff_extracto: Some("+import { z } from 'zod';\n+export function toAgentEvents(runEvents) {".into()),
                },
                pruebas: ResultadoPruebasCiclo {
                    comando: "/usr/local/bin/node --test".into(),
                    contrato: "npm test (node --test)".into(),
                    exit_code: 1,
                    total: 26,
                    aprobadas: 25,
                    falladas: 1,
                    duracion_ms: 142,
                    terminacion_confirmada: true,
                    procesos_huerfanos: false,
                    cola_salida: "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'zod' imported from src/mission-control-events.js\n# tests 26\n# pass 25\n# fail 1".into(),
                },
                auditoria: Some(AuditoriaCiclo {
                    veredicto: "REPAIR".into(),
                    hallazgos: vec![HallazgoAuditoria {
                        file: "src/mission-control-events.js".into(),
                        problem: "Importación innecesaria del paquete externo 'zod' en la línea 1 que provoca ERR_MODULE_NOT_FOUND al correr las pruebas.".into(),
                        fix: "Eliminar la línea 1 (`import { z } from 'zod';`).".into(),
                    }],
                    motivo_motor: None,
                }),
            },
            CicloMision {
                ciclo: 1,
                candidato: CandidatoCiclo {
                    candidate_sha: "77905af80ef3155179e65c90b5b883fc8d2682ea".into(),
                    base_sha: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                    branch: "task/task-eeec7c8a098246b0bea35e895c9bd26a-candidate-1".into(),
                    manifest_sha256: "c0669ac2f22e7bb5c994e5e17055db009d1978295b14f17d0529f298882d5d7e".into(),
                    diff_sha256: "cd0d2e90847693999184312c6b07d705669a0b6332157d031b1619717b594888".into(),
                    inmutable: true,
                    alcance_limpio: true,
                    violaciones_alcance: Vec::new(),
                    archivos: mision_verified.ciclos[0].candidato.archivos.clone(),
                    diff_extracto: Some("-import { z } from 'zod';\n export function toAgentEvents(runEvents) {".into()),
                },
                pruebas: ResultadoPruebasCiclo {
                    comando: "/usr/local/bin/node --test".into(),
                    contrato: "npm test (node --test)".into(),
                    exit_code: 0,
                    total: 32,
                    aprobadas: 32,
                    falladas: 0,
                    duracion_ms: 119,
                    terminacion_confirmada: true,
                    procesos_huerfanos: false,
                    cola_salida: "TAP version 13\n1..32\n# tests 32\n# pass 32\n# fail 0".into(),
                },
                auditoria: Some(AuditoriaCiclo {
                    veredicto: "PASS".into(),
                    hallazgos: Vec::new(),
                    motivo_motor: None,
                }),
            },
        ],
        veredicto: VeredictoMision {
            estado: "VERIFIED".into(),
            verificado: true,
            motivo: "TESTS_SCOPE_AND_INDEPENDENT_AUDIT_PASSED".into(),
            explicacion: "Tras 1 ciclo de reparación asistido por Castor (ERR_MODULE_NOT_FOUND), el candidato 77905af8 pasó 32/32 pruebas y obtuvo PASS del Auditor.".into(),
        },
        recibos: vec![
            ReciboInvocacion {
                id: "0e0a32fb-rec-1".into(),
                proveedor: "claude".into(),
                agente: "claude".into(),
                rol: "auditor".into(),
                fase: "audit-0".into(),
                ejecutable: "/Users/osariii/.local/share/claude/versions/2.1.312".into(),
                ejecutable_sha256: "9534770e162cfd6e39301d9ab775affce214df032a68484085bdbab966a7f8cf".into(),
                prompt_sha256: "19a028b177c28100a891bc817263519082736152431234567890abcdef123456".into(),
                sandbox_profile_sha256: Some("bdfd56bc823234b294b5663ffeb93f852c5fb8fbc5c6c40a0573f91043ed7bb9".into()),
                iniciado_en: "2026-11-10T00:26:01.100Z".into(),
                finalizado_en: "2026-11-10T00:26:41.200Z".into(),
                duracion_ms: 40_100,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 2_410,
                stdout_sha256: "44b1928374651928374659182736451928374659182736451928374659182736".into(),
                cola_salida: "{\"structured_output\":{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/mission-control-events.js\",\"problem\":\"Unused import of zod\",\"fix\":\"Remove line 1\"}]}}".into(),
                tokens: UsoTokens {
                    input_tokens: 34,
                    output_tokens: 3_120,
                    cache_read_tokens: 18_900,
                    cache_write_tokens: 12_400,
                    thinking_tokens: 2_890,
                    total_tokens: 34_454,
                    costo_usd: Some(0.0492),
                },
            },
            ReciboInvocacion {
                id: "0e0a32fb-rec-2".into(),
                proveedor: "codex".into(),
                agente: "codex".into(),
                rol: "implementer".into(),
                fase: "repair-1".into(),
                ejecutable: "/Users/osariii/.local/lib/node_modules/@openai/codex/bin/codex.js".into(),
                ejecutable_sha256: "61b0194f3bb6534439c8d26a3ed57d0805f84b884588b761795323eeb92fcf70".into(),
                prompt_sha256: "99a028b177c28100a891bc817263519082736152431234567890abcdef654321".into(),
                sandbox_profile_sha256: None,
                iniciado_en: "2026-11-10T00:26:42.310Z".into(),
                finalizado_en: "2026-11-10T00:27:19.810Z".into(),
                duracion_ms: 37_500,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 1_512,
                stdout_sha256: "77b1928374651928374659182736451928374659182736451928374659182736".into(),
                cola_salida: "{\"type\":\"turn.completed\",\"usage\":{\"input_tokens\":52140,\"cached_input_tokens\":44800,\"output_tokens\":890}}".into(),
                tokens: UsoTokens {
                    input_tokens: 52_140,
                    output_tokens: 890,
                    cache_read_tokens: 44_800,
                    cache_write_tokens: 0,
                    thinking_tokens: 18,
                    total_tokens: 53_030,
                    costo_usd: None,
                },
            },
            ReciboInvocacion {
                id: "0e0a32fb-rec-3".into(),
                proveedor: "claude".into(),
                agente: "claude".into(),
                rol: "auditor".into(),
                fase: "audit-1".into(),
                ejecutable: "/Users/osariii/.local/share/claude/versions/2.1.312".into(),
                ejecutable_sha256: "9534770e162cfd6e39301d9ab775affce214df032a68484085bdbab966a7f8cf".into(),
                prompt_sha256: "88a028b177c28100a891bc817263519082736152431234567890abcdef999999".into(),
                sandbox_profile_sha256: Some("bdfd56bc823234b294b5663ffeb93f852c5fb8fbc5c6c40a0573f91043ed7bb9".into()),
                iniciado_en: "2026-11-10T00:27:21.000Z".into(),
                finalizado_en: "2026-11-10T00:28:51.800Z".into(),
                duracion_ms: 90_800,
                exit_code: 0,
                senal: None,
                terminacion: "CONFIRMED".into(),
                hijos_sueltos: false,
                stdout_bytes: 2_010,
                stdout_sha256: "55b1928374651928374659182736451928374659182736451928374659182736".into(),
                cola_salida: "{\"structured_output\":{\"verdict\":\"PASS\",\"findings\":[]}}".into(),
                tokens: UsoTokens {
                    input_tokens: 24,
                    output_tokens: 4_110,
                    cache_read_tokens: 19_400,
                    cache_write_tokens: 13_100,
                    thinking_tokens: 3_400,
                    total_tokens: 36_634,
                    costo_usd: Some(0.0531),
                },
            },
        ],
        castor: InfoCastorMision {
            habilitado: true,
            consultado: true,
            consultas: vec![ConsultaCastor {
                ciclo: 1,
                consultado: true,
                motivo: "guia_agregada".into(),
                consulta: Some("Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from".into()),
                codigos_error: vec!["ERR_MODULE_NOT_FOUND".into()],
                frases_herramienta: vec!["cannot find package".into()],
                fuente_puntaje: Some("fiber_rerank".into()),
                umbral: 3.0,
                latencia_total_ms: 978,
                agregado_al_prompt: true,
                casos_evaluados: vec![
                    CasoCastorEvaluado {
                        id: 1131,
                        tool: "node".into(),
                        error_code: "ERR_MODULE_NOT_FOUND".into(),
                        mensaje: "Error [ERR_MODULE_NOT_FOUND]: Cannot find package 'axios'".into(),
                        solucion: "El paquete que importa el código no está instalado o no pertenece al proyecto; elimina la importación externa no autorizada.".into(),
                        puntaje: 4.112,
                        aceptado: true,
                        motivo_rechazo: None,
                    },
                    CasoCastorEvaluado {
                        id: 1191,
                        tool: "Node.js".into(),
                        error_code: "ERR_MODULE_NOT_FOUND".into(),
                        mensaje: "Error [ERR_MODULE_NOT_FOUND]: Cannot find module '/app/dist/services/user'".into(),
                        solucion: "Actualizar el specifier en el import para incluir la extensión .js explícita.".into(),
                        puntaje: 3.988,
                        aceptado: false,
                        motivo_rechazo: Some("frase_distinta".into()),
                    },
                ],
            }],
        },
        eventos: vec![
            EventoMision {
                id: 1,
                tipo: "run_started".into(),
                en: "2026-11-10T00:24:10.112Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Misión iniciada con puente Fiber → Castor habilitado.".into(),
                detalle: None,
            },
            EventoMision {
                id: 2,
                tipo: "candidate_created".into(),
                en: "2026-11-10T00:25:58.000Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Candidato 0 creado (56decc288b8f).".into(),
                detalle: None,
            },
            EventoMision {
                id: 3,
                tipo: "tests_completed".into(),
                en: "2026-11-10T00:26:00.500Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Pruebas fallaron en ciclo 0 (exit 1, 25/26 aprobadas): ERR_MODULE_NOT_FOUND.".into(),
                detalle: None,
            },
            EventoMision {
                id: 4,
                tipo: "audit_completed".into(),
                en: "2026-11-10T00:26:41.200Z".into(),
                fase: Some("audit-0".into()),
                agente: Some("claude".into()),
                rol: Some("auditor".into()),
                ciclo: Some(0),
                resumen: "Auditor emitió REPAIR con 1 hallazgo para src/mission-control-events.js.".into(),
                detalle: None,
            },
            EventoMision {
                id: 5,
                tipo: "repair_requested".into(),
                en: "2026-11-10T00:26:41.213Z".into(),
                fase: Some("repair-1".into()),
                agente: Some("codex".into()),
                rol: Some("implementer".into()),
                ciclo: Some(1),
                resumen: "Reparación enrutada al dueño del archivo (codex: 1 hallazgo).".into(),
                detalle: None,
            },
            EventoMision {
                id: 6,
                tipo: "castor_consulted".into(),
                en: "2026-11-10T00:26:42.192Z".into(),
                fase: Some("repair-1".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Castor consultado (978 ms): caso #1131 aceptado (puntaje 4.112 >= 3.0) y guía agregada al prompt.".into(),
                detalle: Some("Consulta: Error [ERR_MODULE_NOT_FOUND]: Cannot find package '...' imported from".into()),
            },
            EventoMision {
                id: 7,
                tipo: "candidate_created".into(),
                en: "2026-11-10T00:27:20.100Z".into(),
                fase: Some("candidate-1".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Candidato 1 creado tras reparación (77905af80ef3).".into(),
                detalle: None,
            },
            EventoMision {
                id: 8,
                tipo: "tests_completed".into(),
                en: "2026-11-10T00:27:20.800Z".into(),
                fase: Some("candidate-1".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Pruebas en sandbox: 32/32 aprobadas (exit 0).".into(),
                detalle: None,
            },
            EventoMision {
                id: 9,
                tipo: "audit_completed".into(),
                en: "2026-11-10T00:28:51.800Z".into(),
                fase: Some("audit-1".into()),
                agente: Some("claude".into()),
                rol: Some("auditor".into()),
                ciclo: Some(1),
                resumen: "Auditor independiente emitió PASS en el ciclo 1.".into(),
                detalle: None,
            },
            EventoMision {
                id: 10,
                tipo: "run_finished".into(),
                en: "2026-11-10T00:28:51.904Z".into(),
                fase: Some("complete".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Veredicto del motor: VERIFIED tras 1 reparación.".into(),
                detalle: None,
            },
        ],
    };

    // 3. Misión FAILED (fallo de pruebas / lógica donde Castor no consulta por ser AssertionError)
    let mision_failed = DetalleMision {
        resumen: ResumenMision {
            id: "44686513-52e2-4e6e-be88-b076661dba3f".into(),
            proyecto_id: "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b".into(),
            proyecto_nombre: "MVP-REAL-001 · Mission Control Insights".into(),
            modo: "mission".into(),
            estado: "FAILED".into(),
            veredicto: "FAILED".into(),
            motivo_veredicto: Some("TESTS_FAILED".into()),
            objetivo: objetivo_006.into(),
            iniciado_en: "2026-11-09T22:10:00.000Z".into(),
            finalizado_en: Some("2026-11-09T22:18:14.500Z".into()),
            duracion_ms: Some(494_500),
            supervisor: "claude".into(),
            implementadores: vec!["codex".into(), "antigravity".into()],
            auditor: "claude".into(),
            invocaciones_proveedor: 8,
            presupuesto_invocaciones: 10,
            ciclos_completados: 2,
            castor_consultado: false,
            candidato_sha: Some("18bc04a29f00112233445566778899aabbccdde0".into()),
        },
        base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
        ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo".into(),
        comando_pruebas: "npm test (node --test)".into(),
        manifest_sha256: "b9723d26228a9c70f570214d873da9ed814cfc1d356036224cee5e6e1cfc08e8".into(),
        objective_sha256: "5b8ef7f80bf4af1c348c214ca96cfe77f53cb600e30e55864dbdbb33026b06f3".into(),
        asignaciones: mision_verified.asignaciones.clone(),
        notas_integracion: Some("Las pruebas de aserción siguieron fallando tras agotar el límite de reparaciones.".into()),
        archivos_modificados: mision_verified.archivos_modificados.clone(),
        violaciones_alcance: Vec::new(),
        ciclos: vec![CicloMision {
            ciclo: 0,
            candidato: CandidatoCiclo {
                candidate_sha: "18bc04a29f00112233445566778899aabbccdde0".into(),
                base_sha: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                branch: "task/task-44686513-candidate-0".into(),
                manifest_sha256: "aa669ac2f22e7bb5c994e5e17055db009d1978295b14f17d0529f298882d5d7e".into(),
                diff_sha256: "bb0d2e90847693999184312c6b07d705669a0b6332157d031b1619717b594888".into(),
                inmutable: true,
                alcance_limpio: true,
                violaciones_alcance: Vec::new(),
                archivos: mision_verified.ciclos[0].candidato.archivos.clone(),
                diff_extracto: None,
            },
            pruebas: ResultadoPruebasCiclo {
                comando: "/usr/local/bin/node --test".into(),
                contrato: "npm test (node --test)".into(),
                exit_code: 1,
                total: 32,
                aprobadas: 30,
                falladas: 2,
                duracion_ms: 138,
                terminacion_confirmada: true,
                procesos_huerfanos: false,
                cola_salida: "AssertionError [ERR_ASSERTION]: Expected values to be strictly deep-equal:\n+ actual - expected\n# tests 32\n# pass 30\n# fail 2".into(),
            },
            auditoria: Some(AuditoriaCiclo {
                veredicto: "REPAIR".into(),
                hallazgos: vec![HallazgoAuditoria {
                    file: "src/mission-control-events.js".into(),
                    problem: "El formato de summary cuando exit_code no es entero devuelve 'exit undefined' en lugar de 'completed'.".into(),
                    fix: "Usar Number.isInteger(event.exit_code) ? `exit ${event.exit_code}` : 'completed'.".into(),
                }],
                motivo_motor: Some("TESTS_FAILED".into()),
            }),
        }],
        veredicto: VeredictoMision {
            estado: "FAILED".into(),
            verificado: false,
            motivo: "TESTS_FAILED".into(),
            explicacion: "Las pruebas deterministas fallaron (30/32 aprobadas, exit 1) y el Auditor emitió REPAIR. Fiber no consultó a Castor porque el fallo fue una AssertionError de lógica.".into(),
        },
        recibos: vec![mision_verified.recibos[0].clone(), mision_verified.recibos[1].clone()],
        castor: InfoCastorMision {
            habilitado: true,
            consultado: false,
            consultas: vec![ConsultaCastor {
                ciclo: 1,
                consultado: false,
                motivo: "falla_de_logica".into(),
                consulta: None,
                codigos_error: Vec::new(),
                frases_herramienta: Vec::new(),
                fuente_puntaje: None,
                umbral: 3.0,
                latencia_total_ms: 1,
                agregado_al_prompt: false,
                casos_evaluados: Vec::new(),
            }],
        },
        eventos: vec![
            EventoMision {
                id: 1,
                tipo: "run_started".into(),
                en: "2026-11-09T22:10:00.000Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Misión iniciada.".into(),
                detalle: None,
            },
            EventoMision {
                id: 2,
                tipo: "tests_completed".into(),
                en: "2026-11-09T22:16:10.000Z".into(),
                fase: Some("candidate-0".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Pruebas fallaron: 30/32 aprobadas, 2 fallos de aserción.".into(),
                detalle: None,
            },
            EventoMision {
                id: 3,
                tipo: "castor_consulted".into(),
                en: "2026-11-09T22:16:40.000Z".into(),
                fase: Some("repair-1".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Fiber omitió consultar a Castor (motivo: falla_de_logica / AssertionError).".into(),
                detalle: None,
            },
            EventoMision {
                id: 4,
                tipo: "run_finished".into(),
                en: "2026-11-09T22:18:14.500Z".into(),
                fase: Some("complete".into()),
                agente: None,
                rol: None,
                ciclo: Some(1),
                resumen: "Veredicto del motor: FAILED (TESTS_FAILED).".into(),
                detalle: None,
            },
        ],
    };

    // 4. Misión BLOCKED (violación de alcance detectada por el motor)
    let mision_blocked = DetalleMision {
        resumen: ResumenMision {
            id: "9c0af7c9-5912-45b4-9446-2ef0a58c0cf8".into(),
            proyecto_id: "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b".into(),
            proyecto_nombre: "MVP-REAL-001 · Mission Control Insights".into(),
            modo: "mission".into(),
            estado: "BLOCKED".into(),
            veredicto: "BLOCKED".into(),
            motivo_veredicto: Some("SCOPE_VIOLATION".into()),
            objetivo: objetivo_006.into(),
            iniciado_en: "2026-11-09T21:05:10.000Z".into(),
            finalizado_en: Some("2026-11-09T21:09:42.000Z".into()),
            duracion_ms: Some(272_000),
            supervisor: "claude".into(),
            implementadores: vec!["codex".into(), "antigravity".into()],
            auditor: "claude".into(),
            invocaciones_proveedor: 3,
            presupuesto_invocaciones: 10,
            ciclos_completados: 1,
            castor_consultado: false,
            candidato_sha: None,
        },
        base_commit: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
        ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo".into(),
        comando_pruebas: "npm test (node --test)".into(),
        manifest_sha256: "b9723d26228a9c70f570214d873da9ed814cfc1d356036224cee5e6e1cfc08e8".into(),
        objective_sha256: "5b8ef7f80bf4af1c348c214ca96cfe77f53cb600e30e55864dbdbb33026b06f3".into(),
        asignaciones: mision_verified.asignaciones.clone(),
        notas_integracion: Some("Bloqueada por el motor al detectar archivos fuera del write_scope autorizado en S0.".into()),
        archivos_modificados: vec![
            "src/mission-control-events.js".into(),
            "package.json".into(),
        ],
        violaciones_alcance: vec![
            "package.json (modificado fuera del write_scope de codex-events)".into(),
        ],
        ciclos: vec![CicloMision {
            ciclo: 0,
            candidato: CandidatoCiclo {
                candidate_sha: "0000000000000000000000000000000000000000".into(),
                base_sha: "caec839121f9b42d26e71f454929ef7ea3673f12".into(),
                branch: "task/task-9c0af7c9-candidate-0".into(),
                manifest_sha256: "0000000000000000000000000000000000000000000000000000000000000000".into(),
                diff_sha256: "0000000000000000000000000000000000000000000000000000000000000000".into(),
                inmutable: false,
                alcance_limpio: false,
                violaciones_alcance: vec![
                    "package.json (modificado fuera del write_scope de codex-events)".into(),
                ],
                archivos: Vec::new(),
                diff_extracto: None,
            },
            pruebas: ResultadoPruebasCiclo {
                comando: "/usr/local/bin/node --test".into(),
                contrato: "npm test (node --test)".into(),
                exit_code: -1,
                total: 0,
                aprobadas: 0,
                falladas: 0,
                duracion_ms: 0,
                terminacion_confirmada: true,
                procesos_huerfanos: false,
                cola_salida: "Pruebas omitidas por violación de alcance.".into(),
            },
            auditoria: None,
        }],
        veredicto: VeredictoMision {
            estado: "BLOCKED".into(),
            verificado: false,
            motivo: "SCOPE_VIOLATION".into(),
            explicacion: "El motor bloqueó la misión porque un implementador modificó 'package.json', que está fuera del write_scope fijado en S0.".into(),
        },
        recibos: vec![mision_verified.recibos[0].clone(), mision_verified.recibos[1].clone()],
        castor: InfoCastorMision {
            habilitado: false,
            consultado: false,
            consultas: Vec::new(),
        },
        eventos: vec![
            EventoMision {
                id: 1,
                tipo: "run_started".into(),
                en: "2026-11-09T21:05:10.000Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Misión iniciada.".into(),
                detalle: None,
            },
            EventoMision {
                id: 2,
                tipo: "scope_checked".into(),
                en: "2026-11-09T21:09:40.000Z".into(),
                fase: Some("candidate-0".into()),
                agente: Some("codex".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "Violación de alcance detectada: package.json fuera de write_scope.".into(),
                detalle: None,
            },
            EventoMision {
                id: 3,
                tipo: "run_finished".into(),
                en: "2026-11-09T21:09:42.000Z".into(),
                fase: Some("complete".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Veredicto del motor: BLOCKED (SCOPE_VIOLATION).".into(),
                detalle: None,
            },
        ],
    };

    // 5. Misión en curso (RUNNING) en el segundo proyecto
    let mision_running = DetalleMision {
        resumen: ResumenMision {
            id: "f18d40a2-6c19-4810-9a22-510d8e4b9001".into(),
            proyecto_id: "project-c41a08e2-119b-4a01-8c33-0f82d91bc210".into(),
            proyecto_nombre: "Weir Sandbox · Adaptador de Eventos".into(),
            modo: "mission".into(),
            estado: "RUNNING".into(),
            veredicto: "EN_CURSO".into(),
            motivo_veredicto: Some("IMPLEMENTATION_IN_PROGRESS".into()),
            objetivo: "Implementar src/live-run-adapter.js y tests/live-run-adapter.test.js para normalizar eventos de corridas activas sin modificar archivos existentes.".into(),
            iniciado_en: "2026-11-10T01:10:00.000Z".into(),
            finalizado_en: None,
            duracion_ms: None,
            supervisor: "claude".into(),
            implementadores: vec!["codex".into(), "antigravity".into()],
            auditor: "claude".into(),
            invocaciones_proveedor: 2,
            presupuesto_invocaciones: 10,
            ciclos_completados: 0,
            castor_consultado: false,
            candidato_sha: None,
        },
        base_commit: "57e9176429aa09f0c229bc1449a80e9911d4a021".into(),
        ruta_repo: "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-c41a08e2-119b-4a01-8c33-0f82d91bc210/repo".into(),
        comando_pruebas: "npm test (node --test)".into(),
        manifest_sha256: "e4112233445566778899aabbccddeeff00112233445566778899aabbccddeeff".into(),
        objective_sha256: "f5112233445566778899aabbccddeeff00112233445566778899aabbccddeeff".into(),
        asignaciones: vec![
            AsignacionS0 {
                id: "codex-adapter".into(),
                agent: "codex".into(),
                write_scope: vec!["src/live-run-adapter.js".into()],
                instructions: Some("Exportar adaptLiveRun(events) desde src/live-run-adapter.js.".into()),
            },
            AsignacionS0 {
                id: "antigravity-adapter-tests".into(),
                agent: "antigravity".into(),
                write_scope: vec!["tests/live-run-adapter.test.js".into()],
                instructions: Some("Cubrir casos de eventos en curso, completados y vacíos con node:test.".into()),
            },
        ],
        notas_integracion: Some("En ejecución: codex completó su worktree; esperando a antigravity.".into()),
        archivos_modificados: vec!["src/live-run-adapter.js".into()],
        violaciones_alcance: Vec::new(),
        ciclos: Vec::new(),
        veredicto: VeredictoMision {
            estado: "EN_CURSO".into(),
            verificado: false,
            motivo: "IMPLEMENTATION_IN_PROGRESS".into(),
            explicacion: "La misión está en fase de implementación (worktree de antigravity activo).".into(),
        },
        recibos: vec![
            mision_verified.recibos[0].clone(),
            mision_verified.recibos[1].clone(),
        ],
        castor: InfoCastorMision {
            habilitado: false,
            consultado: false,
            consultas: Vec::new(),
        },
        eventos: vec![
            EventoMision {
                id: 1,
                tipo: "run_started".into(),
                en: "2026-11-10T01:10:00.000Z".into(),
                fase: Some("preflight".into()),
                agente: None,
                rol: None,
                ciclo: Some(0),
                resumen: "Misión iniciada.".into(),
                detalle: None,
            },
            EventoMision {
                id: 2,
                tipo: "mission_planned".into(),
                en: "2026-11-10T01:10:35.000Z".into(),
                fase: Some("planning".into()),
                agente: Some("claude".into()),
                rol: Some("supervisor".into()),
                ciclo: Some(0),
                resumen: "Plan del Supervisor validado.".into(),
                detalle: None,
            },
            EventoMision {
                id: 3,
                tipo: "provider_completed".into(),
                en: "2026-11-10T01:11:20.000Z".into(),
                fase: Some("implementation".into()),
                agente: Some("codex".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "codex terminó su worktree (exit 0).".into(),
                detalle: None,
            },
            EventoMision {
                id: 4,
                tipo: "provider_started".into(),
                en: "2026-11-10T01:11:21.000Z".into(),
                fase: Some("implementation".into()),
                agente: Some("antigravity".into()),
                rol: Some("implementer".into()),
                ciclo: Some(0),
                resumen: "antigravity ejecutándose en su worktree aislado...".into(),
                detalle: None,
            },
        ],
    };

    vec![
        mision_verified,
        mision_castor_repair,
        mision_failed,
        mision_blocked,
        mision_running,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prueba_token_envia_bearer_y_distingue_estados() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        for (code, esperado) in [(401, "pide cuenta"), (403, "revocada"), (200, "")] {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("http://{}", listener.local_addr().unwrap());
            let server = std::thread::spawn(move || {
                let (mut socket, _) = listener.accept().unwrap();
                let mut bytes = [0; 2048];
                let n = socket.read(&mut bytes).unwrap();
                let request = String::from_utf8_lossy(&bytes[..n]);
                assert!(
                    request.contains("Authorization: Bearer secreto-prueba")
                        || request.contains("authorization: Bearer secreto-prueba")
                );
                socket
                    .write_all(
                        format!("HTTP/1.1 {code} Test\r\nContent-Length: 2\r\n\r\n{{}}").as_bytes(),
                    )
                    .unwrap();
            });
            let result = MockFiberBackend::new()
                .probar_token_castor(&url, "secreto-prueba")
                .unwrap();
            assert_eq!(result.disponible, code == 200);
            assert!(result.error.as_deref().unwrap_or("").contains(esperado));
            server.join().unwrap();
        }
    }

    #[test]
    fn error_castor_muestra_url_configurada() {
        let url = "http://127.0.0.1:1";
        let (estado, _) = consultar_salud_castor(url, Duration::from_millis(100));
        assert_eq!(estado.url, url);
        assert!(estado.detalle.contains(url), "{}", estado.detalle);
    }
    use std::net::TcpListener;
    use std::thread;

    const MANIFIESTO_VALIDO: &str = r#"{
      "schema": "orchestor.e2e-manifest/v1",
      "mode": "mission",
      "project": {
        "id": "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b",
        "repo": "/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo",
        "base_commit": "caec839121f9b42d26e71f454929ef7ea3673f12",
        "test_command": "npm test (node --test)"
      },
      "objective": "Implementar src/mission-control-events.js y src/run-insights.js con sus pruebas deterministas en node:test.",
      "assignments": [
        {
          "id": "codex-events",
          "agent": "codex",
          "write_scope": [
            "src/mission-control-events.js",
            "tests/mission-control-events.test.js"
          ]
        },
        {
          "id": "antigravity-insights",
          "agent": "antigravity",
          "write_scope": [
            "src/run-insights.js",
            "tests/run-insights.test.js"
          ]
        }
      ],
      "budget": {
        "max_provider_invocations": 10,
        "max_repairs": 2,
        "timeout_per_invocation_ms": 900000
      }
    }"#;

    #[test]
    fn valida_manifiesto_s0_correcto() {
        let res = validar_manifiesto_s0(MANIFIESTO_VALIDO);
        assert!(res.valido, "Errores inesperados: {:?}", res.errores);
        let resumen = res.resumen.expect("Debe incluir resumen");
        assert_eq!(
            resumen.proyecto_id,
            "project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b"
        );
        assert_eq!(resumen.asignaciones.len(), 2);
        assert_eq!(resumen.presupuesto.presupuesto_calculado, 10);
    }

    #[test]
    fn rechaza_manifiesto_con_comodines_o_solapamiento_o_presupuesto_invalido() {
        let con_comodin = MANIFIESTO_VALIDO.replace("src/run-insights.js", "src/**");
        let res_comodin = validar_manifiesto_s0(&con_comodin);
        assert!(!res_comodin.valido);
        assert!(res_comodin
            .errores
            .iter()
            .any(|e| e.contains("Ruta no permitida")));

        let con_solapamiento =
            MANIFIESTO_VALIDO.replace("src/run-insights.js", "src/mission-control-events.js");
        let res_solapado = validar_manifiesto_s0(&con_solapamiento);
        assert!(!res_solapado.valido);
        assert!(res_solapado.errores.iter().any(|e| e.contains("solapado")));

        let con_repairs_excesivos =
            MANIFIESTO_VALIDO.replace("\"max_repairs\": 2", "\"max_repairs\": 5");
        let res_repairs = validar_manifiesto_s0(&con_repairs_excesivos);
        assert!(!res_repairs.valido);
        assert!(res_repairs
            .errores
            .iter()
            .any(|e| e.contains("max_repairs")));
    }

    #[test]
    fn backend_lista_proyectos_y_misiones_con_todos_los_estados() {
        let backend =
            MockFiberBackend::with_castor_url("http://127.0.0.1:1", Duration::from_millis(100));
        let proyectos = backend.listar_proyectos().unwrap();
        assert_eq!(proyectos.len(), 2);

        let misiones = backend.listar_misiones(None).unwrap();
        assert!(misiones.len() >= 5);
        let estados: HashSet<String> = misiones.iter().map(|m| m.estado.clone()).collect();
        assert!(estados.contains("VERIFIED"));
        assert!(estados.contains("FAILED"));
        assert!(estados.contains("BLOCKED"));
        assert!(estados.contains("RUNNING"));

        // Filtrado por proyecto
        let misiones_p2 = backend
            .listar_misiones(Some("project-c41a08e2-119b-4a01-8c33-0f82d91bc210"))
            .unwrap();
        assert_eq!(misiones_p2.len(), 1);
        assert_eq!(misiones_p2[0].estado, "RUNNING");
    }

    #[test]
    fn backend_detalle_creacion_y_cancelacion_de_mision() {
        let backend =
            MockFiberBackend::with_castor_url("http://127.0.0.1:1", Duration::from_millis(100));

        // Detalle de misión con Castor consultado
        let detalle = backend
            .detalle_mision("0e0a32fb-bafa-4469-a771-da37b2460fac")
            .unwrap();
        assert!(detalle.castor.consultado);
        assert_eq!(detalle.ciclos.len(), 2);
        assert_eq!(detalle.veredicto.estado, "VERIFIED");

        // Crear nueva misión válida
        let creada = backend.crear_mision(MANIFIESTO_VALIDO).unwrap();
        assert_eq!(creada.resumen.estado, "RUNNING");
        assert_eq!(creada.asignaciones.len(), 2);

        // Cancelar la misión recién creada: nunca queda VERIFIED
        let cancelada = backend.cancelar_mision(&creada.resumen.id).unwrap();
        assert_eq!(cancelada.resumen.estado, "CANCELLED");
        assert_ne!(cancelada.veredicto.estado, "VERIFIED");
        assert!(!cancelada.veredicto.verificado);
    }

    fn responder_salud_unica(body: &'static str) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut reader = BufReader::new(&mut stream);
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0
                        || line == "\r\n"
                        || line == "\n"
                    {
                        break;
                    }
                }
                let _ = write!(
                    stream,
                    "HTTP/1.0 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.flush();
            }
        });
        (format!("http://{addr}"), handle)
    }

    #[test]
    fn salud_castor_ok_degradado_y_caido() {
        // 1. Castor OK + PC OK
        let (url_ok, handle_ok) = responder_salud_unica(
            r#"{"estado":"ok","version":"32e3c33","base":{"casos":5180,"vectores":5180,"cobertura":"5180/5180","modelo":"bge-m3"},"ollama":{"url":"http://192.168.1.145:11434","disponible":true,"modelo_descargado":true,"latencia_ms":12.4},"reranker":{"url":"http://192.168.1.145:11435/v1/rerank","disponible":true,"latencia_ms":8.1}}"#,
        );
        let backend_ok = MockFiberBackend::with_castor_url(&url_ok, Duration::from_millis(500));
        let estado_ok = backend_ok.estado_servicios().unwrap();
        assert_eq!(estado_ok.castor.estado, "ok");
        assert_eq!(estado_ok.castor.casos, Some(5180));
        assert!(estado_ok.pc.accesible);
        assert!(estado_ok.pc.ollama.disponible);
        assert!(estado_ok.pc.reranker.disponible);
        handle_ok.join().unwrap();

        // 2. Castor Degradado (reranker caído)
        let (url_deg, handle_deg) = responder_salud_unica(
            r#"{"estado":"ok","version":"32e3c33","base":{"casos":5180,"cobertura":"5180/5180"},"ollama":{"disponible":true},"reranker":{"disponible":false}}"#,
        );
        let backend_deg = MockFiberBackend::with_castor_url(&url_deg, Duration::from_millis(500));
        let estado_deg = backend_deg.estado_servicios().unwrap();
        assert_eq!(estado_deg.castor.estado, "degradado");
        assert!(estado_deg.pc.ollama.disponible);
        assert!(!estado_deg.pc.reranker.disponible);
        handle_deg.join().unwrap();

        // 3. Castor Caído
        let backend_caido =
            MockFiberBackend::with_castor_url("http://127.0.0.1:1", Duration::from_millis(100));
        let estado_caido = backend_caido.estado_servicios().unwrap();
        assert_eq!(estado_caido.castor.estado, "caido");
        assert!(!estado_caido.pc.accesible);
    }

    #[test]
    fn valida_manifiestos_reales_de_evidence_mvp_real() {
        let m006 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_006.json");
        let res_006 = validar_manifiesto_s0(m006);
        assert!(res_006.valido, "006 debe ser válido: {:?}", res_006.errores);

        let m001 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_001.json");
        let res_001 = validar_manifiesto_s0(m001);
        assert!(res_001.valido, "001 debe ser válido: {:?}", res_001.errores);

        // 005 fue reemplazado por 006 porque su objetivo tenía 1406 caracteres (> 1200)
        let m005 = include_str!("../../../evidence-mvp-real/E2E_MANIFEST_005.json");
        let res_005 = validar_manifiesto_s0(m005);
        assert!(
            !res_005.valido,
            "005 debe rechazarse por objetivo > 1200 caracteres"
        );
    }

    #[test]
    fn errores_tipados_y_configuracion_puente_castor() {
        let backend =
            MockFiberBackend::with_castor_url("http://127.0.0.1:1", Duration::from_millis(100));

        assert_eq!(
            backend.detalle_mision("inexistente"),
            Err(BackendError::MisionNoEncontrada("inexistente".into()))
        );
        assert_eq!(
            backend.cancelar_mision("79e410c6-3911-4f36-b9bd-1e907fc8e723"),
            Err(BackendError::MisionNoActiva(
                "79e410c6-3911-4f36-b9bd-1e907fc8e723".into()
            ))
        );
        assert!(matches!(
            backend.crear_mision("{mal"),
            Err(BackendError::ManifiestoInvalido(_))
        ));

        let inicial = backend.estado_servicios().unwrap();
        assert!(!inicial.motor.puente_castor);
        let encendido = backend.configurar_puente_castor(true).unwrap();
        assert!(encendido.motor.puente_castor);
        let apagado = backend.configurar_puente_castor(false).unwrap();
        assert!(!apagado.motor.puente_castor);
    }
}
