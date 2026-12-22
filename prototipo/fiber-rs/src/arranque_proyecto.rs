//! Detección compartida y arranque de una copia desechable para el recorrido.
use crate::{
    evidencia_fase::{leer_paquete, usa_dependencias},
    isolation::{Aislamiento, CanalSalida, ModoAislamiento, SolicitudAislada},
    scope_audit::ruta_segura,
};
use std::{
    fs,
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

pub const VISTAS: &[&str] = &["", "frontend", "web", "client"];
pub const SERVIDORES: &[&str] = &["backend", "server", "api"];
pub const HTML: &[&str] = &[
    "index.html",
    "public/index.html",
    "src/app.html",
    "app/page.tsx",
    "src/app/page.tsx",
    "src/routes/+page.svelte",
    "src/pages/index.astro",
];

fn directorio(repo: &Path, nombre: &str) -> Option<PathBuf> {
    if nombre.is_empty() {
        Some(repo.into())
    } else {
        ruta_segura(repo, nombre).ok().filter(|ruta| ruta.is_dir())
    }
}

pub fn raiz_estatica(repo: &Path) -> Option<PathBuf> {
    VISTAS.iter().find_map(|nombre| {
        let base = directorio(repo, nombre)?;
        ["", "public", "src", "dist", "build", "www"]
            .into_iter()
            .find_map(|carpeta| {
                let raiz = directorio(&base, carpeta)?;
                ruta_segura(&raiz, "index.html")
                    .ok()?
                    .is_file()
                    .then_some(raiz)
            })
    })
}

#[derive(Debug)]
enum Tipo {
    Bun {
        script: String,
        comando: String,
        vite: bool,
        dependencias: bool,
    },
    BunArchivo {
        archivo: String,
        dependencias: bool,
    },
    Uvicorn {
        modulo: String,
    },
}

fn resto_script_vite(comando: &str) -> Option<Vec<&str>> {
    let tokens: Vec<&str> = comando.split_whitespace().collect();
    match tokens.as_slice() {
        ["vite", resto @ ..] => Some(resto.to_vec()),
        ["bun", "--bun", bin, resto @ ..] | ["bun", bin, resto @ ..]
            if matches!(
                *bin,
                "vite"
                    | "./node_modules/.bin/vite"
                    | "node_modules/.bin/vite"
                    | "./node_modules/vite/bin/vite.js"
                    | "node_modules/vite/bin/vite.js"
            ) =>
        {
            Some(resto.to_vec())
        }
        _ => None,
    }
}

pub(crate) fn es_script_vite(comando: &str) -> bool {
    resto_script_vite(comando).is_some()
}

fn args_directos_vite(comando: &str) -> Option<Vec<String>> {
    if comando.contains([';', '&', '|', '>', '<', '`', '\n', '\r']) {
        return None;
    }
    let resto = resto_script_vite(comando)?;
    let mut filtrados = Vec::new();
    let mut i = 0;
    while i < resto.len() {
        let tok = resto[i];
        if tok.contains("$(") || tok.contains('"') || tok.contains('\'') {
            return None;
        }
        if matches!(tok, "--host" | "--port" | "-p") {
            i += 2;
            continue;
        }
        if tok.starts_with("--host=") || tok.starts_with("--port=") || tok == "--strictPort" {
            i += 1;
            continue;
        }
        if tok.contains('$') {
            return None;
        }
        filtrados.push(tok.to_owned());
        i += 1;
    }
    Some(filtrados)
}

fn binario_vite(cwd: &Path, raiz: &Path) -> Option<String> {
    for dir in cwd.ancestors().take_while(|p| p.starts_with(raiz)) {
        for rel in ["node_modules/vite/bin/vite.js", "node_modules/.bin/vite"] {
            let candidato = dir.join(rel);
            if candidato.is_file() {
                return Some(if dir == cwd {
                    rel.to_owned()
                } else {
                    candidato.to_string_lossy().into_owned()
                });
            }
        }
    }
    None
}

pub(crate) fn args_bun_script(
    cwd: &Path,
    raiz: &Path,
    script: &str,
    comando: &str,
    vite: bool,
    puerto: u16,
) -> Vec<String> {
    let puerto_txt = puerto.to_string();
    if vite {
        if let Some(bin) = binario_vite(cwd, raiz) {
            if let Some(extras) = if comando.trim().is_empty() {
                Some(vec![])
            } else {
                args_directos_vite(comando)
            } {
                let mut args = Vec::with_capacity(extras.len() + 7);
                args.push("--bun".into());
                args.push(bin);
                args.extend(extras);
                args.extend([
                    "--host".into(),
                    "127.0.0.1".into(),
                    "--port".into(),
                    puerto_txt,
                    "--strictPort".into(),
                ]);
                return args;
            }
        }
    }
    let mut args = vec!["--bun".into(), "run".into(), script.to_owned()];
    if vite {
        args.extend([
            "--host".into(),
            "127.0.0.1".into(),
            "--port".into(),
            puerto_txt,
            "--strictPort".into(),
        ]);
    }
    args
}

#[derive(Debug)]
struct Proceso {
    cwd: PathBuf,
    tipo: Tipo,
}

impl Proceso {
    fn bun(cwd: PathBuf, scripts: &[&str]) -> Option<Self> {
        let paquete = leer_paquete(&cwd)?;
        let (script, comando) = scripts.iter().find_map(|script| {
            paquete["scripts"][script]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(|s| (*script, s))
        })?;
        Some(Self {
            cwd,
            tipo: Tipo::Bun {
                script: script.into(),
                comando: comando.into(),
                vite: es_script_vite(comando),
                dependencias: usa_dependencias(&paquete),
            },
        })
    }

    fn bun_archivo(repo: &Path, archivo: &str) -> Option<Self> {
        let ruta = ruta_segura(repo, archivo).ok()?;
        if !ruta.is_file() {
            return None;
        }
        let dependencias = leer_paquete(repo).is_some_and(|p| usa_dependencias(&p));
        Some(Self {
            cwd: repo.into(),
            tipo: Tipo::BunArchivo {
                archivo: archivo.into(),
                dependencias,
            },
        })
    }

    fn backend(repo: &Path, nombre: &str) -> Option<Self> {
        let cwd = directorio(repo, nombre)?;
        Self::bun(cwd.clone(), &["dev", "start"]).or_else(|| {
            ["main", "app"].into_iter().find_map(|modulo| {
                let ruta = ruta_segura(&cwd, &format!("{modulo}.py")).ok()?;
                let codigo = leer(&ruta, 128 * 1024)?;
                if !codigo.contains("FastAPI(")
                    || !(codigo.contains("from fastapi import")
                        || codigo.contains("import fastapi"))
                {
                    return None;
                }
                Some(Self {
                    cwd: repo.into(),
                    tipo: Tipo::Uvicorn {
                        modulo: if nombre.is_empty() {
                            format!("{modulo}:app")
                        } else {
                            format!("{nombre}.{modulo}:app")
                        },
                    },
                })
            })
        })
    }

    fn instrucciones(&self, repo: &Path) -> String {
        let comando = match &self.tipo {
            Tipo::Bun { script, .. } => format!("bun --bun run {script}"),
            Tipo::BunArchivo { archivo, .. } => format!("bun --bun {archivo}"),
            Tipo::Uvicorn { modulo } => {
                format!("python3 -m uvicorn {modulo} --host 127.0.0.1 --port 8000")
            }
        };
        self.cwd
            .strip_prefix(repo)
            .ok()
            .filter(|p| !p.as_os_str().is_empty())
            .map_or_else(
                || comando.clone(),
                |p| format!("cd {} && {comando}", p.display()),
            )
    }
}

fn leer(ruta: &Path, maximo: u64) -> Option<String> {
    (ruta.metadata().ok()?.len() <= maximo)
        .then(|| std::fs::read_to_string(ruta).ok())
        .flatten()
}

#[derive(Debug)]
struct Arranque {
    principal: Option<Proceso>,
    backend: Option<Proceso>,
    completo: bool,
    backend_sin_comando: bool,
}

impl Arranque {
    fn detectar(repo: &Path) -> Self {
        let quimera_dev = Proceso::bun(repo.into(), &["quimera:dev"]).filter(|p| match &p.tipo {
            Tipo::Bun { comando, .. }
                if comando.split_whitespace().any(|t| t == "arranque.ts" || t == "./arranque.ts") =>
            {
                repo.join("arranque.ts").is_file()
            }
            _ => true,
        });
        if let Some(principal) = quimera_dev.or_else(|| Proceso::bun_archivo(repo, "arranque.ts")) {
            return Self {
                principal: Some(principal),
                backend: None,
                completo: true,
                backend_sin_comando: false,
            };
        }
        let principal = VISTAS
            .iter()
            .find_map(|nombre| Proceso::bun(directorio(repo, nombre)?, &["dev", "start"]));
        let backend = SERVIDORES
            .iter()
            .find_map(|nombre| Proceso::backend(repo, nombre))
            .or_else(|| {
                principal
                    .is_none()
                    .then(|| Proceso::backend(repo, ""))
                    .flatten()
            });
        let backend_sin_comando = backend.is_none()
            && SERVIDORES.iter().any(|d| {
                [
                    "package.json",
                    "requirements.txt",
                    "pyproject.toml",
                    "Cargo.toml",
                    "go.mod",
                    "main.py",
                    "server.ts",
                    "server.js",
                    "app.py",
                ]
                .iter()
                .any(|p| ruta_segura(repo, &format!("{d}/{p}")).is_ok_and(|ruta| ruta.is_file()))
            });
        Self {
            principal,
            backend,
            completo: false,
            backend_sin_comando,
        }
    }
}

/// Archivo que falta crear cuando hay un backend que todavía no tiene cómo iniciarse.
pub(crate) fn lanzador_pendiente(repo: &Path) -> Option<&'static str> {
    if !Arranque::detectar(repo).backend_sin_comando {
        return None;
    }
    let usa_archivo = leer_paquete(repo).is_some_and(|p| {
        p["scripts"]["quimera:dev"].as_str().is_some_and(|c| {
            c.split_whitespace().any(|t| t == "arranque.ts" || t == "./arranque.ts")
        })
    });
    Some(if usa_archivo { "arranque.ts" } else { "package.json" })
}

