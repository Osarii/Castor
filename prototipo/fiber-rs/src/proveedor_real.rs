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
    construir_solicitud_agy, construir_solicitud_claude, construir_solicitud_codex, ConfigAgentes,
};
use crate::evidence::{InvocacionActiva, ReciboInvocacion, VivoCorrida};
use crate::isolation::{Aislamiento, ModoAislamiento, SolicitudAislada};
use crate::mission::{AsignacionMision, ManifiestoMision, VeredictoAuditoria};
use crate::mission_orchestration::{
    HallazgoAuditor, PlanSupervisor, ProveedorMision, RespuestaAuditor, ResultadoPruebasAisladas,
    SalidaImplementador,
};
use crate::runner::{claude_final_text, diagnostic_text, test_canary_expected};
use crate::safe_git::{archivos_modificados, es_sha_git, git_seguro, git_seguro_crudo};

struct CandidatoTemporal {
    repo: PathBuf,
    ruta: PathBuf,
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

pub const MAX_DIFF_AUDITOR_CHARS: usize = 12_000;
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

#[derive(Debug, Deserialize)]
struct AuditorJson {
    verdict: String,
    #[serde(default)]
    findings: Vec<HallazgoAuditor>,
}

pub struct ProveedorMisionReal {
    config: ConfigAgentes,
    aislamiento: Arc<dyn Aislamiento>,
    comando_pruebas: Vec<String>,
    exigir_canario: bool,
    cancelado: Arc<AtomicBool>,
    base_commit: Option<String>,
    authorized_files: Vec<String>,
    vivo: VivoCorrida,
    timeout_ms: Option<u64>,
    candidato_plantilla: Mutex<Option<CandidatoTemporal>>,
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
            config,
            aislamiento,
            comando_pruebas,
            exigir_canario,
            cancelado,
            base_commit: None,
            authorized_files: vec![],
            vivo: VivoCorrida::nuevo(),
            timeout_ms: None,
            candidato_plantilla: Mutex::new(None),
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

    pub fn recibos(&self) -> Vec<ReciboInvocacion> {
        self.vivo.recibos.lock().map(|g| g.clone()).unwrap_or_default()
    }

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

