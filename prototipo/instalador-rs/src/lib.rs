//! Motor independiente de instalación de dependencias para Quimera.
//!
//! Corre fuera de las fases de Fiber, usa el catálogo de `dependencias-rs`,
//! escribe exclusiones solo en `.git/info/exclude` (nunca en `.gitignore`)
//! y confirma únicamente lockfiles del catálogo en su propio commit.

mod git;
mod proyecto;
mod proyecto_cargo;
pub use proyecto_cargo::{ProyectoCargo, manifiestos_rust};
pub use proyecto::{Dependencia, dependencias_omitidas, instalar_proyecto, instalar_proyecto_con_cargo, validar_dependencias};

use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    time::Instant,
};

pub const MENSAJE_COMMIT: &str = "Dependencias del proyecto";
pub const CACHES_PRUEBAS: &[&str] = &["coverage", ".pytest_cache", "__pycache__", ".vitest",
    "test-results", ".svelte-kit", ".next", ".fiber-tmp"];

const NOMBRES_LOCKFILE: &[&str] = &[
    "bun.lock",
    "bun.lockb",
    "package-lock.json",
    "npm-shrinkwrap.json",
    "pnpm-lock.yaml",
    "yarn.lock",
    "Cargo.lock",
    "go.sum",
    "pubspec.lock",
    "uv.lock",
    "poetry.lock",
    "composer.lock",
    "Gemfile.lock",
    "packages.lock.json",
    "gradle.lockfile",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PasoInstalacion {
    pub ecosistema: String,
    pub carpeta: String,
    pub comando: String,
    pub ejecuta_codigo_al_instalar: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PlanInstalacion {
    pub pasos: Vec<PasoInstalacion>,
    pub ignorar: Vec<String>,
    pub lockfiles_permitidos: Vec<String>,
    pub faltantes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComandoInstalacion {
    pub ecosistema: String,
    pub repo: PathBuf,
    pub carpeta: String,
    pub comando: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SalidaComando {
    pub exito: bool,
    pub codigo: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

pub trait EjecutorComando: Send + Sync {
    fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String>;
}

#[derive(Clone, Copy, Debug, Default)]
pub struct EjecutorReal;

fn validar_bandera_sin_scripts(ecosistema: &str, comando: &str) -> Result<(), String> {
    if comando.trim().is_empty() {
        return Err(format!("El comando de instalación de {ecosistema} está vacío."));
    }
    let valido = match ecosistema {
        "Bun" | "npm" | "pnpm" => comando.split_whitespace().any(|t| t == "--ignore-scripts"),
        "Yarn" => {
            comando.split_whitespace().any(|t| t == "--ignore-scripts")
                || (comando.contains("YARN_ENABLE_SCRIPTS=false")
                    && comando.split_whitespace().any(|t| t == "--mode=skip-build"))
        }
        "Composer" => comando.split_whitespace().any(|t| t == "--no-scripts"),
        _ => true,
    };
    if valido {
        Ok(())
    } else {
        Err(format!(
            "El comando de {ecosistema} debe incluir la bandera del catálogo para no ejecutar scripts."
        ))
    }
}

impl EjecutorComando for EjecutorReal {
    fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String> {
        validar_bandera_sin_scripts(&comando.ecosistema, &comando.comando)?;

        let tmpdir = git::ruta_sin_enlaces(&comando.repo, ".quimera-deps/tmp")?;
        fs::create_dir_all(&tmpdir)
            .map_err(|e| format!("No se pudo crear el directorio temporal de instalación: {e}"))?;

        #[cfg(unix)]
        let mut cmd = {
            let mut c = Command::new("/bin/sh");
            c.arg("-c").arg(&comando.comando);
            c
        };
        #[cfg(windows)]
        let mut cmd = {
            let mut c = Command::new("cmd");
            c.arg("/C").arg(&comando.comando);
            c
        };

        cmd.env_clear();
        for var in ["PATH", "HOME", "LANG"] {
            if let Some(valor) = std::env::var_os(var) {
                cmd.env(var, valor);
            }
        }
        cmd.env("TMPDIR", &tmpdir);
        #[cfg(windows)]
        {
            for var in ["SYSTEMROOT", "COMSPEC"] {
                if let Some(valor) = std::env::var_os(var) {
                    cmd.env(var, valor);
                }
            }
            cmd.env("TEMP", &tmpdir);
            cmd.env("TMP", &tmpdir);
        }

        let salida = cmd
            .current_dir(&comando.repo)
            .output()
            .map_err(|e| format!("No se pudo iniciar el comando de instalación: {e}"))?;
        Ok(SalidaComando {
            exito: salida.status.success(),
            codigo: salida.status.code(),
            stdout: String::from_utf8_lossy(&salida.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&salida.stderr).into_owned(),
        })
    }
}

pub struct OpcionesInstalacion {
    pub permitir_codigo_al_instalar: bool,
    pub verificar_faltantes: bool,
    ejecutor: Option<Arc<dyn EjecutorComando>>,
}

impl Default for OpcionesInstalacion {
    fn default() -> Self {
        Self {
            permitir_codigo_al_instalar: false,
            verificar_faltantes: true,
            ejecutor: None,
        }
    }
}

impl OpcionesInstalacion {
    pub fn con_ejecutor(ejecutor: impl EjecutorComando + 'static) -> Self {
        Self {
            permitir_codigo_al_instalar: false,
            verificar_faltantes: false,
            ejecutor: Some(Arc::new(ejecutor)),
        }
    }

    pub fn permitir_codigo(mut self, permitir: bool) -> Self {
        self.permitir_codigo_al_instalar = permitir;
        self
    }

    pub fn verificar_faltantes(mut self, verificar: bool) -> Self {
        self.verificar_faltantes = verificar;
        self
    }

    fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String> {
        match &self.ejecutor {
            Some(propio) => propio.ejecutar(comando),
            None => EjecutorReal.ejecutar(comando),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ResultadoInstalacion {
    pub lockfiles: Vec<String>,
    pub commit: Option<String>,
    pub duracion_ms: u64,
}

fn es_lockfile(ruta: &str) -> bool {
    Path::new(ruta)
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|nombre| NOMBRES_LOCKFILE.contains(&nombre))
}

/// Detecta gestores de dependencias en el repositorio usando el catálogo de `dependencias-rs`.
/// Nunca lee comandos escritos por el agente.
pub fn planificar(repo: &Path) -> Result<Option<PlanInstalacion>, String> {
    let raiz = git::raiz_repo(repo)?;
    let rutas = git::archivos_visibles(&raiz)?;
    let plan = dependencias_rs::planificar_app(
        rutas.iter().map(String::as_str),
        |dir| {
            let pubspec = if dir.is_empty() {
                raiz.join("pubspec.yaml")
            } else {
                raiz.join(dir).join("pubspec.yaml")
            };
            fs::read_to_string(pubspec).is_ok_and(|yaml| {
                yaml.lines()
                    .any(|l| l.trim() == "sdk: flutter" || l.trim() == "flutter:")
            })
        },
        std::env::var_os("PATH").as_deref(),
    )?;

    if plan.pasos.is_empty() {
        return Ok(None);
    }

    let mut ignorar: Vec<String> = Vec::new();
    for patron in ["node_modules/", ".quimera-deps/"]
        .into_iter()
        .chain(plan.ignorar.iter().copied())
    {
        if !ignorar.iter().any(|p| p == patron) {
            ignorar.push(patron.to_owned());
        }
    }

    let lockfiles_permitidos: Vec<String> = plan
        .archivos_instalacion()
        .into_iter()
        .filter(|ruta| es_lockfile(ruta))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let pasos = plan
        .pasos
        .into_iter()
        .map(|p| PasoInstalacion {
            ecosistema: p.ecosistema.to_owned(),
            carpeta: p.carpeta,
            comando: p.instalar,
            ejecuta_codigo_al_instalar: p.ejecuta_codigo_al_instalar,
        })
        .collect();

    Ok(Some(PlanInstalacion {
        pasos,
        ignorar,
        lockfiles_permitidos,
        faltantes: plan.faltantes,
    }))
}

/// Ejecuta la instalación en el repositorio dado, actualiza `.git/info/exclude`
/// (nunca `.gitignore`), verifica que solo cambien lockfiles del catálogo y, si
/// hubo cambios, crea un único commit «Quimera: dependencias instaladas».
pub fn instalar(
    repo: &Path,
    plan: &PlanInstalacion,
    opciones: &OpcionesInstalacion,
) -> Result<ResultadoInstalacion, String> {
    let limpio = git::estado_cambios(repo)?.is_empty();
    let resultado = instalar_interno(repo, plan, opciones, &[], None);
    if resultado.is_err() && limpio { git::revertir_cambios(repo, &git::estado_cambios(repo)?)?; }
    resultado
}

fn detalle_fallo(salida: &SalidaComando, ecosistema: &str) -> String {
    let stderr = salida.stderr.trim();
    let stdout = salida.stdout.trim();
    if stderr.is_empty() {
        return if stdout.is_empty() { format!("código {:?}", salida.codigo) } else { stdout.to_owned() };
    }
    if ecosistema != "Cargo" {
        return stderr.to_owned();
    }
    let mut detalle = match stderr.split_once("\nerror:") {
        Some((previo, error)) if !stderr.starts_with("error:") => format!("error:{error}\n{previo}"),
        _ => stderr.to_owned(),
    };
    if !stdout.is_empty() {
        detalle.push('\n');
        detalle.push_str(stdout);
    }
    detalle
}

fn instalar_interno(
    repo: &Path, plan: &PlanInstalacion, opciones: &OpcionesInstalacion,
    manifiestos: &[String], lock_cargo_a_actualizar: Option<&str>,
) -> Result<ResultadoInstalacion, String> {
    let inicio = Instant::now();
    let raiz = git::raiz_repo(repo)?;
    let head_inicial = git::head_sha(&raiz)
        .map_err(|_| "El repositorio debe tener al menos un commit antes de instalar.".to_owned())?;
    let rama_inicial = git::rama_actual(&raiz)?;

    if plan.pasos.is_empty() {
        return Ok(ResultadoInstalacion {
            lockfiles: Vec::new(),
            commit: None,
            duracion_ms: inicio.elapsed().as_millis() as u64,
        });
    }

    for paso in &plan.pasos {
        validar_bandera_sin_scripts(&paso.ecosistema, &paso.comando)?;
    }

    if opciones.verificar_faltantes && !plan.faltantes.is_empty() {
        return Err(plan.faltantes.join(" "));
    }

    if !opciones.permitir_codigo_al_instalar
        && plan.pasos.iter().any(|p| p.ejecuta_codigo_al_instalar)
    {
        return Err(
            "El plan puede ejecutar código al instalar y requiere aprobación explícita.".into(),
        );
    }

    let sucios_antes = git::estado_cambios(&raiz)?;
    if sucios_antes.iter().any(|c| !manifiestos.contains(&c.ruta)) {
        return Err(
            "El repositorio tiene cambios sin confirmar antes de instalar dependencias.".into(),
        );
    }

    let mut patrones_exclude: Vec<String> = Vec::new();
    patrones_exclude.extend(CACHES_PRUEBAS.iter().map(|p| format!("{p}/")));
    for patron in ["node_modules/", ".quimera-deps/"]
        .into_iter()
        .chain(plan.ignorar.iter().map(String::as_str))
    {
        if !patrones_exclude.iter().any(|p| p == patron) {
            patrones_exclude.push(patron.to_owned());
        }
    }
    git::actualizar_info_exclude(&raiz, &patrones_exclude)?;
    let manifiestos_antes: Vec<_> = manifiestos.iter().map(|ruta| {
        let archivo = git::ruta_sin_enlaces(&raiz, ruta)?;
        fs::read(archivo).map(|bytes| (ruta.clone(), bytes)).map_err(|e| e.to_string())
    }).collect::<Result<_, String>>()?;

    // Un lock ajeno no demuestra una resolución segura: el gestor debe regenerarlo.
    let registro = git::registro_locks(&raiz);
    let mut locks_resueltos = BTreeSet::new();
    let mut locks_borrados = BTreeSet::new();
    let mut cargo_base_ajeno = None;
    for ruta in &plan.lockfiles_permitidos {
        let archivo = git::ruta_sin_enlaces(&raiz, ruta)?;
        if !archivo.is_file() {
            continue;
        }
        if git::lockfile_propio(&raiz, ruta, &registro)? {
            locks_resueltos.insert(ruta.clone());
        } else if Some(ruta.as_str()) == lock_cargo_a_actualizar {
            // Al agregar crates, Cargo usa el lock anterior para conservar las versiones compatibles.
            cargo_base_ajeno = Some((ruta, git::hash_lock(&raiz, ruta)?));
        } else {
            fs::remove_file(archivo).map_err(|e| format!("No se pudo regenerar {ruta}: {e}"))?;
            locks_borrados.insert(Path::new(ruta));
            locks_resueltos.insert(ruta.clone());
        }
    }

    let mut reemplazos = BTreeMap::new();
    for paso in &plan.pasos {
        let (a, b) = match paso.ecosistema.as_str() {
            "Bun" => ("bun.lock", "bun.lockb"),
            "npm" => ("package-lock.json", "npm-shrinkwrap.json"),
            _ => continue,
        };
        let carpeta = Path::new(&paso.carpeta);
        for (anterior, alternativo) in [(a, b), (b, a)] {
            let anterior = carpeta.join(anterior);
            let alternativo = carpeta.join(alternativo);
            if locks_borrados.contains(anterior.as_path())
                && let Some(ruta) = plan
                    .lockfiles_permitidos
                    .iter()
                    .find(|r| Path::new(r) == alternativo)
            {
                let era_ausente = !locks_borrados.contains(alternativo.as_path())
                    && fs::symlink_metadata(raiz.join(&alternativo))
                        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound);
                reemplazos.insert(anterior, (ruta.as_str(), era_ausente));
            }
        }
    }

    let real = EjecutorReal;
    let ejecutor: &dyn EjecutorComando = match &opciones.ejecutor {
        Some(custom) => custom.as_ref(),
        None => &real,
    };

    for paso in &plan.pasos {
        let nombre_lock = match paso.ecosistema.as_str() {
            "Cargo" => Some("Cargo.lock"),
            "Yarn" => Some("yarn.lock"),
            "uv" => Some("uv.lock"),
            ".NET" => Some("packages.lock.json"),
            "Dart" | "Flutter" => Some("pubspec.lock"),
            "Bundler" => Some("Gemfile.lock"),
            "Go" => Some("go.sum"),
            "Gradle" => Some("gradle.lockfile"),
            _ => None,
        };
        let regenerar = nombre_lock.is_some_and(|nombre| {
            locks_borrados.contains(Path::new(&paso.carpeta).join(nombre).as_path())
        });
        let comando = ComandoInstalacion {
            ecosistema: paso.ecosistema.clone(),
            repo: raiz.clone(),
            carpeta: paso.carpeta.clone(),
            comando: if regenerar {
                dependencias_rs::comando_para_regenerar_lock(&paso.ecosistema, &paso.comando)
            } else {
                paso.comando.clone()
            },
        };
        let resultado = ejecutor.ejecutar(&comando);
        match resultado {
            Ok(salida) if salida.exito => {}
            Ok(salida) => {
                let _ = git::restaurar_head_y_rama(&raiz, &head_inicial, rama_inicial.as_deref());
                let detalle = detalle_fallo(&salida, &paso.ecosistema);
                return Err(format!(
                    "Falló la instalación de {}: {detalle}",
                    paso.ecosistema
                ));
            }
            Err(error) => {
                let _ = git::restaurar_head_y_rama(&raiz, &head_inicial, rama_inicial.as_deref());
                return Err(format!(
                    "Error al ejecutar la instalación de {}: {error}",
                    paso.ecosistema
                ));
            }
        }
    }

    let head_despues = git::head_sha(&raiz)?;
    let rama_despues = git::rama_actual(&raiz)?;
    if head_despues != head_inicial || rama_despues != rama_inicial {
        git::restaurar_head_y_rama(&raiz, &head_inicial, rama_inicial.as_deref())?;
        return Err(format!(
            "La instalación alteró HEAD o la rama actual y se restauró al estado inicial ({head_inicial})."
        ));
    }

    for (ruta, bytes) in &manifiestos_antes {
        if fs::read(git::ruta_sin_enlaces(&raiz, ruta)?).ok().as_ref() != Some(bytes) {
            git::restaurar_head_y_rama(&raiz, &head_inicial, rama_inicial.as_deref())?;
            return Err(format!("La instalación alteró el manifiesto {ruta}; se restauró el proyecto."));
        }
    }
    // Las fases offline necesitan la resolución actualizada aunque el proyecto ignore el lock.
    if let Some(ruta) = lock_cargo_a_actualizar
        && plan.lockfiles_permitidos.iter().any(|p| p == ruta)
        && git::ruta_sin_enlaces(&raiz, ruta)?.is_file()
    {
        git::git_crudo(&raiz, &["add", "--force", "--", ruta])?;
    }
    let mut cambios = git::estado_cambios(&raiz)?;
    if cambios.is_empty() && locks_borrados.is_empty() {
        return Ok(ResultadoInstalacion {
            lockfiles: Vec::new(),
            commit: None,
            duracion_ms: inicio.elapsed().as_millis() as u64,
        });
    }

    let permitidos: BTreeSet<&str> = plan
        .lockfiles_permitidos
        .iter()
        .chain(manifiestos)
        .map(String::as_str)
        .collect();
    let mut ajenos: Vec<String> = Vec::new();
    let mut lockfiles: Vec<String> = Vec::new();

    for cambio in &cambios {
        let archivo = git::ruta_sin_enlaces(&raiz, &cambio.ruta);
        let permitido = permitidos.contains(cambio.ruta.as_str())
            && archivo.as_ref().is_ok_and(|p| p.is_file());
        let reemplazado = reemplazos
            .get(Path::new(&cambio.ruta))
            .is_some_and(|&(ruta, _)| {
                archivo.is_ok_and(|p| {
                    fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
                }) && git::ruta_sin_enlaces(&raiz, ruta)
                    .ok()
                    .and_then(|p| p.metadata().ok())
                    .is_some_and(|meta| meta.is_file() && meta.len() > 0)
                    && (cambios.iter().any(|c| c.ruta == ruta) || git::existe_en_head(&raiz, ruta))
            });
        if permitido || reemplazado {
            lockfiles.push(cambio.ruta.clone());
        } else {
            ajenos.push(cambio.ruta.clone());
        }
    }

    if !ajenos.is_empty() {
        // Git no enumera los reemplazos nuevos que quedaron ignorados.
        for &(ruta, era_ausente) in reemplazos.values() {
            if era_ausente
                && !cambios.iter().any(|c| c.ruta == ruta)
                && !git::existe_en_head(&raiz, ruta)
                && git::ruta_sin_enlaces(&raiz, ruta).is_ok_and(|p| p.is_file())
            {
                cambios.push(git::CambioGit {
                    ruta: ruta.to_owned(),
                    es_nuevo: true,
                });
            }
        }
        git::revertir_cambios(&raiz, &cambios)?;
        return Err(format!(
            "La instalación modificó archivos fuera del catálogo de lockfiles y fue revertida: {}",
            ajenos.join(", ")
        ));
    }

    lockfiles.sort();
    lockfiles.dedup();
    for ruta in &lockfiles {
        if es_lockfile(ruta) && plan.lockfiles_permitidos.contains(ruta) {
            locks_resueltos.insert(ruta.clone());
        }
    }
    if let Some((ruta, hash_previo)) = cargo_base_ajeno
        && locks_resueltos.contains(ruta)
        && git::hash_lock(&raiz, ruta)? == hash_previo
    {
        locks_resueltos.remove(ruta);
    }

    let commit = git::confirmar_lockfiles(&raiz, &lockfiles, MENSAJE_COMMIT)?;
    git::registrar_instalacion(&raiz, &commit)?;
    git::registrar_locks(&raiz, locks_resueltos)?;
    lockfiles.retain(|ruta| es_lockfile(ruta) && raiz.join(ruta).is_file());

    Ok(ResultadoInstalacion {
        lockfiles,
        commit: Some(commit),
        duracion_ms: inicio.elapsed().as_millis() as u64,
    })
}