pub(crate) fn raiz_js(repo: &Path, vista: bool) -> Option<PathBuf> {
    let carpetas = if vista { VISTAS } else { SERVIDORES };
    carpetas
        .iter()
        .chain([&""])
        .find_map(|nombre| Proceso::bun(directorio(repo, nombre)?, &["dev"]).map(|p| p.cwd))
}

/// Comando para el indicador de Diseño. El servidor de Diseño mantiene su propia política de inicio.
pub fn comandos_diseno(repo: &Path) -> (Option<String>, Option<String>) {
    let a = Arranque::detectar(repo);
    let backend = a.backend.map(|p| p.instrucciones(repo));
    match a.principal {
        Some(p) => (Some(p.instrucciones(repo)), backend),
        None => (backend, None),
    }
}

pub fn requiere_arranque(repo: &Path) -> bool {
    let a = Arranque::detectar(repo);
    a.principal.is_some() || a.backend.is_some() || a.backend_sin_comando
}

/// El proyecto trae un solo comando que inicia frontend, backend y servicios.
pub(crate) fn tiene_lanzador(repo: &Path) -> bool {
    Arranque::detectar(repo).completo
}

pub const PREFIJO_SISTEMA: &str = "Requiere intervención en el sistema.";
pub const PREFIJO_ENTORNO: &str = "No se pudo preparar el entorno de verificación.";