    fn registrar_recibo(&self, agent: &str, role: &str, programa: &str, exit_code: i32, start_ms: u64) {
        let exe = Path::new(programa)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| programa.to_string());
        let fin = self.vivo.t0.elapsed().as_millis() as u64;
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
    for (inicio, _) in limpio.match_indices('{') {
        let mut stream = serde_json::Deserializer::from_str(&limpio[inicio..]).into_iter::<Value>();
        if let Some(Ok(valor)) = stream.next() {
            if valor.is_object() {
                return serde_json::from_value(valor);
            }
        }
    }
    serde_json::from_str(limpio)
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
            if !self.authorized_files.contains(archivo) { return Err(format!("TEMPLATE_SCOPE_INVALID: {archivo}")); }
            let destino = ruta_segura(&candidato.ruta, archivo)?;
            fs::create_dir_all(destino.parent().ok_or("CANDIDATE_PATH_INVALID")?)
                .map_err(|e| format!("CANDIDATE_WRITE: {e}"))?;
            fs::write(destino, bytes).map_err(|e| format!("CANDIDATE_WRITE: {e}"))?;
        }
        let changed = archivos_modificados(&candidato.ruta)?;
        if changed.iter().any(|f| !self.authorized_files.contains(f)) {
            return Err("TEMPLATE_SCOPE_INVALID: candidate diff outside authorized files".into());
        }
        for archivo in &changed {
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
        let salida = self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado)?;
        self.registrar_recibo("claude", "redactor", &sol.programa, salida.exit_code, inicio);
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
        let mut sol = construir_solicitud_claude(&self.config, &prompt)?;
        sol.timeout_ms = manifiesto
            .budget
            .as_ref()
            .and_then(|b| b.timeout_per_invocation_ms);
        let t_ini = self.iniciar_invocacion("claude", "supervisor");
        let salida = self
            .aislamiento
            .ejecutar_cancelable(&sol, &self.cancelado)?;
        self.registrar_recibo("claude", "supervisor", &sol.programa, salida.exit_code, t_ini);
        if salida.exit_code != 0 {
            return Err(format!("SUPERVISOR_EXIT_NONZERO: {}", salida.exit_code));
        }
        let texto = claude_final_text(&salida.stdout);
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
        _ciclo: u32,
    ) -> Result<SalidaImplementador, String> {
        self.verificar_no_cancelado()?;
        let prompt = format!(
            "Objetivo: {}\nAsignación: {} ({})\nAlcance exacto autorizado: {}\nInstrucciones: {}\nNo toques otros archivos ni hagas commit. Al finalizar, no hagas nada más.",
            objetivo,
            asignacion.id,
            asignacion.agent,
            asignacion.write_scope.join(", "),
            instrucciones
        );
        let mut sol = match asignacion.agent.as_str() {
            "codex" => construir_solicitud_codex(&self.config, &prompt)?,
            "antigravity" => construir_solicitud_agy(&self.config, &prompt)?,
            otro => return Err(format!("AGENT_UNSUPPORTED: {otro}")),
        };
        sol.timeout_ms = self.timeout_ms;
        let antes = instantanea_archivos(&self.config.worktree)?;
        let t_ini = self.iniciar_invocacion(&asignacion.agent, "implementer");
        let salida = self
            .aislamiento
            .ejecutar_cancelable(&sol, &self.cancelado)?;
        self.registrar_recibo(
            &asignacion.agent,
            "implementer",
            &sol.programa,
            salida.exit_code,
            t_ini,
        );

        let despues = instantanea_archivos(&self.config.worktree)?;
        let archivos = antes.keys().chain(despues.keys())
            .filter(|ruta| antes.get(*ruta) != despues.get(*ruta))
            .cloned().collect::<std::collections::BTreeSet<_>>()
            .into_iter().collect();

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
        let (programa, args) = self
            .comando_pruebas
            .split_first()
            .ok_or_else(|| "TESTS_COMMAND_EMPTY".to_string())?;
        let guard = self.candidato_plantilla.lock().map_err(|e| e.to_string())?;
        let repo = guard.as_ref().map_or(&self.config.worktree, |c| &c.ruta);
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
        let rastreados = git_seguro_crudo(&candidato.ruta, &["ls-files", "-z"])?;
        let mut rutas: Vec<String> = rastreados
            .split_terminator('\0')
            .map(str::to_string)
            .collect();
        for archivo in archivos {
            let origen = ruta_segura(repo, archivo)?;
            let destino = ruta_segura(&candidato.ruta, archivo)?;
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
        let antes = huella_candidato(&candidato.ruta, &rutas)?;
        let tmp = candidato.ruta.join(".fiber-tmp");
        fs::create_dir(&tmp).map_err(|e| format!("TEST_TMPDIR_CREATE: {e}"))?;
        self.verificar_no_cancelado()?;
        let sol = SolicitudAislada {
            programa: programa.clone(),
            args: args.to_vec(),
            cwd: candidato.ruta.clone(),
            lectura_rx: vec![candidato.ruta.clone()],
            escritura_rw: vec![candidato.ruta.clone()],
            permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto,
            permitir_llavero_agy: false,
            env: vec![
                ("LANG".into(), "C".into()),
                ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
                (
                    "CARGO_TARGET_DIR".into(),
                    candidato.ruta.join("target").to_string_lossy().into_owned(),
                ),
            ],
            timeout_ms: self.timeout_ms,
        };
        if self.exigir_canario { self.sonda_canario(&candidato.ruta, &tmp, &sol)?; }
        let resultado = self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado);
        if huella_candidato(&candidato.ruta, &rutas)? != antes {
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

    fn auditar(
        &self,
        archivos: &[String],
        pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
    ) -> Result<RespuestaAuditor, String> {
        self.verificar_no_cancelado()?;
        let diff_seccion = if let Some(ref base) = self.base_commit {
            let guard = self.candidato_plantilla.lock().map_err(|e| e.to_string())?;
            let repo = guard.as_ref().map_or(&self.config.worktree, |c| &c.ruta);
            let diff_crudo = git_seguro(repo, &["diff", base])
                .map_err(|e| format!("AUDITOR_DIFF_UNAVAILABLE: {e}"))?;
            if diff_crudo.chars().count() > MAX_DIFF_AUDITOR_CHARS {
                format!(
                    "{}\n[DIFF TRUNCADO]",
                    diagnostic_text(&diff_crudo, MAX_DIFF_AUDITOR_CHARS)
                )
            } else {
                diff_crudo
            }
        } else {
            return Err("AUDITOR_DIFF_UNAVAILABLE: falta base_commit de la misión".into());
        };
        let pruebas_truncadas = diagnostic_text(&pruebas.output, MAX_SALIDA_PRUEBAS_AUDITOR_CHARS);
        let prompt = format!(
            "Audita ciclo {ciclo}.\nArchivos modificados: {}\nAlcance autorizado: {}\nPruebas ok={} (passed={}, failed={})\nSalida pruebas:\n{}\nDiff real:\n{}\nResponde SOLO JSON, sin prosa ni cercas: {{\"verdict\":\"PASS|REPAIR|BLOCK\",\"findings\":[{{\"file\":\"...\",\"message\":\"...\"}}]}}.",
            archivos.join(", "),
            self.authorized_files.join(", "),
            pruebas.ok,
            pruebas.passed,
            pruebas.failed,
            pruebas_truncadas,
            diff_seccion
        );
        let mut sol = construir_solicitud_claude(&self.config, &prompt)?;
        sol.timeout_ms = self.timeout_ms;
        let t_ini = self.iniciar_invocacion("claude", "auditor");
        let salida = self
            .aislamiento
            .ejecutar_cancelable(&sol, &self.cancelado)?;
        self.registrar_recibo("claude", "auditor", &sol.programa, salida.exit_code, t_ini);
        if salida.exit_code != 0 {
            return Err(format!("AUDITOR_EXIT_NONZERO: {}", salida.exit_code));
        }
        let texto = claude_final_text(&salida.stdout);
        let parsed: AuditorJson =
            extraer_json(&texto).map_err(|e| format!("AUDITOR_JSON_INVALID: {e}"))?;
        let verdict = match parsed.verdict.trim().to_ascii_uppercase().as_str() {
            "PASS" => VeredictoAuditoria::Pass,
            "REPAIR" => VeredictoAuditoria::Repair,
            "BLOCK" => VeredictoAuditoria::Block,
            otro => return Err(format!("AUDITOR_VERDICT_INVALID: {otro}")),
        };
        Ok(RespuestaAuditor {
            verdict,
            findings: parsed.findings,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::SalidaAislada;
    use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
    use crate::mission_orchestration::ejecutar_mision_s0;
    use crate::scope_audit::auditar_alcance;
    use crate::safe_git::inicializar_repo_desechable;
    use std::path::PathBuf;
    use uuid::Uuid;

    #[test]
    fn extrae_respuestas_reales_sin_aceptar_basura() {
        let casos = [
            r#"{"verdict":"PASS","findings":[]}"#.to_string(),
            "```json\n{\"verdict\":\"PASS\",\"findings\":[]}\n```".into(),
            "Informe:\n{\"verdict\":\"PASS\",\"findings\":[]}\nFin.".into(),
        ];
        for caso in casos {
            let sobre = serde_json::json!({"result": caso}).to_string();
            let parsed: AuditorJson = extraer_json(&claude_final_text(&sobre)).unwrap();
            assert_eq!(parsed.verdict, "PASS");
        }
        let plan: PlanSupervisorJson =
            extraer_json("```json\n{\"instrucciones_por_agente\":{\"codex\":\"hazlo\"}}\n```")
                .unwrap();
        assert_eq!(plan.instrucciones_por_agente["codex"], "hazlo");
        assert!(extraer_json::<AuditorJson>("basura {json inválido}").is_err());
        assert!(extraer_json::<AuditorJson>("{\"verdict\":").is_err());
    }

    #[test]
    fn redactor_usa_claude_aislado_y_exige_objeto() {
        struct RedactorFalso(&'static str);
        impl Aislamiento for RedactorFalso {
            fn nombre(&self) -> &'static str { "redactor-falso" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                assert_eq!(sol.programa, "fake-claude");
                assert_eq!(sol.timeout_ms, Some(1234));
                assert!(sol.args.last().unwrap().contains("hero.titulo"));
                assert_eq!(sol.modo, ModoAislamiento::ContenedorEstricto);
                Ok(SalidaAislada { exit_code: 0, stdout: self.0.into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        for (salida, valido) in [(r#"{"result":"{\"hero.titulo\":\"Hola\"}"}"#, true), (r#"{"result":"[]"}"#, false), (r#"{"result":"texto {\"hero.titulo\":\"Hola\"}"}"#, false), ("basura", false)] {
            let proveedor = ProveedorMisionReal::nuevo(cfg.clone(), Arc::new(RedactorFalso(salida)), vec![], false, Arc::new(AtomicBool::new(false))).con_timeout(Some(1234));
            let resultado = proveedor.redactar("hero.titulo");
            assert_eq!(resultado.is_ok(), valido, "{resultado:?}");
            assert_eq!(proveedor.recibos().len(), 1);
        }
        let cancelado = Arc::new(AtomicBool::new(true));
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(RedactorFalso("{}")), vec![], false, cancelado);
        assert!(proveedor.redactar("hero.titulo").unwrap_err().contains("RUN_CANCELLED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn plantilla_audita_diff_del_candidato_sin_escribir_en_repo() {
        struct Doble(Mutex<Vec<String>>);
        impl Aislamiento for Doble {
            fn nombre(&self) -> &'static str { "doble-plantilla" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if sol.programa == "fake-test" {
                    assert!(sol.cwd.join("src/nuevo.html").exists());
                    return Ok(SalidaAislada { exit_code: 0, stdout: "passed=1 failed=0".into(), stderr: String::new() });
                }
                let prompt = sol.args.last().unwrap().clone();
                assert!(prompt.contains("+<h1>Hola</h1>"));
                self.0.lock().unwrap().push(prompt);
                Ok(SalidaAislada { exit_code: 0, stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(), stderr: String::new() })
            }
        }
        let (cfg, base, dir) = cfg_con_repo();
        let doble = Arc::new(Doble(Mutex::new(Vec::new())));
        let proveedor = ProveedorMisionReal::nuevo(cfg, doble.clone(), vec!["fake-test".into()], false, Arc::new(AtomicBool::new(false)))
            .con_contexto_auditoria(base, vec!["src/nuevo.html".into()]);
        let changed = proveedor.preparar_plantilla(&[("src/nuevo.html".into(), b"<h1>Hola</h1>\n".to_vec())]).unwrap();
        assert_eq!(changed, vec!["src/nuevo.html"]);
        let candidato = proveedor.candidato_plantilla.lock().unwrap();
        let diff = git_seguro(&candidato.as_ref().unwrap().ruta, &["diff", "HEAD"]).unwrap();
        assert!(diff.contains("+<h1>Hola</h1>"));
        drop(candidato);
        assert!(!dir.join("src/nuevo.html").exists());
        let pruebas = proveedor.correr_pruebas(&changed).unwrap();
        assert!(pruebas.ok);
        assert_eq!(proveedor.auditar(&changed, &pruebas, 0).unwrap().verdict, VeredictoAuditoria::Pass);
        assert_eq!(doble.0.lock().unwrap().len(), 1);
        assert!(!dir.join("src/nuevo.html").exists());
        drop(proveedor);
        assert_eq!(git_seguro(&dir, &["worktree", "list"]).unwrap().lines().count(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    fn cfg_con_repo() -> (ConfigAgentes, String, PathBuf) {
        let dir = std::env::temp_dir().join(format!("fiber-rs-pr-{}", Uuid::new_v4()));
        let sha = inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/a.js"), "export const a = 1;\n").unwrap();
        let cfg = ConfigAgentes {
            claude_bin: "fake-claude".into(),
            codex_bin: "fake-codex".into(),
            agy_bin: "fake-agy".into(),
            home_dir: PathBuf::from("/tmp"),
            codex_home: PathBuf::from("/tmp/codex-home"),
            worktree: dir.clone(),
            permitir_llavero_agy: false,
        };
        (cfg, sha, dir)
    }

    fn manifiesto_prueba(base_commit: String) -> ManifiestoMision {
        ManifiestoMision {
            schema: "orchestor.e2e-manifest/v1".into(),
            plantilla: None,
            datos_proyecto: None,
            name: Some("Prueba real".into()),
            project: ProyectoManifiesto {
                id: "p1".into(),
                repo: "/tmp/repo".into(),
                base_commit,
                test_command: Some("comando-no-confiable-del-manifiesto".into()),
            },
            objective: "Construir módulo con verificación real.".into(),
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into()],
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into()],
                },
            ],
            authorized_files: vec!["src/a.js".into(), "src/b.js".into()],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000),
            }),
        }
    }

    struct AislamientoGuion {
        auditor_stdout: String,
        codex_archivos: Vec<String>,
        prompts_auditor: Arc<Mutex<Vec<String>>>,
        comandos_pruebas_vistos: Arc<Mutex<Vec<String>>>,
    }

    impl Aislamiento for AislamientoGuion {
        fn nombre(&self) -> &'static str {
            "guion-prueba"
        }

        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            if sol.programa == "/bin/sh" {
                return Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() });
            }
            let prompt = sol.args.last().cloned().unwrap_or_default();
            if sol.programa == "fake-claude" && prompt.starts_with("Genera el plan") {
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"result":"{\"instrucciones_por_agente\":{\"codex\":\"haz a\",\"antigravity\":\"haz b\"}}"}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-codex" {
                for archivo in &self.codex_archivos {
                    fs::write(sol.cwd.join(archivo), "cambio codex").unwrap();
                }
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: serde_json::json!({ "changed_files": self.codex_archivos }).to_string(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-agy" {
                fs::write(sol.cwd.join("src/b.js"), "cambio agy").unwrap();
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"changed_files":["src/b.js"]}"#.into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-test" {
                self.comandos_pruebas_vistos
                    .lock()
                    .unwrap()
                    .push(sol.programa.clone());
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: "test result: ok. 3 passed; 0 failed;".into(),
                    stderr: String::new(),
                });
            }
            if sol.programa == "fake-claude" && prompt.starts_with("Audita") {
                self.prompts_auditor.lock().unwrap().push(prompt);
                return Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: self.auditor_stdout.clone(),
                    stderr: String::new(),
                });
            }
            Err(format!("programa inesperado: {}", sol.programa))
        }
    }

    struct EscrituraGuion(Mutex<Vec<(&'static str, &'static str)>>);

    impl Aislamiento for EscrituraGuion {
        fn nombre(&self) -> &'static str { "escritura-guion" }

        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let (ruta, contenido) = self.0.lock().unwrap().remove(0);
            fs::write(sol.cwd.join(ruta), contenido).unwrap();
            Ok(SalidaAislada { exit_code: 0, stdout: r#"{"changed_files":["src/texto.rs"]}"#.into(), stderr: String::new() })
        }
    }

    #[test]
    fn atribuye_solo_cambios_de_cada_implementador() {
        let (cfg, _, dir) = cfg_con_repo();
        let aislamiento = Arc::new(EscrituraGuion(Mutex::new(vec![
            ("src/texto.rs", "agy"),
            ("src/aritmetica.rs", "codex"),
            ("src/aritmetica.rs", "codex reparado"),
            ("src/texto.rs", "fuera de alcance"),
        ])));
        let proveedor = ProveedorMisionReal::nuevo(cfg, aislamiento, vec![], false, Arc::new(AtomicBool::new(false)));
        let agy = AsignacionMision { id: "agy".into(), agent: "antigravity".into(), write_scope: vec!["src/texto.rs".into()] };
        let codex = AsignacionMision { id: "codex".into(), agent: "codex".into(), write_scope: vec!["src/aritmetica.rs".into()] };
        let primera = proveedor.implementar(&agy, "", "", 1).unwrap();
        assert!(auditar_alcance(&primera.archivos_modificados, &agy.write_scope).ok);
        let segunda = proveedor.implementar(&codex, "", "", 1).unwrap();
        assert_eq!(segunda.archivos_modificados, vec!["src/aritmetica.rs"]);
        assert!(auditar_alcance(&segunda.archivos_modificados, &codex.write_scope).ok);
        let reparacion = proveedor.implementar(&codex, "", "", 2).unwrap();
        assert_eq!(reparacion.archivos_modificados, vec!["src/aritmetica.rs"]);
        let infraccion = proveedor.implementar(&codex, "", "", 3).unwrap();
        assert_eq!(infraccion.archivos_modificados, vec!["src/texto.rs"]);
        assert!(!auditar_alcance(&infraccion.archivos_modificados, &codex.write_scope).ok);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parsea_conteos_de_pruebas_sin_inventar_valores() {
        assert_eq!(
            parsear_conteo_pruebas("test result: ok. 12 passed; 0 failed; 0 ignored;"),
            Some((12, 0))
        );
        assert_eq!(
            parsear_conteo_pruebas("resumen passed=4 failed=1"),
            Some((4, 1))
        );
        assert_eq!(parsear_conteo_pruebas("salida libre sin conteo"), None);
    }

    struct CargoLocal {
        cancelar: bool,
    }

    impl Aislamiento for CargoLocal {
        fn nombre(&self) -> &'static str {
            "cargo-local"
        }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            assert_ne!(sol.cwd, std::env::current_dir().unwrap());
            assert_eq!(sol.escritura_rw, vec![sol.cwd.clone()]);
            assert!(!sol.permitir_red);
            if self.cancelar {
                return Err("CANCELLED".into());
            }
            let output = std::process::Command::new(&sol.programa)
                .args(&sol.args)
                .current_dir(&sol.cwd)
                .envs(sol.env.iter().cloned())
                .output()
                .map_err(|e| e.to_string())?;
            Ok(SalidaAislada {
                exit_code: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            })
        }
    }

    #[test]
    fn cargo_prueba_candidato_sin_ensuciar_implementador_y_limpia_en_fallo_y_cancelacion() {
        let (cfg, _, dir) = cfg_con_repo();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname=\"candidato-test\"\nversion=\"0.1.0\"\nedition=\"2021\"\n",
        )
        .unwrap();
        fs::write(
            dir.join("src/lib.rs"),
            "/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub fn ejemplo() {}\n#[test] fn prueba() { assert!(true); }\n",
        )
        .unwrap();
        git_seguro(&dir, &["add", "."]).unwrap();
        git_seguro(&dir, &["commit", "-m", "crate base"]).unwrap();
        let base = git_seguro(&dir, &["rev-parse", "HEAD"]).unwrap();
        let lista_inicial = git_seguro(&dir, &["worktree", "list"]).unwrap();
        for (codigo, cancelar) in [
            ("assert!(true)", false),
            ("assert!(false)", false),
            ("assert!(true)", true),
        ] {
            fs::write(
                dir.join("src/lib.rs"),
                format!("/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub fn ejemplo() {{}}\n#[test] fn prueba() {{ {codigo}; }}\n"),
            )
            .unwrap();
            let proveedor = ProveedorMisionReal::nuevo(
                cfg.clone(),
                Arc::new(CargoLocal { cancelar }),
                vec!["cargo".into(), "test".into(), "--offline".into()],
                false,
                Arc::new(AtomicBool::new(false)),
            )
            .con_contexto_auditoria(base.clone(), vec!["src/lib.rs".into()]);
            let resultado = proveedor.correr_pruebas(&["src/lib.rs".into()]);
            if cancelar {
                assert!(resultado.unwrap_err().contains("CANCELLED"));
            } else {
                assert_eq!(resultado.unwrap().ok, codigo == "assert!(true)");
            }
            assert!(!dir.join("target").exists());
            assert!(!dir.join("Cargo.lock").exists());
            assert_eq!(
                git_seguro(&dir, &["worktree", "list"]).unwrap(),
                lista_inicial
            );
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "requiere sandbox-exec fuera del sandbox anfitrión"]
    fn canario_detecta_perfil_laxo() {
        use crate::isolation::macos::AislamientoMacOs;
        let (cfg, _, dir) = cfg_con_repo();
        let dir = dir.canonicalize().unwrap();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let tmp = tmp.canonicalize().unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(AislamientoMacOs), vec![], true, Arc::new(AtomicBool::new(false)));
        let mut solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(),
            lectura_rx: vec![dir.clone()], escritura_rw: vec![dir.clone()],
            permitir_red: false, modo: ModoAislamiento::ContenedorEstricto,
            permitir_llavero_agy: false, env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: Some(10_000),
        };
        proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap();
        solicitud.escritura_rw.push(dir.parent().unwrap().to_path_buf());
        let error = proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err();
        assert!(error.contains("OUTSIDE_ALLOWED"), "{error}");
        solicitud.escritura_rw.pop();
        solicitud.permitir_red = true;
        let error = proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err();
        assert!(error.contains("network allowed"), "{error}");
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn canario_rechaza_escritura_exterior_observada() {
        struct PerfilLaxo;
        impl Aislamiento for PerfilLaxo {
            fn nombre(&self) -> &'static str { "perfil-laxo" }
            fn ejecutar(&self, _: &SolicitudAislada) -> Result<SalidaAislada, String> {
                Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_ALLOWED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(PerfilLaxo), vec![], true, Arc::new(AtomicBool::new(false)));
        let solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.parent().unwrap().to_path_buf()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
            env: vec![("TMPDIR".into(), tmp.to_string_lossy().into_owned())], timeout_ms: None,
        };
        assert!(proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err().contains("TEST_SANDBOX_CANARY_FAILED"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn canario_rechaza_red_permitida_simulada() {
        if TcpListener::bind("127.0.0.1:0").is_err() { return; }
        struct RedAbierta;
        impl Aislamiento for RedAbierta {
            fn nombre(&self) -> &'static str { "red-abierta" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                let puerto = sol.args.last().unwrap();
                std::net::TcpStream::connect(("127.0.0.1", puerto.parse::<u16>().unwrap())).unwrap();
                Ok(SalidaAislada { exit_code: 0, stdout: "READ_OK\nTMP_OK\nOUTSIDE_DENIED\nNET_TRIED\nORCHESTOR_CANARY_V1\n".into(), stderr: String::new() })
            }
        }
        let (cfg, _, dir) = cfg_con_repo();
        let tmp = dir.join(".fiber-tmp");
        fs::create_dir(&tmp).unwrap();
        let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(RedAbierta), vec![], true, Arc::new(AtomicBool::new(false)));
        let solicitud = SolicitudAislada {
            programa: String::new(), args: vec![], cwd: dir.clone(), lectura_rx: vec![dir.clone()],
            escritura_rw: vec![dir.clone()], permitir_red: false,
            modo: ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
            env: vec![], timeout_ms: None,
        };
        assert!(proveedor.sonda_canario(&dir, &tmp, &solicitud).unwrap_err().contains("network allowed"));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn veredicto_se_deriva_de_la_salida_real_del_auditor_y_falla_cerrado_si_es_invalida() {
        let (cfg, sha, dir) = cfg_con_repo();
        let manifiesto = manifiesto_prueba(sha.clone());
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let cmds_pruebas = Arc::new(Mutex::new(Vec::new()));

        // Caso 1: Auditor devuelve PASS real y recibe diff + alcance + salida de pruebas
        let prov_ok = ProveedorMisionReal::nuevo(
            cfg.clone(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: prompts.clone(),
                comandos_pruebas_vistos: cmds_pruebas.clone(),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha.clone(), manifiesto.authorized_files.clone());

        let res_ok = ejecutar_mision_s0(&manifiesto, &prov_ok);
        assert_eq!(res_ok.status, "VERIFIED", "{res_ok:?}");
        assert_eq!(res_ok.audit_verdict, Some(VeredictoAuditoria::Pass));
        assert_eq!(prov_ok.recibos().len(), 4);
        // Verifica que Fiber corrió solo su comando de confianza, no el del manifiesto
        assert_eq!(*cmds_pruebas.lock().unwrap(), vec!["fake-test".to_string()]);
        // Verifica que el auditor recibió alcance autorizado, salida de pruebas y sección Diff real
        let p_aud = prompts.lock().unwrap()[0].clone();
        assert!(p_aud.contains("Alcance autorizado: src/a.js, src/b.js"));
        assert!(p_aud.contains("Diff real:"));
        assert!(p_aud.contains("passed=3, failed=0"));

        // Caso 2: Sin base_commit (no se puede obtener diff) -> fallo cerrado
        let prov_sin_diff = ProveedorMisionReal::nuevo(
            cfg.clone(),
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        );
        let res_sin_diff = ejecutar_mision_s0(&manifiesto, &prov_sin_diff);
        assert_ne!(res_sin_diff.status, "VERIFIED");
        assert_eq!(res_sin_diff.status, "BLOCKED");

        // Caso 3: Auditor devuelve salida inválida -> fallo cerrado
        let prov_mal = ProveedorMisionReal::nuevo(
            cfg.clone(),
            Arc::new(AislamientoGuion {
                auditor_stdout: "texto libre sin json".into(),
                codex_archivos: vec!["src/a.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha.clone(), manifiesto.authorized_files.clone());
        let res_mal = ejecutar_mision_s0(&manifiesto, &prov_mal);
        assert_eq!(res_mal.status, "BLOCKED");
        assert_eq!(res_mal.reason, "AUDIT_UNPARSEABLE");

        // Caso 4: Codex toca archivo fuera de su write_scope -> BLOCKED (SCOPE_VIOLATION)
        let prov_scope = ProveedorMisionReal::nuevo(
            cfg,
            Arc::new(AislamientoGuion {
                auditor_stdout: r#"{"result":"{\"verdict\":\"PASS\",\"findings\":[]}"}"#.into(),
                codex_archivos: vec!["src/b.js".into()],
                prompts_auditor: Arc::new(Mutex::new(Vec::new())),
                comandos_pruebas_vistos: Arc::new(Mutex::new(Vec::new())),
            }),
            vec!["fake-test".into()],
            true,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(sha, manifiesto.authorized_files.clone());
        let res_scope = ejecutar_mision_s0(&manifiesto, &prov_scope);
        assert_eq!(res_scope.status, "BLOCKED");
        assert_eq!(res_scope.reason, "SCOPE_VIOLATION");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
