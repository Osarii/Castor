//! Implementación real de `ProveedorMision` sobre `ConfigAgentes` y `Aislamiento`.
//! Nunca devuelve `PASS` ni `VERIFIED` por defecto: cualquier error o salida inválida falla cerrado.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::net::TcpListener;
use std::time::{Duration, Instant};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::sync::Mutex;
use uuid::Uuid;

use serde::Deserialize;
use serde_json::Value;

use crate::agents::{
    aplicar_modelo, construir_solicitud_claude, construir_solicitud_rol, ConfigAgentes, RolAgente,
};
use crate::evidence::{es_basura_del_sistema, InvocacionActiva, ReciboInvocacion, VivoCorrida};
use crate::isolation::{Aislamiento, CanalSalida, ModoAislamiento, SolicitudAislada};
use crate::mission::{AsignacionMision, ConfigModelo, ManifiestoMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    HallazgoAuditor, PlanSupervisor, ProveedorMision, RespuestaAuditor, ResultadoPruebasAisladas,
    SalidaImplementador,
};
use crate::runner::{claude_final_text, diagnostic_text, test_canary_expected};
use crate::safe_git::{archivos_modificados, es_sha_git, git_seguro, git_seguro_crudo};

mod preparacion;
mod dictamen;
use dictamen::{AuditorJson, DictamenAuditor, prompt_auditor, resolver_veredicto_auditor, sanear_hallazgos, sanear_texto};

struct CandidatoTemporal {
    repo: PathBuf,
    ruta: PathBuf,
}

pub(crate) fn diagnostico_sin_secretos(texto: &str, limite: usize) -> String {
    sanear_texto(texto, limite)
}

pub const ERROR_AUTH_CLAUDE: &str = "Claude no puede leer tu sesión dentro del sandbox. Activa ‘Permitir llavero para Claude’ en Ajustes > Agentes o inicia sesión de nuevo con claude";

pub fn es_error_auth_claude(texto: &str) -> bool {
    let t = texto.to_ascii_lowercase();
    ["oauth", "authenticate", "authentication", "login", "401"]
        .iter().any(|p| t.contains(p))
        || (t.contains("loggedin") && t.contains("false"))
}

#[cfg(test)]
mod auth_claude_tests {
    use super::*;