/// Solo señales de infraestructura; un exit 1 o un timeout por sí solos no atribuyen culpa.
pub fn fallo_arranque_motor(texto: &str) -> bool {
    texto.contains("ARRANQUE_MOTOR:")
        || ["MACOS_SANDBOX_", "sandbox_apply:", "sandbox-exec: sandbox"].iter().any(|s| texto.contains(s))
        || (texto.contains("ARRANQUE_FALLIDO:")
            && ["command not found", "exit 127", "Operation not permitted", "Permission denied"]
                .iter().any(|s| texto.contains(s)))
}

mod contrato;
pub use contrato::{comprobar_requisitos, CONTRATO_ARRANQUE, EJEMPLO_ARRANQUE, AVISO_COMANDO_RAIZ};

fn buscar_programa(programa: &str) -> Option<PathBuf> {
    let paths = std::env::var_os("PATH").unwrap_or_default();
    let usuario = std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|h| h.join(".bun/bin"));
    let extras = [
        PathBuf::from("/opt/homebrew/bin"),
        PathBuf::from("/usr/local/bin"),
    ];
    std::env::split_paths(&paths)
        .chain(usuario)
        .chain(extras)
        .filter(|p| p.is_absolute())
        .map(|p| p.join(programa))
        .find(|ruta| {
            let Ok(meta) = ruta.metadata() else {
                return false;
            };
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                meta.is_file() && meta.permissions().mode() & 0o111 != 0
            }
            #[cfg(not(unix))]
            meta.is_file()
        })
}

