use automatas_rs::{Ejecutor, Paso, recortar_resumen};
use fiber_rs::{
    cuentas_agente::{PREDETERMINADA, Proveedor},
    objetivo_proveedores::resolver_binario,
};
use std::{
    fs::{self, DirBuilder, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::AppHandle;
use uuid::Uuid;

const FALLO: &str =
    "Codex no pudo completar la corrida. Revisa la sesión, la cuota y la versión del CLI.";
const CANCELADA: &str = "La corrida se canceló.";
const AGOTADO: &str = "Codex excedió el límite de tiempo de la corrida.";
const PLAZO: Duration = Duration::from_secs(30 * 60);

pub(super) struct Codex<'a> {
    app: &'a AppHandle,
    limite: Instant,
}

impl<'a> Codex<'a> {
    pub(super) fn nuevo(app: &'a AppHandle, tiempo_activo: i64) -> Self {
        Self {
            app,
            limite: Instant::now()
                + PLAZO.saturating_sub(Duration::from_millis(tiempo_activo.max(0) as u64)),
        }
    }
}

impl Ejecutor for Codex<'_> {
    fn agotado(&self) -> bool {
        Instant::now() >= self.limite
    }
    fn correr(&self, paso: &Paso, prompt: &str, cancelar: &AtomicBool) -> Result<String, String> {
        self.consultar(paso, prompt, cancelar, false)
    }
    fn correr_completo(
        &self,
        paso: &Paso,
        prompt: &str,
        cancelar: &AtomicBool,
    ) -> Result<String, String> {
        self.consultar(paso, prompt, cancelar, true)
    }
}
impl Codex<'_> {
    fn consultar(
        &self,
        paso: &Paso,
        prompt: &str,
        cancelar: &AtomicBool,
        completo: bool,
    ) -> Result<String, String> {
        if crate::prueba_ui::activa() {
            return Err(
                "La ejecución de agentes está desactivada en el modo de prueba de interfaz.".into(),
            );
        }
        let Paso::Agente {
            cuenta, carpeta, ..
        } = paso
        else {
            return Err("Se esperaba un paso de agente.".into());
        };
        let binario =
            resolver_binario("codex", None).ok_or("Codex no está instalado en este equipo.")?;
        let almacen = crate::cuentas_codex::almacen_agente(self.app, Proveedor::Codex)
            .map_err(|_| "No se pudo abrir el almacén de cuentas de Codex.")?;
        let id = match cuenta {
            Some(id) => id.clone(),
            None => almacen
                .elegida()
                .map_err(|_| "No se pudo consultar la cuenta elegida de Codex.")?
                .unwrap_or_else(|| PREDETERMINADA.to_owned()),
        };
        let cuenta = almacen
            .ruta(&id)
            .map_err(|_| "La cuenta de Codex no está disponible. Revisa la cuenta en Ajustes.")?;
        let temporal = Temporal::nuevo()?;
        let salida = temporal.0.join("resumen.md");
        // El contexto de varios pasos puede superar el espacio de argumentos de Windows.
        let entrada = (cfg!(windows) && prompt.len() > 12 * 1024).then_some(prompt);
        let argumento = entrada.map_or(prompt, |_| "-");
        let mut comando = comando(&binario, &cuenta, carpeta, &salida, argumento);
        ejecutar_cli_con_salida(
            &mut comando,
            &salida,
            entrada,
            cancelar,
            self.limite.saturating_duration_since(Instant::now()),
            completo,
        )
    }
}

fn comando(binario: &Path, cuenta: &Path, carpeta: &Path, salida: &Path, prompt: &str) -> Command {
    let mut comando = Command::new(binario);
    comando
        .env("CODEX_HOME", cuenta)
        .args([
            "exec",
            "--json",
            "--ignore-user-config",
            "-c",
            "skills.include_instructions=false",
            "--sandbox",
            "read-only",
            "--cd",
        ])
        .arg(carpeta)
        .args([
            "--ephemeral",
            "--skip-git-repo-check",
            "--output-last-message",
        ])
        .arg(salida)
        // Las extensiones y reglas del CLI también pueden ejecutar fuera del aislamiento.
        .args([
            "--ignore-rules",
            "--disable",
            "apps",
            "--disable",
            "hooks",
            "--",
            prompt,
        ]);
    comando
}

struct Temporal(PathBuf);

impl Temporal {
    fn nuevo() -> Result<Self, String> {
        let ruta = std::env::temp_dir().join(format!("quimera-codex-{}", Uuid::new_v4()));
        let mut directorio = DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut directorio, 0o700);
        directorio
            .create(&ruta)
            .map_err(|_| "No se pudo preparar el archivo temporal del resumen.")?;
        Ok(Self(ruta))
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(test)]
fn ejecutar_cli(
    comando: &mut Command,
    salida: &Path,
    entrada: Option<&str>,
    cancelar: &AtomicBool,
    plazo: Duration,
) -> Result<String, String> {
    ejecutar_cli_con_salida(comando, salida, entrada, cancelar, plazo, false)
}