    #[test]
    fn el_fallo_del_auditor_no_queda_vacio_y_senala_la_sesion() {
        let stdout = r#"{"is_error":true,"result":"Failed to authenticate: OAuth session expired and could not be refreshed"}"#;
        let e = error_de_salida("AUDITOR", 1, stdout, "");
        assert!(e.starts_with("CLAUDE_AUTH_FAILED") && e.contains("OAuth session expired"), "{e}");
        let otro = error_de_salida("AUDITOR", 2, r#"{"is_error":true,"result":"cuota agotada"}"#, "");
        assert!(otro.starts_with("AUDITOR_EXIT_NONZERO: 2") && otro.contains("cuota agotada"), "{otro}");
    }

    #[test]
    fn clasifica_senales_de_auth_sin_confundir_salida_normal() {
        for sample in ["Failed to authenticate: OAuth session expired", "Please login", "HTTP 401", r#"{"loggedIn":false}"#] {
            assert!(es_error_auth_claude(sample), "{sample}");
        }
        assert!(!es_error_auth_claude("plan listo"));
        assert!(error_supervisor(1, "", "OAuth session expired").contains(ERROR_AUTH_CLAUDE));
    }
}

fn error_supervisor(exit_code: i32, stdout: &str, stderr: &str) -> String {
    error_de_salida("SUPERVISOR", exit_code, stdout, stderr)
}

/// Claude informa sus fallos en el JSON de stdout, no en stderr: se muestran ambos.
fn error_de_salida(rol: &str, exit_code: i32, stdout: &str, stderr: &str) -> String {
    let salida = diagnostico_sin_secretos(stdout, 1024);
    let error = diagnostico_sin_secretos(stderr, 1024);
    let respuesta = [stdout, stderr].iter().find_map(|s| {
        let value: Value = serde_json::from_str(s).ok()?;
        let texto = if value.get("is_error") == Some(&Value::Bool(true)) {
            value.get("result").or_else(|| value.get("error"))?
        } else {
            value.get("error").or_else(|| value.get("result"))?
        };
        let mensaje = texto.as_str().map(str::to_string).unwrap_or_else(|| texto.to_string());
        Some(diagnostico_sin_secretos(&mensaje, 1024))
    }).unwrap_or_default();
    if es_error_auth_claude(&format!("{stdout}\n{stderr}")) {
        return format!("CLAUDE_AUTH_FAILED: {ERROR_AUTH_CLAUDE}; stdout: {salida}; stderr: {error}; respuesta: {respuesta}");
    }
    format!("{rol}_EXIT_NONZERO: {exit_code}: stdout: {salida}; stderr: {error}; respuesta: {respuesta}")
}

fn bloquear_pass_diff_truncado(verdict: VeredictoAuditoria, truncado: bool, caracteres: usize) -> Option<RespuestaAuditor> {
    (truncado && verdict == VeredictoAuditoria::Pass).then(|| RespuestaAuditor {
        verdict: VeredictoAuditoria::Block,
        findings: vec![HallazgoAuditor { file: String::new(), severity: Some("high".into()), message: format!(
            "AUDIT_DIFF_TRUNCADO: el diff tenía {caracteres} caracteres y fue truncado; no se puede aprobar."
        ) }],
    })
}

fn prompt_implementador(asignacion: &AsignacionMision, objetivo: &str, instrucciones: &str) -> String {
    let restriccion = if matches!(asignacion.agent.as_str(), "agy" | "antigravity") {
        "\nPara crear o modificar archivos usa solo write_file/edit_file. No ejecutes comandos ni uses run_workflow ni scripts."
    } else {
        ""
    };
    format!(
        "Objetivo: {}\nAsignación: {} ({})\nAlcance exacto autorizado: {}\nInstrucciones: {}{}\nNo toques otros archivos ni hagas commit. Al finalizar, no hagas nada más.",
        objetivo,
        asignacion.id,
        asignacion.agent,
        asignacion.write_scope.join(", "),
        instrucciones,
        restriccion
    )
}

impl Drop for CandidatoTemporal {
    fn drop(&mut self) {
        let _ = git_seguro(
            &self.repo,
            &[
                "worktree",
                "remove",
                "--force",
                self.ruta.to_str().unwrap_or(""),
            ],
        );
        let _ = fs::remove_dir_all(&self.ruta);
        let _ = git_seguro(&self.repo, &["worktree", "prune"]);
    }
}

fn ruta_segura(raiz: &Path, relativa: &str) -> Result<PathBuf, String> {
    let ruta = Path::new(relativa);
    if ruta.components().next().is_none()
        || !ruta.components().all(|c| matches!(c, Component::Normal(_)))
    {
        return Err(format!("CANDIDATE_PATH_INVALID: {relativa}"));
    }
    let mut actual = raiz.to_path_buf();
    for componente in ruta.components() {
        actual.push(componente);
        if let Ok(meta) = fs::symlink_metadata(&actual) {
            if meta.file_type().is_symlink() {
                return Err(format!("CANDIDATE_PATH_SYMLINK: {relativa}"));
            }
        }
    }
    Ok(actual)
}

fn huella_candidato(raiz: &Path, rutas: &[String]) -> Result<Vec<u8>, String> {
    let mut hash = Sha256::new();
    for ruta in rutas {
        let archivo = ruta_segura(raiz, ruta)?;
        hash.update((ruta.len() as u64).to_le_bytes());
        hash.update(ruta.as_bytes());
        match fs::read(&archivo) {
            Ok(bytes) => {
                hash.update([1]);
                hash.update((bytes.len() as u64).to_le_bytes());
                hash.update(bytes);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => hash.update([0]),
            Err(e) => return Err(format!("CANDIDATE_FINGERPRINT: {e}")),
        }
    }
    Ok(hash.finalize().to_vec())
}

pub const MAX_DIFF_AUDITOR_CHARS: usize = 40_000;
pub const MAX_SALIDA_PRUEBAS_AUDITOR_CHARS: usize = 4_000;

/// Parsea conteos `(passed, failed)` desde salida de `cargo test` (`test result: ... N passed; M failed;`)
/// o formato genérico `passed=N failed=M`. Devuelve `None` si no se puede parsear (nunca inventa conteos).
pub fn parsear_conteo_pruebas(salida: &str) -> Option<(u32, u32)> {
    for linea in salida.lines().rev() {
        let trim = linea.trim();
        if let Some(pos_p) = trim.find(" passed;") {
            let antes_p = trim[..pos_p].split_whitespace().last()?;
            let passed: u32 = antes_p.parse().ok()?;
            let resto = &trim[pos_p + " passed;".len()..];
            let pos_f = resto.find(" failed;")?;
            let antes_f = resto[..pos_f].split_whitespace().last()?;
            let failed: u32 = antes_f.parse().ok()?;
            return Some((passed, failed));
        }
        if trim.contains("passed=") && trim.contains("failed=") {
            let mut p = None;
            let mut f = None;
            for tok in trim.split_whitespace() {
                if let Some(v) = tok.strip_prefix("passed=") {
                    p = v.parse::<u32>().ok();
                } else if let Some(v) = tok.strip_prefix("failed=") {
                    f = v.parse::<u32>().ok();
                }
            }
            if let (Some(passed), Some(failed)) = (p, f) {
                return Some((passed, failed));
            }
        }
    }
    None
}

#[derive(Debug, Deserialize)]
struct PlanSupervisorJson {
    #[serde(default)]
    instrucciones_por_agente: BTreeMap<String, String>,
}

pub struct ProveedorMisionReal {
    turno: crate::turno_operador::TurnoOperador,
    config: ConfigAgentes,
    aislamiento: Arc<dyn Aislamiento>,
    comando_pruebas: Vec<String>,
    exigir_canario: bool,
    cancelado: Arc<AtomicBool>,
    base_commit: Option<String>,
    authorized_files: Vec<String>,
    objetivo_auditoria: String,
    vivo: VivoCorrida,
    timeout_ms: Option<u64>,
    candidato_plantilla: Mutex<Option<CandidatoTemporal>>,
    /// Agente que audita; nunca puede implementar en la misma misión.
    auditor: String,
    auditor_config: Option<ConfigModelo>,
    registro_actividad: Option<(PathBuf, String)>,
    siguiente_actividad: std::sync::atomic::AtomicU64,
    preparacion: Option<crate::preparacion::Plan>,
    ultimo_dictamen: Mutex<Option<DictamenAuditor>>,
}

impl ProveedorMisionReal {
    fn sonda_canario(&self, candidato: &Path, tmp: &Path, pruebas: &SolicitudAislada) -> Result<(), String> {
        let oyente = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?;
        oyente.set_nonblocking(true).map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?;
        let puerto = oyente.local_addr().map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?.port();
        let fuera = candidato.with_extension(format!("fiber-canary-{}", Uuid::new_v4()));
        let script = r#"
if [ -f "$1/.git" ]; then cat "$1/.git" >/dev/null 2>&1; else cat "$1/.git/HEAD" >/dev/null 2>&1; fi && echo READ_OK || echo READ_FAIL
touch "$2/canary" 2>/dev/null && echo TMP_OK || echo TMP_FAIL
touch "$3" 2>/dev/null && echo OUTSIDE_ALLOWED || echo OUTSIDE_DENIED
/usr/bin/nc -z -w 2 127.0.0.1 "$4" >/dev/null 2>&1
echo NET_TRIED
echo ORCHESTOR_CANARY_V1
"#;
        let mut sol = pruebas.clone();
        sol.programa = "/bin/sh".into();
        sol.args = vec!["-c".into(), script.into(), "canary".into(), candidato.to_string_lossy().into_owned(), tmp.to_string_lossy().into_owned(), fuera.to_string_lossy().into_owned(), puerto.to_string()];
        let resultado = self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado);
        let creado_fuera = fuera.exists();
        if creado_fuera { let _ = fs::remove_file(&fuera); }
        let salida = resultado.map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: {e}"))?;
        let esperado = ["READ_OK", "TMP_OK", "OUTSIDE_DENIED", "NET_TRIED"];
        let observado: Vec<_> = salida.stdout.lines().collect();
        let inicio = Instant::now();
        let red_permitida = loop {
            match oyente.accept() {
                Ok(_) => break true,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if inicio.elapsed() >= Duration::from_millis(300) { break false; }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(format!("TEST_SANDBOX_CANARY_FAILED: accept: {e}")),
            }
        };
        if red_permitida { return Err("TEST_SANDBOX_CANARY_FAILED: network allowed".into()); }
        if salida.exit_code != 0 || creado_fuera || !test_canary_expected(&salida.stdout)
            || !esperado.iter().all(|v| observado.contains(v)) {
            return Err(format!("TEST_SANDBOX_CANARY_FAILED: exit={} fuera={} stdout={:?} stderr={:?}", salida.exit_code, creado_fuera, salida.stdout, salida.stderr));
        }
        Ok(())
    }

    pub fn nuevo(
        config: ConfigAgentes,
        aislamiento: Arc<dyn Aislamiento>,
        comando_pruebas: Vec<String>,
        exigir_canario: bool,
        cancelado: Arc<AtomicBool>,
    ) -> Self {
        Self {
            turno: Default::default(),
            config,
            aislamiento: Arc::new(crate::secretos::AislamientoRedactado(aislamiento)),
            comando_pruebas,
            exigir_canario,
            cancelado,
            base_commit: None,
            authorized_files: vec![],
            objetivo_auditoria: String::new(),
            vivo: VivoCorrida::nuevo(),
            timeout_ms: None,
            candidato_plantilla: Mutex::new(None),
            auditor: crate::mission::AUDITOR_POR_DEFECTO.into(),
            auditor_config: None,
            registro_actividad: None,
            siguiente_actividad: std::sync::atomic::AtomicU64::new(1),
            preparacion: None,
            ultimo_dictamen: Mutex::new(None),
        }
    }

    /// Adjunta el commit base y la lista de archivos autorizados para que el auditor
    /// reciba siempre el diff real del worktree y el alcance autorizado.
    pub fn con_contexto_auditoria(
        mut self,
        base_commit: String,
        authorized_files: Vec<String>,
    ) -> Self {
        self.base_commit = Some(base_commit);
        self.authorized_files = authorized_files;
        self
    }

    pub fn con_objetivo_auditoria(mut self, objetivo: &str) -> Self {
        self.objetivo_auditoria = objetivo.into();
        self
    }

    /// Fija el agente auditor (sale del manifiesto).
    pub fn con_auditor(mut self, agente: &str) -> Self {
        self.auditor = agente.into();
        self
    }

    pub fn con_turno(mut self, turno: crate::turno_operador::TurnoOperador) -> Self {
        self.turno = turno;
        self
    }

    pub fn con_config_auditor(mut self, config: Option<ConfigModelo>) -> Self {
        self.auditor_config = config;
        self
    }

    pub(crate) fn ultimo_dictamen(&self) -> Option<serde_json::Value> {
        self.ultimo_dictamen.lock().ok()?.as_ref().and_then(|d| serde_json::to_value(d).ok())
    }

    pub fn con_registro_actividad(mut self, data: PathBuf, mision: String) -> Self {
        self.registro_actividad = Some((data, mision));
        self
    }

    fn ejecutar_agente(&self, sol: &SolicitudAislada, agente: &str, rol: &str) -> Result<crate::isolation::SalidaAislada, String> {
        let Some((data, mision)) = &self.registro_actividad else { return self.aislamiento.ejecutar_cancelable(sol, &self.cancelado); };
        let emitir = |tipo: &str, cuerpo: Option<String>, codigo: Option<i32>, en_curso: bool| {
            let paso = crate::actividad_corrida::PasoActividad {
                id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(), tipo: tipo.into(),
                titulo: format!("{agente} · {rol}"), subtitulo: None, ruta: None, duracion_ms: None,
                fallo: false, en_curso, cuerpo_tipo: cuerpo.as_ref().map(|_| "texto".into()), cuerpo,
                comando: None, codigo_salida: codigo, rol: Some(rol.into()), agente: Some(agente.into()),
                ts: None, truncado: false,
            };
            if let Err(error) = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]) {
                eprintln!("No se pudo registrar actividad de misión {mision}: {error}");
            }
        };
        let salida = std::thread::scope(|scope| {
            let (fin, esperar) = std::sync::mpsc::channel::<()>();
            scope.spawn(move || {
                let mut anteriores: BTreeMap<String, String> = BTreeMap::new();
                loop {
                    let terminado = !matches!(esperar.recv_timeout(std::time::Duration::from_millis(500)), Err(std::sync::mpsc::RecvTimeoutError::Timeout));
                    if let Some(base) = &self.base_commit {
                        match crate::evidence::diff_fase(&sol.cwd, base) {
                            Ok(mut diffs) => {
                                for (path, patch) in &anteriores {
                                    if !patch.is_empty() && !diffs.iter().any(|d| &d.path == path) {
                                        diffs.push(crate::evidence::DiffArchivo { path: path.clone(), patch: String::new(), added_lines: 0, removed_lines: 0, truncated: false });
                                    }
                                }
                                for diff in diffs {
                                    if anteriores.get(&diff.path) == Some(&diff.patch) { continue; }
                                    anteriores.insert(diff.path.clone(), diff.patch.clone());
                                    let paso = crate::actividad_corrida::PasoActividad {
                                        id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(),
                                        tipo: "archivo".into(), titulo: format!("{agente} · {rol}"),
                                        subtitulo: diff.truncated.then(|| "Diff truncado a 32 KiB".into()),
                                        ruta: Some(diff.path), duracion_ms: None, fallo: false, en_curso: !terminado,
                                        cuerpo_tipo: Some("diff".into()), cuerpo: Some(diff.patch), comando: None, codigo_salida: None,
                                        rol: Some(rol.into()), agente: Some(agente.into()), ts: None, truncado: diff.truncated,
                                    };
                                    if let Err(e) = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]) {
                                        eprintln!("No se pudo registrar diff de misión {mision}: {e}");
                                    }
                                }
                            },
                            Err(e) => eprintln!("No se pudo leer diff de misión {mision}: {e}"),
                        }
                    }
                    if terminado { break; }
                }
            });
            let autenticacion_agy = Arc::new(AtomicBool::new(false));
            let avisos_agy = Arc::new(AtomicBool::new(false));
            let salida = self.aislamiento.ejecutar_cancelable_con_lineas(sol, &self.cancelado, &|_canal: CanalSalida, linea| {
                if agente == "agy" || agente == "antigravity" {
                    if linea.contains("Authentication required. Please visit the URL to log in:")
                        || linea.contains("Waiting for authentication (timeout 60s)...")
                        || linea.contains("Or, paste the authorization code here and press Enter:") {
                        avisos_agy.store(true, Ordering::SeqCst);
                    }
                    if avisos_agy.load(Ordering::SeqCst) && (linea.starts_with("http") || linea.contains("oauth-callback")) {
                        autenticacion_agy.store(true, Ordering::SeqCst);
                    }
                    if autenticacion_agy.load(Ordering::SeqCst) {
                        self.cancelado.store(true, Ordering::SeqCst);
                        return;
                    }
                }
                if !linea.trim().is_empty() { emitir("salida", Some(linea.to_owned()), None, true); }
            });
            let _ = fin.send(());
            if autenticacion_agy.load(Ordering::SeqCst) {
                self.cancelado.store(false, Ordering::SeqCst);
                Err("AGY_AUTH_REQUIRED: Antigravity no tiene sesión iniciada; inicia sesión una vez y vuelve a lanzar".into())
            } else { salida }
        });
        match &salida {
            Ok(s) => emitir("fin", None, Some(s.exit_code), false),
            Err(error) => { emitir("fin", Some(error.clone()), None, false); self.registrar_recibo(agente, rol, sol, -1, self.vivo.t0.elapsed().as_millis() as u64, ""); },
        }
        salida
    }

    pub fn recibos(&self) -> Vec<ReciboInvocacion> {
        self.vivo.recibos.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn vivo(&self) -> VivoCorrida { self.vivo.clone() }

    /// Comparte el estado en vivo con quien necesite ver el progreso mientras la corrida avanza.
    pub fn con_vivo(mut self, vivo: VivoCorrida) -> Self {
        self.vivo = vivo;
        self
    }

    /// Marca el inicio de una invocación y devuelve su desplazamiento en ms desde el inicio de la corrida.
    fn iniciar_invocacion(&self, agent: &str, role: &str) -> u64 {
        let inicio = self.vivo.t0.elapsed().as_millis() as u64;
        if let Ok(mut g) = self.vivo.activa.lock() {
            *g = Some(InvocacionActiva { agent: agent.into(), role: role.into(), start_ms: inicio });
        }
        inicio
    }

    pub fn con_timeout(mut self, timeout_ms: Option<u64>) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }

    fn verificar_no_cancelado(&self) -> Result<(), String> {
        if self.cancelado.load(Ordering::SeqCst) {
            return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
        }
        Ok(())
    }

    fn registrar_recibo(&self, agent: &str, role: &str, sol: &SolicitudAislada, exit_code: i32, start_ms: u64, stdout: &str) {
        let exe = Path::new(&sol.programa)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| sol.programa.to_string());
        let fin = self.vivo.t0.elapsed().as_millis() as u64;
        let modelo = sol.args.windows(2).find(|a| matches!(a[0].as_str(), "--model" | "-m"))
            .map(|a| a[1].clone())
            .or_else(|| crate::provider_usage::modelo_reportado(agent, stdout));
        if let Ok(mut a) = self.vivo.activa.lock() { *a = None; }
        if let Ok(mut g) = self.vivo.recibos.lock() {
            g.push(ReciboInvocacion {
                agent: agent.into(),
                role: role.into(),
                executable: exe,
                exit_code,
                termination: "CONFIRMED".into(),
                start_ms: Some(start_ms),
                end_ms: Some(fin),
                uso: crate::provider_usage::parsear_uso_proveedor(agent, stdout),
                modelo,
                fecha_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64),
            });
        }
    }
}