fn runtime(programa: &str) -> Result<PathBuf, String> {
    buscar_programa(programa).ok_or_else(|| {
        let comando = if programa == "bun" { "brew install oven-sh/bun/bun" } else { "brew install python" };
        format!("{PREFIJO_SISTEMA} Falta {programa}. Ejecuta este comando en tu terminal.\n{comando}\nDespués, vuelve a verificar.")
    })
}

struct Entorno<'a> {
    cache_local: bool,
    repo: &'a Path,
    aislamiento: &'a dyn Aislamiento,
    cancelar: &'a AtomicBool,
    tiempo_ms: u64,
    puertos: [u16; 4],
}

impl Entorno<'_> {
    fn solicitud(
        &self,
        proceso: &Proceso,
        programa: &Path,
        args: Vec<String>,
        puerto: u16,
    ) -> SolicitudAislada {
        let mut env = vec![
            ("HOST".into(), "127.0.0.1".into()),
            ("PORT".into(), puerto.to_string()),
            ("PYTHONDONTWRITEBYTECODE".into(), "1".into()),
            ("QUIMERA_VERIFICACION".into(), "1".into()),
            // La captura usa la web: el lanzador no debe abrir la ventana nativa (Tauri).
            ("QUIMERA_SIN_TAURI".into(), "1".into()),
        ];
        let previa = std::env::var_os("PATH").unwrap_or_default();
        if let Ok(path) = std::env::join_paths(
            std::iter::once(proceso.cwd.join("node_modules/.bin"))
                .chain(programa.parent().map(Path::to_path_buf))
                .chain(std::env::split_paths(&previa)),
        ) {
            env.push(("PATH".into(), path.to_string_lossy().into_owned()));
        }
        for (i, puerto) in self.puertos.iter().enumerate() {
            env.push((format!("QUIMERA_PORT_{}", i + 1), puerto.to_string()));
        }
        if self.puertos[1] != 0 {
            let api = format!("http://127.0.0.1:{}", self.puertos[1]);
            env.extend([
                ("VITE_API_TARGET".into(), api.clone()),
                ("QUIMERA_API_URL".into(), api),
            ]);
        }
        SolicitudAislada {
            limpiar_descendientes: false,
            programa: programa.to_string_lossy().into_owned(),
            args,
            cwd: proceso.cwd.clone(),
            lectura_rx: vec![self.repo.into()],
            escritura_rw: vec![self.repo.into()],
            denegadas: vec![],
            permitir_red: false,
            modo: if puerto == 0 {
                ModoAislamiento::ContenedorEstricto
            } else {
                ModoAislamiento::RecorridoLocal(self.puertos)
            },
            permitir_llavero_agy: false,
            env,
            timeout_ms: Some(self.tiempo_ms),
            silence_timeout_ms: None,
        }
    }

    fn preparar(&self, proceso: &Proceso) -> Result<(), String> {
        if proceso.cwd.join("node_modules").is_dir() { return Ok(()); }
        if !crate::dependencias_stack::instalacion_en_fase() { return Ok(()); }
        let (Tipo::Bun {
            dependencias: true, ..
        }
        | Tipo::BunArchivo {
            dependencias: true, ..
        }) = proceso.tipo
        else {
            return Ok(());
        };
        if [
            "bun.lock",
            "bun.lockb",
            "package-lock.json",
            "npm-shrinkwrap.json",
        ]
        .iter()
        .all(|lock| !ruta_segura(&proceso.cwd, lock).is_ok_and(|p| p.is_file()))
        {
            return Err(format!(
                "Falta un archivo de bloqueo de dependencias en {}. Reintenta la instalación de dependencias del stack desde Quimera.",
                proceso
                    .cwd
                    .strip_prefix(self.repo)
                    .unwrap_or(&proceso.cwd)
                    .display()
            ));
        }
        let mut sol = self.solicitud(
            proceso,
            &runtime("bun")?,
            [
                "install",
                "--frozen-lockfile",
                "--ignore-scripts",
                "--offline",
            ]
            .map(str::to_owned)
            .to_vec(),
            0,
        );
        if let Some(cache) = self.cache_local.then(|| proceso.cwd.join(".quimera-deps/bun"))
            .filter(|p| p.is_dir())
            .or_else(|| std::env::var_os("HOME").map(PathBuf::from).map(|h| h.join(".bun/install/cache")))
            .filter(|p| p.is_dir())
        {
            sol.env.push((
                "BUN_INSTALL_CACHE_DIR".into(),
                cache.to_string_lossy().into_owned(),
            ));
            sol.lectura_rx.push(cache);
        }
        let salida = self.aislamiento.ejecutar_cancelable(&sol, self.cancelar)?;
        if salida.exit_code != 0 {
            return Err(format!(
                "Falló la preparación aislada con bun install --frozen-lockfile --ignore-scripts --offline ({}). {}",
                salida.exit_code,
                diagnostico(&format!("{}\n{}", salida.stderr, salida.stdout))
            ));
        }
        Ok(())
    }

    fn con_proceso<T>(
        &self,
        proceso: &Proceso,
        direccion: SocketAddr,
        usar: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        if matches!(
            proceso.tipo,
            Tipo::Bun {
                dependencias: true,
                ..
            } | Tipo::BunArchivo {
                dependencias: true,
                ..
            }
        )
            && !proceso.cwd.ancestors().take_while(|p| p.starts_with(self.repo))
                .any(|p| p.join("node_modules").is_dir())
        {
            return Err(format!("Faltan dependencias instaladas en la fase: {}. Reintenta la instalación de dependencias desde Quimera.", proceso.cwd.display()));
        }
        let puerto = direccion.port().to_string();
        let (programa, args) = match &proceso.tipo {
            Tipo::Bun {
                script,
                comando,
                vite,
                ..
            } => (
                "bun",
                args_bun_script(
                    &proceso.cwd,
                    self.repo,
                    script,
                    comando,
                    *vite,
                    direccion.port(),
                ),
            ),
            Tipo::BunArchivo { archivo, .. } => ("bun", vec!["--bun".into(), archivo.clone()]),
            Tipo::Uvicorn { modulo } => (
                "python3",
                vec![
                    "-m".into(),
                    "uvicorn".into(),
                    modulo.clone(),
                    "--host".into(),
                    "127.0.0.1".into(),
                    "--port".into(),
                    puerto,
                ],
            ),
        };
        let mut sol = self.solicitud(proceso, &runtime(programa)?, args, direccion.port());
        modulos_enlazados(self.repo, &mut sol.lectura_rx)?;
        let comando = format!("{programa} {}", sol.args.join(" "));
        let detener = AtomicBool::new(false);
        let ultimas = Mutex::new([std::collections::VecDeque::new(), std::collections::VecDeque::new()]);
        let error_http = Mutex::new(None);
        let compilando = Mutex::new(None::<Instant>);
        let linea = |canal: CanalSalida, linea: &str| {
            if compila_en_log(linea) {
                if let Ok(mut ultima) = compilando.lock() { *ultima = Some(Instant::now()); }
            }
            if error_http_en_log(linea) {
                if let Ok(mut error) = error_http.lock() {
                    *error = Some(diagnostico(linea));
                }
            }
            if let Ok(mut canales) = ultimas.lock() {
                let lineas = &mut canales[usize::from(canal == CanalSalida::Stderr)];
                if lineas.len() == 12 {
                    lineas.pop_front();
                }
                lineas.push_back(linea.chars().take(500).collect::<String>());
            }
        };
        std::thread::scope(|hilos| {
            let hilo = hilos.spawn(|| {
                self.aislamiento
                    .ejecutar_cancelable_con_lineas(&sol, &detener, &linea)
            });
            let inicio = Instant::now();
            let resultado = loop {
                if self.cancelar.load(Ordering::Relaxed) {
                    break Err("CANCELLED".into());
                }
                let ultima_compilacion = compilando.lock().ok().and_then(|c| *c);
                if hilo.is_finished() || Instant::now() >= limite_arranque(inicio, ultima_compilacion) {
                    let causa = if hilo.is_finished() { "sin_puerto" } else { "timeout" };
                    break Err(format!(
                        "ARRANQUE_FALLIDO: comando={comando}; causa={causa}; {} no dejó un servidor disponible en {direccion}.",
                        proceso.instrucciones(self.repo)
                    ));
                }
                if TcpStream::connect_timeout(&direccion, Duration::from_millis(80)).is_ok() {
                    break usar(&format!("http://{direccion}"));
                }
                std::thread::sleep(Duration::from_millis(80));
            };
            let termino = hilo.is_finished();
            detener.store(true, Ordering::Relaxed);
            let salida = hilo.join().map_err(|_| "Falló el hilo del servidor.")?;
            if let Err(error) = &salida {
                if error.contains("TERMINATION_UNCONFIRMED") {
                    return Err(error.clone());
                }
            }
            if termino || resultado.is_err() {
                let canales = ultimas
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                let texto = canales.iter().map(|lineas| lineas.iter().cloned().collect::<Vec<_>>().join("\n"))
                    .collect::<Vec<_>>().join("\nstderr:\n");
                let (causa, detalle) = match &salida {
                    Ok(s) if termino && s.exit_code != 0 => (format!(
                        "ARRANQUE_FALLIDO: comando={comando}; causa=exit {}; Código de salida {}.",
                        s.exit_code,
                        s.exit_code
                    ), format!("{}\nstderr:\n{}", diagnostico(&s.stdout), diagnostico(&s.stderr))),
                    Ok(_) => (String::new(), String::new()),
                    Err(e) => (String::new(), e.clone()),
                };
                return resultado
                    .and_then(|valor| {
                        if termino {
                            Err(format!(
                                "{} se detuvo durante el recorrido.",
                                proceso.instrucciones(self.repo)
                            ))
                        } else {
                            Ok(valor)
                        }
                    })
                    .map_err(|e| {
                        let error = format!("{causa} {e} {}", diagnostico(&format!("{texto}\n{detalle}")));
                        let binario_instalado = matches!(proceso.tipo, Tipo::Bun { vite: true, .. })
                            && proceso.cwd.join("node_modules/.bin/vite").is_file();
                        let resolucion_fallida = matches!(&salida, Ok(s) if s.exit_code == 127) && binario_instalado;
                        if fallo_arranque_motor(&error) || resolucion_fallida {
                            format!("{PREFIJO_ENTORNO} ARRANQUE_MOTOR: {error}")
                        } else { error }
                    });
            }
            if let Some(error) = error_http
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .as_ref()
            {
                return Err(format!(
                    "El servidor reportó un error durante el recorrido. {error}"
                ));
            }
            resultado
        })
    }
}

