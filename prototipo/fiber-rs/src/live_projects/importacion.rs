mod clonado;

use clonado::clonar;
use std::{
    fs,
    io::Write,
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    datos_locales,
    safe_git::{git_seguro, head_sha},
};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "tipo", content = "valor", rename_all = "snake_case")]
pub enum Origen {
    Github(String),
    Carpeta(String),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Importado {
    #[serde(flatten)]
    pub proyecto: super::ProyectoLive,
    pub origen: Origen,
    pub url: Option<String>,
    pub rama: String,
    pub nota: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destino {
    Predeterminado,
    Existente,
    Alterno,
}

#[derive(Serialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Resultado {
    Importado { proyecto: Importado },
    Existe { ruta: String, utilizable: bool },
}

pub fn url_github(url: &str) -> Result<String, String> {
    const ERROR: &str =
        "Usa una URL con el formato https://github.com/dueño/repositorio o su forma .git.";
    let ruta = url
        .trim()
        .strip_prefix("https://github.com/")
        .ok_or(ERROR)?;
    let (dueno, repo) = ruta.split_once('/').ok_or(ERROR)?;
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    let valido = |s: &str, extra: &[u8]| {
        !s.is_empty()
            && !s.starts_with('-')
            && s.bytes()
                .all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
    };
    if dueno.len() > 39
        || dueno.ends_with('-')
        || !valido(dueno, b"-")
        || repo.len() > 100
        || matches!(repo, "." | ".." | ".git")
        || !valido(repo, b"-_.")
    {
        return Err(ERROR.into());
    }
    Ok(format!("https://github.com/{dueno}/{repo}"))
}

fn rama_en(segundos: u64) -> String {
    // Conversión del día Unix al calendario gregoriano en UTC.
    let dias = segundos / 86_400 + 719_468;
    let era = dias / 146_097;
    let dia_era = dias % 146_097;
    let ano_era = (dia_era - dia_era / 1460 + dia_era / 36_524 - dia_era / 146_096) / 365;
    let dia_ano = dia_era - (365 * ano_era + ano_era / 4 - ano_era / 100);
    let marzo = (5 * dia_ano + 2) / 153;
    let dia = dia_ano - (153 * marzo + 2) / 5 + 1;
    let mes = if marzo < 10 { marzo + 3 } else { marzo - 9 };
    let ano = ano_era + era * 400 + u64::from(mes < 3);
    format!("quimera/mejoras-{ano:04}-{mes:02}-{dia:02}")
}

fn copiar(
    origen: &Path,
    destino: &Path,
    cuenta: &mut usize,
    cancelado: &impl Fn() -> bool,
) -> Result<(), String> {
    fs::create_dir(destino).map_err(|e| e.to_string())?;
    for entrada in fs::read_dir(origen).map_err(|e| e.to_string())? {
        if cancelado() {
            return Err("Importación cancelada.".into());
        }
        let entrada = entrada.map_err(|e| e.to_string())?;
        let nombre = entrada.file_name();
        if [".git", ".quimera", ".DS_Store"]
            .iter()
            .any(|n| nombre.eq_ignore_ascii_case(n))
        {
            continue;
        }
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        let destino = destino.join(nombre);
        if tipo.is_dir() {
            copiar(&entrada.path(), &destino, cuenta, cancelado)?;
        } else if tipo.is_file() {
            fs::copy(entrada.path(), destino).map_err(|e| e.to_string())?;
            *cuenta += 1;
        } else {
            return Err("La carpeta sin Git contiene enlaces o archivos especiales. Elige un repositorio Git o una carpeta de archivos regulares.".into());
        }
    }
    Ok(())
}

pub fn guardar_json(ruta: &Path, valor: &impl Serialize) -> Result<(), String> {
    let temporal = ruta.with_extension(format!("{}.tmp", Uuid::new_v4()));
    let bytes = serde_json::to_vec(valor).map_err(|e| e.to_string())?;
    let resultado = datos_locales::opciones_archivo()
        .write(true)
        .create_new(true)
        .open(&temporal)
        .and_then(|mut f| {
            f.write_all(&bytes)?;
            f.sync_all()
        })
        .and_then(|()| fs::rename(&temporal, ruta));
    if resultado.is_err() {
        let _ = fs::remove_file(temporal);
    }
    resultado.map_err(|e| format!("No se pudo guardar la importación: {e}"))
}

pub fn leer(base: &Path, repo: &Path) -> Result<Importado, String> {
    let raiz = base
        .canonicalize()
        .map_err(|_| "No hay importaciones en este equipo.")?;
    let repo = repo
        .canonicalize()
        .map_err(|_| "El repositorio importado ya no está disponible.")?;
    let carpeta = repo
        .parent()
        .filter(|p| p.parent() == Some(raiz.as_path()) && repo.ends_with("repo"))
        .ok_or("El repositorio está fuera de la carpeta de importaciones de Quimera.")?;
    let datos = fs::read(carpeta.join("importacion.json"))
        .map_err(|_| "No se encontró el registro de la importación.")?;
    let importado: Importado = serde_json::from_slice(&datos)
        .map_err(|_| "El registro de la importación no es válido.")?;
    if Path::new(&importado.proyecto.repo_root) != repo {
        return Err("La ruta registrada no coincide con el repositorio.".into());
    }
    Ok(importado)
}

/// Los worktrees de fase usan sus propias ramas. La copia principal importada
/// solo recibe trabajo e integraciones en la rama registrada al importar.
pub(crate) fn comprobar_rama(repo: &Path) -> Result<(), String> {
    let Some(base) = repo.parent().and_then(Path::parent) else {
        return Ok(());
    };
    if !repo.ends_with("repo") || !base.ends_with("live-projects/importados") {
        return Ok(());
    }
    let importado = leer(base, repo)?;
    let rama = git_seguro(repo, &["branch", "--show-current"])?;
    if rama != importado.rama {
        return Err(format!(
            "Vuelve a la rama de trabajo {} antes de continuar.",
            importado.rama
        ));
    }
    Ok(())
}

pub fn importar(
    base: &Path,
    origen: Origen,
    destino: Destino,
    token: Option<&str>,
    cancelado: impl Fn() -> bool,
    progreso: impl Fn(&str) + Send + Sync + Clone + 'static,
) -> Result<Resultado, String> {
    let origen = match origen {
        Origen::Github(url) => Origen::Github(url_github(&url)?),
        Origen::Carpeta(ruta) => {
            let ruta = Path::new(&ruta);
            if !ruta.is_absolute() {
                return Err("Elige una carpeta con el selector del sistema.".into());
            }
            let ruta = ruta
                .canonicalize()
                .map_err(|_| "No se pudo abrir la carpeta elegida.")?;
            if !ruta.is_dir() {
                return Err("Elige una carpeta, no un archivo.".into());
            }
            Origen::Carpeta(ruta.to_str().ok_or("La ruta debe usar UTF-8.")?.into())
        }
    };
    datos_locales::crear_directorio(base).map_err(|e| e.to_string())?;
    let base = base.canonicalize().map_err(|e| e.to_string())?;
    if let Origen::Carpeta(ruta) = &origen {
        let ruta = Path::new(ruta);
        if base.starts_with(ruta) || ruta.starts_with(&base) {
            return Err("Elige una carpeta ajena al almacén de importación de Quimera.".into());
        }
    }
    let nombre = match &origen {
        Origen::Github(url) => url.rsplit('/').next().unwrap_or("").to_owned(),
        Origen::Carpeta(ruta) => Path::new(ruta)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_owned(),
    };
    if nombre.trim().is_empty() {
        return Err("La carpeta requiere un nombre.".into());
    }
    let clave = match &origen {
        Origen::Github(url) => url.to_ascii_lowercase().into_bytes(),
        Origen::Carpeta(path) => path.as_bytes().to_vec(),
    };
    let id = Uuid::new_v4();
    let carpeta = base.join(if matches!(destino, Destino::Alterno) {
        id.to_string()
    } else {
        format!("{:x}", Sha256::digest(clave))
    });
    let repo = carpeta.join("repo");
    repo.to_str().ok_or("La ruta debe usar UTF-8.")?;
    let existente = || {
        leer(&base, &repo)
            .ok()
            .filter(|p| match (&p.origen, &origen) {
                (Origen::Github(a), Origen::Github(b)) => a.eq_ignore_ascii_case(b),
                (a, b) => a == b,
            })
            .filter(|p| {
                git_seguro(&repo, &["branch", "--show-current"])
                    .ok()
                    .as_ref()
                    == Some(&p.rama)
            })
    };

    if matches!(destino, Destino::Existente) {
        return existente().map(|proyecto| Resultado::Importado { proyecto })
            .ok_or_else(|| "La copia existente no pertenece a esta importación o ya no está en su rama de trabajo.".into());
    }
    match fs::create_dir(&carpeta) {
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Ok(Resultado::Existe {
                ruta: repo.to_string_lossy().into_owned(),
                utilizable: existente().is_some(),
            })
        }
        Err(e) => {
            return Err(format!(
                "No se pudo reservar una carpeta de importación: {e}"
            ))
        }
        Ok(()) => {}
    }
    let resultado = (|| {
        let mut nota = None;
        let url = match &origen {
            Origen::Github(url) => {
                clonar(&base, &repo, &origen, token, &cancelado, &progreso)?;
                Some(url.clone())
            }
            Origen::Carpeta(ruta) => {
                let ruta = Path::new(ruta);
                if ruta.join(".git").symlink_metadata().is_ok() {
                    head_sha(ruta).map_err(|_| {
                        "El repositorio de la carpeta no tiene commits disponibles."
                    })?;
                    if !git_seguro(
                        ruta,
                        &[
                            "--no-optional-locks",
                            "status",
                            "--porcelain",
                            "--untracked-files=normal",
                        ],
                    )?
                    .is_empty()
                    {
                        nota = Some("La copia de Git incluye el último commit de la carpeta. Los cambios locales quedaron en la carpeta original.".into());
                    }
                    let remoto = git_seguro(
                        ruta,
                        &[
                            "config",
                            "--local",
                            "--no-includes",
                            "--get",
                            "remote.origin.url",
                        ],
                    )
                    .ok()
                    .and_then(|url| url_github(&url).ok());
                    clonar(&base, &repo, &origen, None, &cancelado, &progreso)?;
                    git_seguro(&repo, &["remote", "remove", "origin"])?;
                    if let Some(url) = &remoto {
                        git_seguro(&repo, &["remote", "add", "origin", &format!("{url}.git")])?;
                    }
                    remoto
                } else {
                    progreso("Copiando los archivos de la carpeta…");
                    let mut cuenta = 0;
                    copiar(ruta, &repo, &mut cuenta, &cancelado)?;
                    if cuenta == 0 {
                        return Err("La carpeta no contiene archivos importables.".into());
                    }
                    git_seguro(&repo, &["init", "--template=", "-b", "main"])?;
                    git_seguro(&repo, &["add", "-A", "--", "."])?;
                    git_seguro(
                        &repo,
                        &[
                            "-c",
                            "user.name=Quimera",
                            "-c",
                            "user.email=quimera@local.invalid",
                            "commit",
                            "-m",
                            "Punto de partida de Quimera",
                        ],
                    )?;
                    None
                }
            }
        };
        if cancelado() {
            return Err("Importación cancelada.".into());
        }
        progreso("Preparando la rama de trabajo…");
        let mut rama = rama_en(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs(),
        );
        if !git_seguro(&repo, &["branch", "--list", &rama])?.is_empty() {
            rama.push('-');
            rama.push_str(&id.simple().to_string()[..8]);
        }
        git_seguro(&repo, &["switch", "--no-track", "-c", &rama])?;
        git_seguro(&repo, &["config", "--local", "push.default", "nothing"])?;
        let proyecto = Importado {
            proyecto: super::ProyectoLive::listo(id.to_string(), nombre, &repo, head_sha(&repo)?),
            origen,
            url,
            rama,
            nota,
        };
        if cancelado() {
            return Err("Importación cancelada.".into());
        }
        guardar_json(&carpeta.join("importacion.json"), &proyecto)?;
        Ok(Resultado::Importado { proyecto })
    })();
    if resultado.is_err() {
        let _ = fs::remove_dir_all(&carpeta);
    }
    resultado
}

#[cfg(test)]
mod tests;