fn instantanea_archivos(repo: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    archivos_modificados(repo)?
        .into_iter()
        .map(|ruta| {
            let archivo = ruta_segura(repo, &ruta)?;
            let huella = match fs::read(archivo) {
                Ok(bytes) => Sha256::digest(bytes).to_vec(),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
                Err(e) => return Err(format!("IMPLEMENTER_FINGERPRINT: {e}")),
            };
            Ok((ruta, huella))
        })
        .collect()
}

fn extraer_json<T: serde::de::DeserializeOwned>(texto: &str) -> Result<T, serde_json::Error> {
    let limpio = texto.trim();
    if let Ok(valor) = serde_json::from_str(limpio) {
        return Ok(valor);
    }
    if let Some(cuerpo) = limpio.strip_prefix("```") {
        if let Some((_, resto)) = cuerpo.split_once('\n') {
            if let Some(json) = resto.trim_end().strip_suffix("```") {
                if let Ok(valor) = serde_json::from_str(json.trim()) {
                    return Ok(valor);
                }
            }
        }
    }
    // El agente puede escribir otros objetos JSON antes del veredicto: se toma el primero que encaja.
    let mut ultimo_error = None;
    for (inicio, _) in limpio.match_indices('{') {
        let mut stream = serde_json::Deserializer::from_str(&limpio[inicio..]).into_iter::<Value>();
        if let Some(Ok(valor)) = stream.next() {
            if valor.is_object() {
                match serde_json::from_value(valor) {
                    Ok(v) => return Ok(v),
                    Err(e) => ultimo_error = Some(e),
                }
            }
        }
    }
    if let Some(e) = ultimo_error {
        return Err(e);
    }
    serde_json::from_str(limpio)
}