/// Un backend que compila (Rust, Go…) en su primer arranque tarda más que los 15 s de espera.
/// Mientras el registro muestre compilación, la espera se extiende hasta un tope.
const ESPERA_ARRANQUE: Duration = Duration::from_secs(15);
const ESPERA_TRAS_COMPILAR: Duration = Duration::from_secs(20);
const TOPE_ARRANQUE_COMPILANDO: Duration = Duration::from_secs(300);

fn compila_en_log(linea: &str) -> bool {
    let linea = linea.trim_start();
    ["Compiling ", "Building ", "Finished ", "Blocking waiting for file lock", "Downloaded ", "Locking "]
        .iter().any(|p| linea.starts_with(p))
}

fn limite_arranque(inicio: Instant, ultima_compilacion: Option<Instant>) -> Instant {
    let base = inicio + ESPERA_ARRANQUE;
    match ultima_compilacion {
        Some(ultima) => base.max(ultima + ESPERA_TRAS_COMPILAR).min(inicio + TOPE_ARRANQUE_COMPILANDO),
        None => base,
    }
}

fn error_http_en_log(linea: &str) -> bool {
    let codigo = linea
        .split_once("HTTP/")
        .and_then(|(_, resto)| resto.split_ascii_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok());
    codigo.is_some_and(|n| (500..600).contains(&n)) || linea.contains("http proxy error:")
}

