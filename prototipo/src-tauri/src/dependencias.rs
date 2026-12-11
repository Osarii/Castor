//! Aprobación desde el escritorio. Fiber sigue leyendo castor.json desde el commit de la fase.
pub(crate) mod fases;
pub(crate) mod git;
mod instalacion;
pub(crate) mod pruebas;

use dependencias_rs::Plan;
use fiber_rs::{
    preparacion,
    safe_git::{git_seguro, git_seguro_crudo, head_sha},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

static CAMBIO: Mutex<()> = Mutex::new(());

#[derive(Default, Deserialize, Serialize)]
struct Permiso {
    automatico: bool,
    hash_generado: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct Oferta {
    commit: String,
    plan: Plan,
    comandos: Vec<String>,
    limpieza: Vec<String>,
    red: bool,
    aprobado: bool,
    requiere_revision: bool,
    personalizado: bool,
}

/// Con el puente de UI activo un agente puede pulsar botones, así que no se aprueba nada,
/// salvo que la persona lo permita a propósito con `QUIMERA_PUENTE_APROBAR=1` y fuera del modo de prueba.
pub(crate) fn aprobacion_bloqueada_por_puente() -> bool {
    bloqueada_por_puente(
        cfg!(debug_assertions),
        std::env::var("CASTOR_UI_BRIDGE").as_deref() == Ok("1"),
        std::env::var("QUIMERA_PUENTE_APROBAR").as_deref() == Ok("1"),
        crate::prueba_ui::activa(),
    )
}

fn bloqueada_por_puente(debug: bool, puente: bool, permite: bool, modo_prueba: bool) -> bool {
    debug && puente && (!permite || modo_prueba)
}

#[cfg(test)]
mod pruebas_puente {
    use super::bloqueada_por_puente;

    #[test]
    fn con_puente_solo_se_aprueba_si_se_permite_y_fuera_del_modo_de_prueba() {
        assert!(!bloqueada_por_puente(false, true, false, false));
        assert!(!bloqueada_por_puente(true, false, false, false));
        assert!(bloqueada_por_puente(true, true, false, false));
        assert!(!bloqueada_por_puente(true, true, true, false));
        assert!(bloqueada_por_puente(true, true, true, true));
    }
}

fn habilitar_aprobacion() -> Result<(), String> {
    if aprobacion_bloqueada_por_puente() {
        return Err(
            "No se puede aprobar la preparación con el puente de UI de pruebas activo".into(),
        );
    }
    Ok(())
}

pub(crate) fn repositorio(repo: &str) -> Result<PathBuf, String> {
    let repo = crate::preparacion::repo_valido(repo)?;
    let raiz = git_seguro(&repo, &["rev-parse", "--show-toplevel"])?;
    if Path::new(&raiz).canonicalize().ok().as_ref() != Some(&repo) {
        return Err("Selecciona la carpeta raíz del repositorio.".into());
    }
    Ok(repo)
}

pub(crate) fn ruta_permiso(repo: &Path, data: &Path) -> Result<PathBuf, String> {
    let repo = repo.canonicalize().map_err(|e| e.to_string())?;
    let data = match data.canonicalize() {
        Ok(ruta) => ruta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => data.to_path_buf(),
        Err(e) => return Err(e.to_string()),
    };
    let common = PathBuf::from(git_seguro(
        &repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?)
    .canonicalize()
    .map_err(|e| e.to_string())?;
    let principal = common.parent().ok_or("El repositorio no tiene raíz")?;
    // El permiso pertenece al proyecto; solo las copias de fase pueden vivir en los datos.
    let copia = if repo.starts_with(&data) {
        let run_id = repo.file_name().and_then(|n| n.to_str()).unwrap_or("");
        es_copia_fase(&repo, &data, run_id)?
    } else {
        false
    };
    if data.starts_with(&repo)
        || (repo.starts_with(&data) && !copia)
        || data.starts_with(principal)
        || principal.starts_with(&data)
    {
        return Err("El repositorio debe estar separado de los datos de Quimera.".into());
    }
    let clave = Sha256::digest(common.as_os_str().as_encoded_bytes());
    Ok(data.join(format!("dependencias-proyecto-{clave:x}.json")))
}

fn es_copia_fase(repo: &Path, data: &Path, run_id: &str) -> Result<bool, String> {
    let repo = repo.canonicalize().map_err(|e| e.to_string())?;
    let data = data.canonicalize().map_err(|e| e.to_string())?;
    if uuid::Uuid::parse_str(run_id).is_err()
        || repo != data.join("fases-worktrees").join(run_id)
        || git_seguro(&repo, &["branch", "--show-current"])?
            != fiber_rs::fases_git::nombre_rama(run_id)
    {
        return Ok(false);
    }
    let meta = data.join("fases-meta").join(format!("{run_id}.json"));
    let fase: fiber_rs::fases_git::FaseWorktree =
        serde_json::from_slice(&fs::read(meta).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if fase.run_id != run_id || fase.ruta().canonicalize().ok().as_ref() != Some(&repo) {
        return Ok(false);
    }
    let common = git_seguro(
        &repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?;
    let git_dir = git_seguro(&repo, &["rev-parse", "--absolute-git-dir"])?;
    let raiz = git_seguro(&repo, &["rev-parse", "--show-toplevel"])?;
    Ok(Path::new(&common)
        .canonicalize()
        .map_err(|e| e.to_string())?
        != Path::new(&git_dir)
            .canonicalize()
            .map_err(|e| e.to_string())?
        && Path::new(&raiz).canonicalize().map_err(|e| e.to_string())? == repo)
}

pub(crate) fn permiso_automatico(repo: &Path, data: &Path) -> Result<bool, String> {
    let Ok(ruta) = ruta_permiso(repo, data) else {
        return Ok(false);
    };
    Ok(leer_permiso(&ruta)?.automatico)
}

fn leer_permiso(ruta: &Path) -> Result<Permiso, String> {
    match fs::symlink_metadata(ruta) {
        Ok(m) if m.is_file() => serde_json::from_slice(&fs::read(ruta).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Permiso::default()),
        _ => Err("No se pudo leer el permiso de instalación.".into()),
    }
}

fn guardar_permiso(ruta: &Path, permiso: &Permiso) -> Result<(), String> {
    if let Some(padre) = ruta.parent() {
        fiber_rs::datos_locales::crear_directorio(padre).map_err(|e| e.to_string())?;
    }
    let tmp = ruta.with_extension(uuid::Uuid::new_v4().to_string());
    let resultado = (|| {
        let bytes = serde_json::to_vec(permiso).map_err(|e| e.to_string())?;
        fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
        fs::rename(&tmp, ruta).map_err(|e| e.to_string())
    })();
    if resultado.is_err() {
        let _ = fs::remove_file(tmp);
    }
    resultado
}

fn planificar(repo: &Path, commit: &str) -> Result<Plan, String> {
    if !fiber_rs::safe_git::es_sha_git(commit) {
        return Err("El commit debe ser un SHA de Git.".into());
    }
    let arbol = git_seguro_crudo(repo, &["ls-tree", "-r", "--full-tree", "-z", commit])?;
    let rutas: Vec<_> = arbol
        .split_terminator('\0')
        .filter_map(|entrada| {
            let (meta, ruta) = entrada.split_once('\t')?;
            (meta.starts_with("100644 blob ") || meta.starts_with("100755 blob ")).then_some(ruta)
        })
        .collect();
    dependencias_rs::planificar(
        rutas.iter().copied(),
        |dir| {
            let ruta = if dir.is_empty() {
                "pubspec.yaml".into()
            } else {
                format!("{dir}/pubspec.yaml")
            };
            rutas.contains(&ruta.as_str())
                && git_seguro(repo, &["show", &format!("{commit}:{ruta}")]).is_ok_and(|yaml| {
                    yaml.lines().any(|linea| {
                        linea
                            .split('#')
                            .next()
                            .unwrap_or("")
                            .split_once(':')
                            .is_some_and(|(k, v)| {
                                matches!((k.trim(), v.trim()), ("sdk", "flutter") | ("flutter", ""))
                            })
                    })
                })
        },
        std::env::var_os("PATH").as_deref(),
    )
}

fn oferta(
    repo: &Path,
    commit: &str,
    data: &Path,
    permiso: &Permiso,
) -> Result<Option<Oferta>, String> {
    let estado = preparacion::estado(repo, commit, Some(data))?;
    let plan = planificar(repo, commit)?;
    if plan.pasos.is_empty() && !estado.presente {
        return Ok(None);
    }
    let generado = estado.presente
        && estado
            .preparacion
            .iter()
            .map(String::as_str)
            .eq(plan.pasos.iter().map(|p| p.instalar.as_str()))
        && estado.limpieza.is_empty()
        && estado.red
        && estado.timeout_segundos == 900;
    let personalizado = estado.presente && !generado && estado.hash != permiso.hash_generado;
    let aprobado = estado.aprobado && (generado || personalizado);
    let comandos = if personalizado {
        estado.preparacion
    } else {
        plan.pasos.iter().map(|p| p.instalar.clone()).collect()
    };
    let requiere_revision =
        personalizado || plan.pasos.iter().any(|p| p.ejecuta_codigo_al_instalar);
    Ok(Some(Oferta {
        commit: commit.into(),
        plan,
        comandos,
        limpieza: estado.limpieza,
        aprobado,
        red: if personalizado { estado.red } else { true },
        requiere_revision,
        personalizado,
    }))
}

fn aplicar(
    repo: &Path,
    data: &Path,
    propuesta: &Oferta,
    permiso: &mut Permiso,
    ruta: &Path,
) -> Result<String, String> {
    if head_sha(repo)? != propuesta.commit {
        return Err("El repositorio cambió. Vuelve a revisar el plan de instalación.".into());
    }
    if propuesta.aprobado {
        return Ok(propuesta.commit.clone());
    }
    if !propuesta.personalizado && !propuesta.plan.faltantes.is_empty() {
        return Err(propuesta.plan.faltantes.join(" "));
    }
    let commit = if propuesta.personalizado {
        propuesta.commit.clone()
    } else {
        git::confirmar(repo, &propuesta.commit, &propuesta.plan)?
    };
    let estado = preparacion::estado(repo, &commit, Some(data))?;
    let hash = estado
        .hash
        .ok_or("No se encontró castor.json en el commit de preparación.")?;
    // Si falla el almacenamiento de Fiber, queda un plan sin permiso y se puede reintentar.
    if !propuesta.personalizado {
        permiso.hash_generado = Some(hash.clone());
        guardar_permiso(ruta, permiso)?;
    }
    preparacion::aprobar(repo, &commit, &hash, data)?;
    Ok(commit)
}

#[tauri::command]
pub async fn dependencias_plan(
    app: tauri::AppHandle,
    repo: String,
) -> Result<Option<Oferta>, String> {
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = repositorio(&repo)?;
        let ruta = ruta_permiso(&repo, &data)?;
        oferta(&repo, &head_sha(&repo)?, &data, &leer_permiso(&ruta)?)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn dependencias_confirmar(
    app: tauri::AppHandle,
    repo: String,
    commit: String,
    confirmado: bool,
) -> Result<String, String> {
    if !confirmado {
        return Err("Confirma el plan antes de permitir la instalación.".into());
    }
    habilitar_aprobacion()?;
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _cambio = CAMBIO.lock().unwrap_or_else(|e| e.into_inner());
        let repo = repositorio(&repo)?;
        if head_sha(&repo)? != commit {
            return Err("El repositorio cambió. Vuelve a revisar el plan de instalación.".into());
        }
        let ruta = ruta_permiso(&repo, &data)?;
        let mut permiso = leer_permiso(&ruta)?;
        let propuesta =
            oferta(&repo, &commit, &data, &permiso)?.ok_or("No hay dependencias para preparar.")?;
        permiso.automatico = true;
        let commit = aplicar(&repo, &data, &propuesta, &mut permiso, &ruta)?;
        guardar_permiso(&ruta, &permiso)?;
        Ok(commit)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn dependencias_nueva_app(
    app: tauri::AppHandle,
    repo: String,
    permitido: bool,
) -> Result<(), String> {
    // La casilla autoriza únicamente el catálogo sin ejecución de código.
    if permitido {
        habilitar_aprobacion()?;
    }
    let data = crate::vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let _cambio = CAMBIO.lock().unwrap_or_else(|e| e.into_inner());
        let repo = repositorio(&repo)?;
        let ruta = ruta_permiso(&repo, &data)?;
        let mut permiso = leer_permiso(&ruta)?;
        permiso.automatico = permitido;
        guardar_permiso(&ruta, &permiso)
    })
    .await
    .map_err(|e| e.to_string())?
}

pub(crate) fn revocar(repo: &Path, data: &Path) -> Result<(), String> {
    let _cambio = CAMBIO.lock().unwrap_or_else(|e| e.into_inner());
    preparacion::revocar(repo, data)?;
    let Ok(ruta) = ruta_permiso(repo, data) else {
        return Ok(());
    };
    let mut permiso = leer_permiso(&ruta)?;
    if permiso.automatico {
        permiso.automatico = false;
        guardar_permiso(&ruta, &permiso)?;
    }
    Ok(())
}

/// La asociación con el hash impide renovar automáticamente un castor.json ajeno.
fn al_integrar(repo: &Path, data: &Path) -> Result<(), String> {
    let _cambio = CAMBIO.lock().unwrap_or_else(|e| e.into_inner());
    let Ok(ruta) = ruta_permiso(repo, data) else {
        return Ok(());
    };
    let mut permiso = leer_permiso(&ruta)?;
    if !permiso.automatico {
        return Ok(());
    }
    let base = head_sha(repo)?;
    let Some(propuesta) = oferta(repo, &base, data, &permiso)? else {
        return Ok(());
    };
    if !propuesta.personalizado && !propuesta.plan.faltantes.is_empty() {
        return Err(propuesta.plan.faltantes.join(" "));
    }
    if propuesta.aprobado {
        return Ok(());
    }
    if propuesta.requiere_revision {
        return Err(
            "Revisa el plan en Apps y pulsa «Permitir instalar dependencias» antes de continuar."
                .into(),
        );
    }
    habilitar_aprobacion()?;
    aplicar(repo, data, &propuesta, &mut permiso, &ruta)?;
    Ok(())
}

/// Permite avanzar una base analizada solamente cuando el único commit posterior
/// contiene los dos archivos de una preparación aprobada por Quimera.
pub(crate) fn padre_preparacion(
    repo: &Path,
    actual: &str,
    data: &Path,
) -> Result<Option<String>, String> {
    let Ok(estado) = preparacion::estado(repo, actual, Some(data)) else {
        return Ok(None);
    };
    if !estado.aprobado {
        return Ok(None);
    }
    let permiso = leer_permiso(&ruta_permiso(repo, data)?)?;
    if estado.hash != permiso.hash_generado {
        return Ok(None);
    }
    let registro = git_seguro(repo, &["show", "-s", "--format=%P%n%s", actual])?;
    let Some((base, "Quimera: preparación de dependencias")) = registro.split_once('\n') else {
        return Ok(None);
    };
    if !fiber_rs::safe_git::es_sha_git(base) {
        return Ok(None);
    }
    let archivos = git_seguro(repo, &["diff", "--name-only", base, actual, "--"])?;
    Ok(archivos
        .lines()
        .all(|n| matches!(n, "castor.json" | ".gitignore"))
        .then(|| base.to_owned()))
}

#[cfg(test)]
mod tests;