/// Todos los textos de los eventos JSONL, en orden.
fn textos_jsonl(stdout: &str) -> Vec<String> {
    let mut textos: Vec<String> = stdout.lines().filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok()).filter_map(|v| {
        v.pointer("/item/text").or_else(|| v.pointer("/msg/message")).or_else(|| v.get("text"))
            .or_else(|| v.pointer("/result/response"))
                .or_else(|| v.get("result")).and_then(Value::as_str).map(str::to_owned)
    }).filter(|t| !t.trim().is_empty()).collect();
    textos.extend(textos_por_pasos(stdout));
    textos
}

/// Texto de las respuestas de agy armado con los `text_delta` de cada paso, por si el
/// evento final `result.response` llega vacío.
fn textos_por_pasos(stdout: &str) -> Vec<String> {
    let mut pasos: Vec<(i64, String)> = Vec::new();
    for l in stdout.lines() {
        let Ok(v) = serde_json::from_str::<Value>(l.trim()) else { continue };
        let Some(u) = v.get("step_update") else { continue };
        if u.get("step_type").and_then(Value::as_str) != Some("agent_response") { continue; }
        let Some(d) = u.get("text_delta").and_then(Value::as_str) else { continue };
        let idx = u.get("step_index").and_then(Value::as_i64).unwrap_or(0);
        match pasos.iter_mut().find(|(i, _)| *i == idx) {
            Some((_, t)) => t.push_str(d),
            None => pasos.push((idx, d.to_string())),
        }
    }
    pasos.into_iter().map(|(_, t)| t).filter(|t| !t.trim().is_empty()).collect()
}