pub(crate) fn diagnostico(texto: &str) -> String {
    crate::secretos::redactar(texto)
        .chars()
        .rev()
        .take(3600)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect()
}

/// Ejecuta un lanzador integral o los procesos detectados. La copia se elimina al salir.
pub fn con_app<T>(
    repo: &Path,
    cancelar: &AtomicBool,
    tiempo_ms: u64,
    usar: impl FnOnce(&str, Option<&str>) -> Result<T, String>,
) -> Result<T, String> {
    con_app_preparada(repo, cancelar, tiempo_ms, false, usar)
}

pub(crate) fn con_app_preparada<T>(
    repo: &Path, cancelar: &AtomicBool, tiempo_ms: u64, cache_local: bool,
    usar: impl FnOnce(&str, Option<&str>) -> Result<T, String>,
) -> Result<T, String> {
    for aviso in comprobar_requisitos(repo)? { eprintln!("{aviso}"); }
    let a = Arranque::detectar(repo);
    if a.backend_sin_comando {
        let pendiente = if lanzador_pendiente(repo) == Some("arranque.ts") {
            " package.json ya pide arranque.ts, pero ese archivo todavía no existe."
        } else { "" };
        return Err(format!("Se detectó un backend sin comando compatible. Declara quimera:dev en el package.json raíz para iniciar frontend, backend y servicios.{pendiente}"));
    }
    if a.principal.is_none() && a.backend.is_none() {
        return Err("No se encontró un comando de arranque. Declara quimera:dev en package.json o un script dev en la carpeta de la app.".into());
    }
    let aislamiento = crate::isolation::aislamiento_nativo();
    if aislamiento.nombre() != "macos-sandbox-exec" {
        return Err(format!(
            "{PREFIJO_ENTORNO} Se requiere aislamiento de puertos de loopback."
        ));
    }
    let cantidad = if a.completo {
        4
    } else if a.principal.is_some() && a.backend.is_some() {
        2
    } else {
        1
    };
    let reservas = (0..cantidad)
        .map(|_| TcpListener::bind("127.0.0.1:0"))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| format!("{PREFIJO_ENTORNO} No se pudo reservar un puerto local: {e}"))?;
    let direcciones = reservas
        .iter()
        .map(TcpListener::local_addr)
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|e| e.to_string())?;
    let mut puertos = [0; 4];
    for (p, direccion) in puertos.iter_mut().zip(&direcciones) {
        *p = direccion.port();
    }
    let entorno = Entorno {
        cache_local,
        repo,
        aislamiento: &*aislamiento,
        cancelar,
        tiempo_ms,
        puertos,
    };
    for proceso in a.principal.iter().chain(&a.backend) {
        entorno.preparar(proceso)?;
    }
    if a.completo {
        for nombre in VISTAS.iter().skip(1).chain(SERVIDORES) {
            if let Some(proceso) =
                directorio(repo, nombre).and_then(|cwd| Proceso::bun(cwd, &["dev", "start"]))
            {
                entorno.preparar(&proceso)?;
            }
        }
    }
    drop(reservas);
    match (a.principal, a.backend) {
        (Some(front), Some(back)) => entorno.con_proceso(&back, direcciones[1], |api| {
            entorno.con_proceso(&front, direcciones[0], |web| usar(web, Some(api)))
        }),
        (Some(proceso), None) => {
            entorno.con_proceso(&proceso, direcciones[0], |origen| usar(origen, None))
        }
        (None, Some(proceso)) => entorno.con_proceso(&proceso, direcciones[0], |origen| {
            usar(origen, Some(origen))
        }),
        _ => unreachable!("se validó que existe un arranque"),
    }
}

