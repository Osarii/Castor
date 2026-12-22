use super::Origen;
use crate::{proceso, safe_git::comando_git_local};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::{path::Path, process::Command, time::Duration};

pub(super) fn comando_clon(
    base: &Path,
    origen: &Origen,
    repo: &Path,
    token: Option<&str>,
) -> Command {
    let mut cmd = comando_git_local(base);
    cmd.env("LC_ALL", "C").args([
        "-c",
        "credential.helper=",
        "-c",
        "http.followRedirects=false",
    ]);
    let remoto = matches!(origen, Origen::Github(_));
    cmd.env("GIT_ALLOW_PROTOCOL", if remoto { "https" } else { "file" });
    if remoto {
        if let Some(token) = token {
            cmd.env("GIT_CONFIG_COUNT", "1")
                .env("GIT_CONFIG_KEY_0", "http.https://github.com/.extraHeader")
                .env(
                    "GIT_CONFIG_VALUE_0",
                    format!(
                        "Authorization: Basic {}",
                        STANDARD.encode(format!("x-access-token:{token}"))
                    ),
                );
        }
    }
    let fuente = match origen {
        Origen::Github(url) => format!("{url}.git"),
        Origen::Carpeta(ruta) => crate::safe_git::ruta_para_git(ruta).to_owned(),
    };
    cmd.args([
        "clone",
        "--progress",
        "--no-local",
        "--no-recurse-submodules",
        "--template=",
        "--",
        &fuente,
    ])
    .arg(crate::safe_git::ruta_para_git(&repo.to_string_lossy()));
    cmd
}

pub(super) fn clonar(
    base: &Path,
    repo: &Path,
    origen: &Origen,
    token: Option<&str>,
    cancelado: &impl Fn() -> bool,
    progreso: &(impl Fn(&str) + Send + Sync + Clone + 'static),
) -> Result<(), String> {
    progreso("Conectando con el repositorio…");
    let ejecutar = |token| {
        let progreso = progreso.clone();
        let resto = std::sync::Mutex::new(Vec::new());
        proceso::ejecutar_observado(
            &mut comando_clon(base, origen, repo, token),
            32 * 1024,
            Some(Duration::from_secs(30 * 60)),
            None,
            cancelado,
            move |bytes| {
                let Ok(mut resto) = resto.lock() else {
                    return;
                };
                for &byte in bytes {
                    if matches!(byte, b'\r' | b'\n') {
                        informar_progreso(&resto, &progreso);
                        resto.clear();
                    } else if resto.len() < 4096 {
                        resto.push(byte);
                    }
                }
            },
        )
    };
    let mut salida = ejecutar(None);
    let falta_acceso = |s: &proceso::Salida| {
        let error = String::from_utf8_lossy(&s.stderr);
        [
            "Repository not found",
            "could not read Username",
            "Authentication failed",
            "returned error: 403",
            "returned error: 404",
        ]
        .iter()
        .any(|marca| error.contains(marca))
    };
    if matches!(origen, Origen::Github(_))
        && token.is_some()
        && salida
            .as_ref()
            .is_ok_and(|s| !s.status.success() && falta_acceso(s))
    {
        progreso("Comprobando el acceso de tu sesión de GitHub…");
        salida = ejecutar(token);
    }
    match salida {
        _ if cancelado() => Err("Importación cancelada.".into()),
        Ok(s) if s.status.success() => Ok(()),
        Ok(s) if falta_acceso(&s) => Err(if token.is_some() {
            "Tu sesión de GitHub no tiene acceso al repositorio o este no existe. Comprueba el enlace y los permisos."
        } else {
            "El repositorio no existe o es privado. Comprueba el enlace e inicia sesión con una cuenta de GitHub que tenga acceso."
        }.into()),
        Ok(_) => Err("Git no pudo clonar el repositorio. Revisa la conexión y que el repositorio tenga commits.".into()),
        Err(e) => Err(format!("No se pudo completar el clonado: {e}")),
    }
}

pub(super) fn informar_progreso(linea: &[u8], progreso: &impl Fn(&str)) {
    let Ok(texto) = std::str::from_utf8(linea) else {
        return;
    };
    let texto = texto.trim_start_matches("remote: ").trim();
    let Some((etapa, valor)) = texto.split_once(':') else {
        return;
    };
    let etiqueta = match etapa {
        "Counting objects" => "Contando objetos",
        "Compressing objects" => "Comprimiendo objetos",
        "Receiving objects" => "Recibiendo objetos",
        "Resolving deltas" => "Resolviendo diferencias",
        "Updating files" => "Extrayendo archivos",
        _ => return,
    };
    if let Some((porcentaje, _)) = valor.trim().split_once('%') {
        if let Ok(n) = porcentaje.trim().parse::<u8>() {
            if n <= 100 {
                progreso(&format!("{etiqueta} · {n} %"));
            }
        }
    }
}