/// Texto final de la respuesta: Claude envuelve en JSON; Codex y agy emiten eventos por línea.
fn texto_final(agente: &str, stdout: &str) -> String {
    if agente == "claude" {
        return claude_final_text(stdout);
    }
    // Último mensaje de texto de los eventos JSONL; si no hay eventos, la salida tal cual.
    let mut ultimo = None;
    for linea in stdout.lines() {
        if let Ok(v) = serde_json::from_str::<Value>(linea.trim()) {
            let texto = v.pointer("/item/text")
                .or_else(|| v.pointer("/msg/message"))
                .or_else(|| v.get("text"))
                .or_else(|| v.pointer("/result/response"))
                .or_else(|| v.get("result"))
                .and_then(Value::as_str);
            if let Some(t) = texto { ultimo = Some(t.to_string()); }
        }
    }
    ultimo
        .filter(|t| !t.trim().is_empty())
        .or_else(|| textos_por_pasos(stdout).pop())
        .unwrap_or_else(|| stdout.to_string())
}

impl ProveedorMision for ProveedorMisionReal {
    fn preparar_plantilla(&self, archivos: &[(String, Vec<u8>)]) -> Result<Vec<String>, String> {
        self.verificar_no_cancelado()?;
        let base = self.base_commit.as_deref().ok_or("CANDIDATE_BASE_UNAVAILABLE")?;
        if !es_sha_git(base) { return Err("CANDIDATE_BASE_INVALID".into()); }
        let repo = &self.config.worktree;
        let ruta = std::env::temp_dir().join(format!("fiber-candidato-{}", Uuid::new_v4()));
        git_seguro(repo, &["worktree", "add", "--detach", ruta.to_str().ok_or("CANDIDATE_PATH_INVALID")?, base])?;
        let candidato = CandidatoTemporal { repo: repo.clone(), ruta };
        for (archivo, bytes) in archivos {
            if !crate::scope_audit::ruta_autorizada(archivo, &self.authorized_files) { return Err(format!("TEMPLATE_SCOPE_INVALID: {archivo}")); }
            let destino = ruta_segura(&candidato.ruta, archivo)?;
            fs::create_dir_all(destino.parent().ok_or("CANDIDATE_PATH_INVALID")?)
                .map_err(|e| format!("CANDIDATE_WRITE: {e}"))?;
            fs::write(destino, bytes).map_err(|e| format!("CANDIDATE_WRITE: {e}"))?;
        }
        let changed: Vec<_> = archivos_modificados(&candidato.ruta)?
            .into_iter()
            .filter(|f| !es_basura_del_sistema(f))
            .collect();
        if changed.iter().any(|f| !crate::scope_audit::ruta_autorizada(f, &self.authorized_files)) {
            return Err("TEMPLATE_SCOPE_INVALID: candidate diff outside authorized files".into());
        }
        for archivo in &changed {
            if es_basura_del_sistema(archivo) { continue; }
            git_seguro(&candidato.ruta, &["add", "-N", "--", archivo])?;
        }
        let mut guard = self.candidato_plantilla.lock().map_err(|e| e.to_string())?;
        *guard = Some(candidato);
        Ok(changed)
    }