/// La captura de una fase usa sus archivos actuales, sin ejecutar el código en la copia editable.
pub(crate) fn con_copia_fase<T>(
    repo: &Path,
    usar: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    con_copia_fase_preparada(repo, false, usar)
}

pub(crate) fn con_copia_fase_preparada<T>(
    repo: &Path, cache_local: bool, usar: impl FnOnce(&Path) -> Result<T, String>,
) -> Result<T, String> {
    let temporal = std::env::temp_dir()
        .canonicalize()
        .map_err(|e| e.to_string())?
        .join(format!("quimera-vista-fase-{}", uuid::Uuid::new_v4()));
    crate::datos_locales::crear_directorio(&temporal).map_err(|e| e.to_string())?;
    let temporal = crate::permisos_proceso::Temporal(temporal);
    let archivos = crate::safe_git::git_seguro_crudo(
        repo,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    for archivo in archivos.split_terminator('\0') {
        if archivo
            .split('/')
            .any(|parte| matches!(parte, "node_modules" | "target" | ".quimera"))
            || !crate::scope_audit::patron_valido(archivo)
        {
            continue;
        }
        let origen = ruta_segura(repo, archivo)?;
        if !origen.is_file() {
            continue;
        }
        let destino = temporal.0.join(archivo);
        fs::create_dir_all(destino.parent().ok_or("Falta el directorio de la copia.")?)
            .map_err(|e| e.to_string())?;
        fs::copy(origen, destino).map_err(|e| e.to_string())?;
    }
    // La instalación autorizada conserva su caché en la fase, fuera de Git.
    // La vista previa necesita esa caché para resolver el lock sin acceder a la red.
    for archivo in archivos.split_terminator('\0').filter(|a| a == &"package.json" || a.ends_with("/package.json")) {
        if !temporal.0.join(archivo).is_file() { continue; }
        let carpeta = Path::new(archivo).parent().unwrap_or(Path::new(""));
        let cwd = repo.join(carpeta);
        if leer_paquete(&cwd).is_some_and(|p| usa_dependencias(&p))
            && !cwd.ancestors().take_while(|p| p.starts_with(repo))
                .any(|p| p.join("node_modules").is_dir())
        {
            return Err(format!("Faltan dependencias instaladas en la fase: {}. Reintenta la instalación de dependencias desde Quimera.", cwd.display()));
        }
        let relativa_modulos = carpeta.join("node_modules");
        let modulos = crate::scope_audit::ruta_sin_enlaces(repo, &relativa_modulos.to_string_lossy())?;
        if modulos.is_dir() {
            let modulos = modulos.canonicalize().map_err(|e| e.to_string())?;
            let destino = temporal.0.join(relativa_modulos);
            fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
            // Vite escribe .vite y .vite-temp: las cachés viven en la copia, los paquetes se enlazan.
            for entrada in fs::read_dir(&modulos).map_err(|e| e.to_string())? {
                let entrada = entrada.map_err(|e| e.to_string())?;
                if matches!(entrada.file_name().to_str(), Some(".vite" | ".vite-temp" | ".cache")) { continue; }
                #[cfg(unix)]
                std::os::unix::fs::symlink(entrada.path(), destino.join(entrada.file_name()))
                    .map_err(|e| e.to_string())?;
            }
        }
        if !cache_local { continue; }
        let relativa = carpeta.join(".quimera-deps/bun");
        let cache = crate::scope_audit::ruta_sin_enlaces(repo, &relativa.to_string_lossy())?;
        if cache.is_dir() {
            copiar_cache_bun(&cache, &temporal.0.join(relativa))?;
        }
    }
    usar(&temporal.0)
}

// No seguir enlaces del código ni recorrer dependencias/cachés para construir los permisos.
fn modulos_enlazados(carpeta: &Path, lecturas: &mut Vec<PathBuf>) -> Result<(), String> {
    for entrada in fs::read_dir(carpeta).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        if entrada.file_name() == "node_modules" {
            if tipo.is_dir() {
                for paquete in fs::read_dir(entrada.path()).map_err(|e| e.to_string())? {
                    let paquete = paquete.map_err(|e| e.to_string())?;
                    if !paquete.file_type().map_err(|e| e.to_string())?.is_symlink() { continue; }
                    let destino = fs::read_link(paquete.path()).map_err(|e| e.to_string())?;
                    if let Some(origen) = destino.parent().filter(|p| p.is_absolute() && p.ends_with("node_modules")) {
                        let origen = origen.canonicalize().map_err(|e| e.to_string())?;
                        if !lecturas.contains(&origen) { lecturas.push(origen); }
                    }
                }
            }
        } else if tipo.is_dir() && !matches!(entrada.file_name().to_str(), Some(".git" | ".quimera-deps" | "target")) {
            modulos_enlazados(&entrada.path(), lecturas)?;
        }
    }
    Ok(())
}