fn ejecutar_cli_con_salida(
    comando: &mut Command,
    salida: &Path,
    entrada: Option<&str>,
    cancelar: &AtomicBool,
    plazo: Duration,
    completo: bool,
) -> Result<String, String> {
    if cancelar.load(Ordering::SeqCst) {
        return Err(CANCELADA.into());
    }
    if plazo.is_zero() {
        return Err(AGOTADO.into());
    }
    let inicio = Instant::now();
    let stdin = if entrada.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    };
    comando
        .stdin(stdin)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut hijo = crate::asistente_proceso::iniciar(comando, Some(cancelar)).map_err(|_| {
        if cancelar.load(Ordering::SeqCst) {
            CANCELADA
        } else {
            "No se pudo iniciar Codex."
        }
    })?;
    if let Some(texto) = entrada {
        let mut stdin = hijo.0.stdin.take().ok_or(FALLO)?;
        let texto = texto.to_owned();
        thread::spawn(move || {
            let _ = stdin.write_all(texto.as_bytes());
        });
    }
    let stdout = hijo.0.stdout.take().ok_or(FALLO)?;
    let stderr = hijo.0.stderr.take().ok_or(FALLO)?;
    // Codex puede emitir mucho JSON de progreso. Solo se conserva el final para diagnosticar fallos.
    let (enviar, salida_cli) = mpsc::channel();
    let errores = enviar.clone();
    thread::spawn(move || {
        let _ = enviar.send((0, ultimos_bytes(stdout)));
    });
    thread::spawn(move || {
        let _ = errores.send((1, ultimos_bytes(stderr)));
    });
    let estado = loop {
        if cancelar.load(Ordering::SeqCst) {
            return Err(CANCELADA.into());
        }
        if inicio.elapsed() >= plazo {
            return Err(AGOTADO.into());
        }
        if let Some(estado) = hijo.0.try_wait().map_err(|_| FALLO)? {
            break estado;
        }
        thread::sleep(Duration::from_millis(25));
    };
    drop(hijo);
    if !estado.success() {
        let mut registros = [Vec::new(), Vec::new()];
        for _ in 0..2 {
            let restante = plazo
                .saturating_sub(inicio.elapsed())
                .min(Duration::from_millis(150));
            if let Ok((i, datos)) = salida_cli.recv_timeout(restante) {
                registros[i] = datos;
            }
        }
        let [stdout, stderr] = registros;
        return Err(diagnostico(&stdout, &stderr).into());
    }
    leer_resumen(salida, completo)
}

fn leer_resumen(salida: &Path, completo: bool) -> Result<String, String> {
    const MAX_COMPLETO: usize = 1024 * 1024;
    let mut bytes = Vec::new();
    File::open(salida)
        .and_then(|archivo| {
            if completo {
                archivo
                    .take((MAX_COMPLETO + 1) as u64)
                    .read_to_end(&mut bytes)
            } else {
                archivo.take(64 * 1024 + 4).read_to_end(&mut bytes)
            }
        })
        .map_err(|_| "Codex terminó sin guardar un resumen.")?;
    if completo && bytes.len() > MAX_COMPLETO {
        return Err("La salida del agente supera 1 MB.".into());
    }
    let mut resumen = String::from_utf8_lossy(&bytes).into_owned();
    if resumen.trim().is_empty() {
        return Err("Codex terminó sin guardar un resumen.".into());
    }
    if !completo {
        recortar_resumen(&mut resumen);
    }
    Ok(resumen)
}

fn ultimos_bytes(mut salida: impl Read) -> Vec<u8> {
    const LIMITE: usize = 64 * 1024;
    let mut datos = Vec::new();
    let mut bloque = [0; 8192];
    while let Ok(cantidad) = salida.read(&mut bloque) {
        if cantidad == 0 {
            break;
        }
        let sobrante = (datos.len() + cantidad).saturating_sub(LIMITE);
        datos.drain(..sobrante);
        datos.extend_from_slice(&bloque[..cantidad]);
    }
    datos
}

fn diagnostico(stdout: &[u8], stderr: &[u8]) -> &'static str {
    let eventos = String::from_utf8_lossy(stdout);
    let mut texto = String::from_utf8_lossy(stderr).into_owned();
    for linea in eventos.lines() {
        if let Ok(evento) = serde_json::from_str::<serde_json::Value>(linea)
            && matches!(evento["type"].as_str(), Some("error" | "turn.failed"))
        {
            texto.push_str(linea);
        }
    }
    let texto = texto.to_ascii_lowercase();
    if [
        "rate_limit",
        "rate limit",
        "quota",
        "usage limit",
        "hit your limit",
        "too many requests",
    ]
    .iter()
    .any(|frase| texto.contains(frase))
    {
        "Codex alcanzó la cuota o el límite de uso de la cuenta."
    } else if [
        "authentication",
        "unauthorized",
        "not logged in",
        "login required",
        "session expired",
        "invalid_api_key",
        "invalid api key",
        "oauth token",
        "token expired",
        "refresh token",
        "401",
    ]
    .iter()
    .any(|frase| texto.contains(frase))
    {
        "La sesión de Codex no es válida o venció. Inicia sesión con la cuenta elegida en Ajustes."
    } else {
        FALLO
    }
}

#[cfg(test)]
#[path = "codex_pruebas.rs"]
mod pruebas;