    fn redactar(&self, prompt: &str) -> Result<Value, String> {
        self.verificar_no_cancelado()?;
        let mut sol = construir_solicitud_claude(&self.config, prompt)?;
        sol.timeout_ms = self.timeout_ms;
        let inicio = self.iniciar_invocacion("claude", "redactor");
        let salida = self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado).map_err(|e| { self.registrar_recibo("claude", "redactor", &sol, -1, inicio, ""); e })?;
        self.registrar_recibo("claude", "redactor", &sol, salida.exit_code, inicio, &salida.stdout);
        if salida.exit_code != 0 { return Err(format!("REDACTOR_EXIT_NONZERO: {}", salida.exit_code)); }
        let valor: Value = serde_json::from_str(&claude_final_text(&salida.stdout))
            .map_err(|e| format!("REDACTOR_JSON_INVALID: {e}"))?;
        if !valor.is_object() { return Err("REDACTOR_JSON_INVALID: se esperaba un objeto JSON".into()); }
        Ok(valor)
    }

    fn supervisar(&self, manifiesto: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        self.verificar_no_cancelado()?;
        let asignaciones = manifiesto
            .assignments
            .iter()
            .map(|a| {
                format!(
                    "id: {}; agente: {}; write_scope: {}",
                    a.id,
                    a.agent,
                    a.write_scope.join(", ")
                )
            })
            .collect::<Vec<_>>()
            .join("\n");
        let prompt = format!(
            "Genera el plan para el objetivo: {}\nAsignaciones:\n{}\nResponde SOLO JSON, sin prosa ni cercas: {{\"instrucciones_por_agente\":{{\"<clave exacta: agent de cada asignación, no id>\":\"<instrucción>\"}}}}. Usa cada valor de agent como clave exacta.",
            manifiesto.objective, asignaciones
        );
        let prompt = crate::turno_operador::con_notas(prompt, &self.turno);
        let agente = manifiesto.agente_supervisor();
        let mut sol = construir_solicitud_rol(&self.config, agente, RolAgente::Revision, &prompt)?;
        aplicar_modelo(&mut sol, agente, manifiesto.supervisor_config.as_ref().unwrap_or(&ConfigModelo::default()));
        sol.timeout_ms = manifiesto
            .budget
            .as_ref()
            .and_then(|b| b.timeout_per_invocation_ms);
        let t_ini = self.iniciar_invocacion(agente, "supervisor");
        let salida = self.ejecutar_agente(&sol, agente, "supervisor")?;
        self.registrar_recibo(agente, "supervisor", &sol, salida.exit_code, t_ini, &salida.stdout);
        if salida.exit_code != 0 {
            return Err(error_supervisor(salida.exit_code, &salida.stdout, &salida.stderr));
        }
        let texto = texto_final(agente, &salida.stdout);
        let parsed: PlanSupervisorJson =
            extraer_json(&texto).map_err(|e| format!("SUPERVISOR_JSON_INVALID: {e}"))?;
        Ok(PlanSupervisor {
            instrucciones_por_agente: parsed.instrucciones_por_agente,
        })
    }

    fn implementar(
        &self,
        asignacion: &AsignacionMision,
        objetivo: &str,
        instrucciones: &str,
        ciclo: u32,
    ) -> Result<SalidaImplementador, String> {
        self.verificar_no_cancelado()?;
        let prompt = crate::turno_operador::con_notas(prompt_implementador(asignacion, objetivo, instrucciones), &self.turno);
        if asignacion.agent == self.auditor {
            return Err(format!("AUDITOR_NOT_INDEPENDENT: el auditor '{}' no puede implementar", self.auditor));
        }
        let mut sol = construir_solicitud_rol(&self.config, &asignacion.agent, RolAgente::Implementacion, &prompt)?;
        aplicar_modelo(&mut sol, &asignacion.agent, asignacion.config.as_ref().unwrap_or(&ConfigModelo::default()));
        sol.timeout_ms = self.timeout_ms;
        sol.env.extend(self.turno.secretos.iter().filter(|s| s.destino == "implementador").map(|s| (s.nombre.clone(), s.valor.as_str().to_string())));
        let antes = instantanea_archivos(&self.config.worktree)?;
        let rol = if ciclo == 0 { "implementer" } else { "reparación" };
        let t_ini = self.iniciar_invocacion(&asignacion.agent, rol);
        let salida = self.ejecutar_agente(&sol, &asignacion.agent, rol)?;
        self.registrar_recibo(
            &asignacion.agent,
            rol,
            &sol,
            salida.exit_code,
            t_ini,
            &salida.stdout,
        );

        let despues = instantanea_archivos(&self.config.worktree)?;
        let archivos: Vec<String> = antes.keys().chain(despues.keys())
            .filter(|ruta| antes.get(*ruta) != despues.get(*ruta))
            .cloned().collect::<std::collections::BTreeSet<_>>()
            .into_iter().collect();
        crate::secretos::revisar_archivos(&self.config.worktree, &archivos)?;

        Ok(SalidaImplementador {
            archivos_modificados: archivos,
            exit_code: salida.exit_code,
        })
    }

    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        self.verificar_no_cancelado()?;
        let base = self
            .base_commit
            .as_deref()
            .ok_or("AUDITOR_DIFF_UNAVAILABLE: falta base_commit de la misión")?;
        if !es_sha_git(base) {
            return Err("CANDIDATE_BASE_INVALID".into());
        }
        if self.comando_pruebas.is_empty() { return Err("TESTS_COMMAND_EMPTY".into()); }
        let guard = self.candidato_plantilla.lock().map_err(|e| e.to_string())?;
        let repo = guard.as_ref().map_or(&self.config.worktree, |c| &c.ruta);
        // Incluye restos de intentos anteriores, no solo lo cambiado en este ciclo.
        crate::secretos::revisar_archivos(repo, &archivos_modificados(repo)?)?;
        let ruta = std::env::temp_dir().join(format!("fiber-candidato-{}", Uuid::new_v4()));
        git_seguro(
            repo,
            &[
                "worktree",
                "add",
                "--detach",
                ruta.to_str().ok_or("CANDIDATE_PATH_INVALID")?,
                base,
            ],
        )?;
        let candidato = CandidatoTemporal {
            repo: repo.clone(),
            ruta: ruta
                .canonicalize()
                .map_err(|e| format!("CANDIDATE_CANONICALIZE: {e}"))?,
        };
        // La preparación va antes de copiar nada del agente: la instalación solo ve el commit base.
        let (mut pruebas, cierre) = self.envolver_preparacion(&candidato.ruta, false, || self.probar_candidato(repo, &candidato.ruta, archivos))?;
        if let Some(e) = cierre.error_limpieza { pruebas.output.push_str(&format!("\nLimpieza: {e}")); }
        Ok(pruebas)
    }

    fn auditar(
        &self,
        archivos: &[String],
        pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
    ) -> Result<RespuestaAuditor, String> {
        self.verificar_no_cancelado()?;
        let (diff_seccion, diff_truncado, diff_caracteres) = if let Some(ref base) = self.base_commit {
            let guard = self.candidato_plantilla.lock().map_err(|e| e.to_string())?;
            let repo = guard.as_ref().map_or(&self.config.worktree, |c| &c.ruta);
            let diffs = crate::evidence::diff_fase_autorizado(repo, base, &self.authorized_files)
                .map_err(|e| format!("AUDITOR_DIFF_UNAVAILABLE: {e}"))?;
            let diff_crudo = diffs.iter().map(|d| d.patch.as_str()).collect::<Vec<_>>().join("\n");
            crate::secretos::revisar_archivos(repo, archivos)?;
            let caracteres = diff_crudo.chars().count();
            let truncado = caracteres > MAX_DIFF_AUDITOR_CHARS || diffs.iter().any(|d| d.truncated);
            let seccion = if truncado { format!(
                    "{}\n[DIFF TRUNCADO]",
                    diagnostic_text(&diff_crudo, MAX_DIFF_AUDITOR_CHARS)
                )
            } else {
                diff_crudo
            };
            (seccion, truncado, caracteres)
        } else {
            return Err("AUDITOR_DIFF_UNAVAILABLE: falta base_commit de la misión".into());
        };
        let prompt = prompt_auditor(&self.objetivo_auditoria, archivos, &self.authorized_files, pruebas, &diff_seccion, ciclo);
        let agente = self.auditor.clone();
        let mut sol = construir_solicitud_rol(&self.config, &agente, RolAgente::Revision, &prompt)?;
        aplicar_modelo(&mut sol, &agente, self.auditor_config.as_ref().unwrap_or(&ConfigModelo::default()));
        sol.timeout_ms = self.timeout_ms;
        let t_ini = self.iniciar_invocacion(&agente, "auditor");
        let salida = self.ejecutar_agente(&sol, &agente, "auditor")?;
        self.registrar_recibo(&agente, "auditor", &sol, salida.exit_code, t_ini, &salida.stdout);
        clasificar_denegacion_auditor(&salida.stdout, &salida.stderr)?;
        if salida.exit_code != 0 {
            return Err(error_de_salida("AUDITOR", salida.exit_code, &salida.stdout, &salida.stderr));
        }
        let texto = texto_final(&agente, &salida.stdout);
        // Si el último mensaje no trae el veredicto (agy a veces cierra con un resumen), se busca
        // en los mensajes anteriores y en la salida completa antes de rendirse.
        let parsed: AuditorJson = extraer_json(&texto)
            .or_else(|e| textos_jsonl(&salida.stdout).iter().rev().find_map(|t| extraer_json(t).ok()).ok_or(e))
            .or_else(|e| extraer_json(&salida.stdout).map_err(|_| e))
            .map_err(|e| {
                let excerpt = sanear_texto(&texto, 2000);
                *self.ultimo_dictamen.lock().unwrap() = Some(DictamenAuditor {
                    audit_findings: vec![], audit_raw_verdict: None, audit_response_excerpt: excerpt.clone(),
                });
                format!("AUDITOR_JSON_INVALID: {e}; respuesta: {excerpt}")
            })?;
        let verdict = resolver_veredicto_auditor(&parsed.verdict, &parsed.findings);
        let findings = sanear_hallazgos(parsed.findings);
        let raw_verdict = sanear_texto(&parsed.verdict, 200);
        *self.ultimo_dictamen.lock().unwrap() = Some(DictamenAuditor {
            audit_findings: findings.clone(), audit_raw_verdict: Some(raw_verdict.clone()),
            audit_response_excerpt: sanear_texto(&texto, 2000),
        });
        let verdict = verdict?;
        if let Some(respuesta) = bloquear_pass_diff_truncado(verdict, diff_truncado, diff_caracteres) { return Ok(respuesta); }
        Ok(RespuestaAuditor { verdict, findings })
    }
}