fn copiar_cache_bun(origen: &Path, destino: &Path) -> Result<(), String> {
    let raiz = origen.canonicalize().map_err(|e| e.to_string())?;
    copiar_cache_bun_bajo(&raiz, destino, &raiz)
}

fn copiar_cache_bun_bajo(origen: &Path, destino: &Path, raiz: &Path) -> Result<(), String> {
    fs::create_dir_all(destino).map_err(|e| e.to_string())?;
    for entrada in fs::read_dir(origen).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        let destino = destino.join(entrada.file_name());
        if tipo.is_dir() {
            copiar_cache_bun_bajo(&entrada.path(), &destino, raiz)?;
        } else if tipo.is_file() {
            fs::copy(entrada.path(), destino).map_err(|e| e.to_string())?;
        } else if tipo.is_symlink() {
            #[cfg(unix)]
            {
                let enlace = fs::read_link(entrada.path()).map_err(|e| e.to_string())?;
                if enlace.is_relative() && entrada.path().canonicalize().is_ok_and(|p| p.starts_with(raiz)) {
                    std::os::unix::fs::symlink(enlace, destino).map_err(|e| e.to_string())?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(all(test, target_os = "macos"))]
#[path = "arranque_proyecto/vite_real.rs"]
mod vite_real;

#[cfg(all(test, target_os = "macos"))]
#[path = "arranque_proyecto/vite_library.rs"]
mod vite_library;

#[cfg(all(test, target_os = "macos"))]
#[path = "arranque_proyecto/copia_visual.rs"]
mod copia_visual;