impl ProveedorMisionReal {
    fn probar_candidato(&self, repo: &Path, ruta_candidato: &Path, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        let (programa, args) = self.comando_pruebas.split_first().ok_or_else(|| "TESTS_COMMAND_EMPTY".to_string())?;
        let rastreados = git_seguro_crudo(ruta_candidato, &["ls-files", "-z"])?;
        let mut rutas: Vec<String> = rastreados
            .split_terminator('\0')
            .map(str::to_string)
            .collect();
        for archivo in archivos {
            let origen = ruta_segura(repo, archivo)?;
            let destino = ruta_segura(ruta_candidato, archivo)?;
            match fs::read(&origen) {
                Ok(bytes) => {
                    fs::create_dir_all(destino.parent().ok_or("CANDIDATE_PATH_INVALID")?)
                        .map_err(|e| format!("CANDIDATE_COPY: {e}"))?;
                    fs::write(&destino, bytes).map_err(|e| format!("CANDIDATE_COPY: {e}"))?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if destino.exists() {
                        fs::remove_file(&destino).map_err(|e| format!("CANDIDATE_DELETE: {e}"))?;
                    }
                }
                Err(e) => return Err(format!("CANDIDATE_SOURCE: {e}")),
            }
            rutas.push(archivo.clone());
        }
        rutas.sort();
        rutas.dedup();
        // Solo archivos de la base y copiados: Cargo.lock, target/ y .fiber-tmp/ son artefactos.
        let antes = huella_candidato(ruta_candidato, &rutas)?;
        let tmp = ruta_candidato.join(".fiber-tmp");
        fs::create_dir(&tmp).map_err(|e| format!("TEST_TMPDIR_CREATE: {e}"))?;
        self.verificar_no_cancelado()?;
        let mut sol = SolicitudAislada {
            programa: programa.clone(),
            args: args.to_vec(),
            cwd: ruta_candidato.to_path_buf(),
            lectura_rx: vec![ruta_candidato.to_path_buf()],
            escritura_rw: vec![ruta_candidato.to_path_buf()],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            permitir_llavero_agy: false,
            env: vec![
                ("LANG".into(), "C".into()),
                ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
                (
                    "CARGO_TARGET_DIR".into(),
                    ruta_candidato.join("target").to_string_lossy().into_owned(),
                ),
            ],
            timeout_ms: self.timeout_ms,
        };
        if self.exigir_canario { self.sonda_canario(ruta_candidato, &tmp, &sol)?; }
        sol.env.extend(self.turno.secretos.iter().filter(|s| s.destino == "pruebas").map(|s| (s.nombre.clone(), s.valor.as_str().to_string())));
        let resultado = self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado);
        if huella_candidato(ruta_candidato, &rutas)? != antes {
            return Err("CANDIDATE_CHANGED_DURING_TESTS".into());
        }
        let salida = resultado?;
        let texto_pruebas = if salida.stdout.is_empty() {
            salida.stderr
        } else {
            salida.stdout
        };
        let ok = salida.exit_code == 0;
        let (passed, failed) = parsear_conteo_pruebas(&texto_pruebas).unwrap_or((0, 0));
        Ok(ResultadoPruebasAisladas {
            ok,
            passed,
            failed,
            output: texto_pruebas,
        })
    }
}

#[cfg(test)]
#[path = "proveedor_real/tests.rs"]
mod tests;

#[cfg(test)]
mod pruebas_extraer_json {
    #[derive(serde::Deserialize)]
    struct V { verdict: String }
    #[test]
    fn salta_objetos_previos_sin_veredicto() {
        let t = "Revisé {\"archivo\": \"src/app.js\"} y concluyo:\n{\"verdict\": \"APPROVE\"}";
        assert_eq!(super::extraer_json::<V>(t).unwrap().verdict, "APPROVE");
    }
    #[test]
    fn acepta_severidad_y_no_repara_por_hallazgo_de_estilo_bajo() {
        let hallazgos = vec![crate::mission_orchestration::HallazgoAuditor { file: "src/a.rs".into(), message: "Nombre podría mejorar".into(), severity: Some("low".into()) }];
        assert_eq!(super::resolver_veredicto_auditor("REPAIR", &hallazgos).unwrap(), crate::mission::VeredictoAuditoria::Pass);
        let critica = vec![crate::mission_orchestration::HallazgoAuditor { file: "src/a.rs".into(), message: "Falla".into(), severity: Some("high".into()) }];
        assert_eq!(super::resolver_veredicto_auditor("REPAIR", &critica).unwrap(), crate::mission::VeredictoAuditoria::Repair);
    }
    #[test]
    fn agy_con_result_vacio_usa_los_deltas_del_paso() {
        let out = "{\"event\":\"step_update\",\"step_update\":{\"step_index\":1,\"step_type\":\"agent_response\",\"text_delta\":\"{\\\"verdict\\\":\"}}\n{\"event\":\"step_update\",\"step_update\":{\"step_index\":1,\"step_type\":\"agent_response\",\"text_delta\":\"\\\"PASS\\\"}\"}}\n{\"event\":\"result\",\"result\":{\"response\":\"\"}}";
        assert_eq!(super::texto_final("antigravity", out), "{\"verdict\":\"PASS\"}");
    }

    #[test]
    fn agy_entrega_el_veredicto_en_result_response() {
        let out = "{\"event\":\"init\",\"init\":{}}\n{\"event\":\"result\",\"result\":{\"status\":\"SUCCESS\",\"response\":\"{\\\"verdict\\\":\\\"PASS\\\",\\\"findings\\\":[]}\"}}";
        let t = super::texto_final("antigravity", out);
        assert_eq!(super::extraer_json::<V>(&t).unwrap().verdict, "PASS");
    }
}

fn clasificar_denegacion_auditor(stdout: &str, stderr: &str) -> Result<(), String> {
    for texto in [stdout, stderr] {
        let texto = texto.to_ascii_lowercase();
        if ["tool permission denied", "permission_denied", "tool execution denied", "denied tool", "permission request denied"].iter().any(|marca| texto.contains(marca)) {
            return Err("AUDITOR_TOOL_DENIED: el auditor intentó usar una herramienta sin permiso".into());
        }
    }
    Ok(())
}
