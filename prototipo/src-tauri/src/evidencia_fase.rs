use crate::browser_lifecycle::ManagedBrowser;
use quimera_design_mode::{static_server::StaticServer, store::Store};
use std::path::Path;

pub(crate) fn capturar(
    directorio: &Path, repo: &Path, proyecto: &str, ruta: &str, origen: Option<&str>, momento: &str,
) -> Result<String, String> {
    fiber_rs::datos_locales::crear_directorio(directorio).map_err(|e| e.to_string())?;
    let servidor = if origen.is_none() { Some(StaticServer::start(repo)?) } else { None };
    let base = origen.or_else(|| servidor.as_ref().map(|s| s.url.as_str())).ok_or("Falta la URL local")?;
    let url = format!("{base}{}", fiber_rs::planificacion_fases::codificar_ruta_url(ruta));
    let estado = std::process::Command::new("/usr/bin/curl")
        .args(["-q", "--noproxy", "*", "--globoff", "--silent", "--fail", "--head", "--max-time", "3", &url])
        .output().map_err(|e| e.to_string())?;
    if !estado.status.success() {
        return Err(format!("La ruta {ruta} no respondió correctamente. Revisa la ruta declarada y el servidor de la fase."));
    }
    let mut navegador = ManagedBrowser::launch(directorio)
        .map_err(|e| format!("No se pudo abrir el navegador de Diseño. Revisa su instalación. {e}"))?;
    let mut captura = navegador.get(true).navigate(&url)?;
    if captura.screenshot.is_none() {
        return Err(format!("Diseño no obtuvo una imagen de {ruta}. Comprueba que la vista renderice sin errores."));
    }
    captura.url = ruta.to_owned();
    let store = Store::open(&directorio.join("annotations.sqlite"))?;
    Ok(store.save_capture(proyecto, captura, vec![], format!("Fase {momento} · {ruta}"))?.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requiere loopback y el navegador CDP de Diseño"]
    fn html_temporal_guarda_un_par_de_imagenes() {
        let dir = std::env::temp_dir().join(format!("captura-fase-{}", uuid::Uuid::new_v4()));
        let repo = dir.join("repo");
        let datos = dir.join("diseno");
        fiber_rs::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let par = ["antes", "despues"].map(|momento| {
            std::fs::write(repo.join("index.html"), format!("<h1>{momento}</h1>")).unwrap();
            capturar(&datos, &repo, "temporal", "/", None, momento)
        });
        let imagenes = par.iter().all(Result::is_ok).then(|| Store::open(&datos.join("annotations.sqlite"))
            .and_then(|s| s.captures("temporal")).unwrap());
        std::fs::remove_dir_all(dir).unwrap();
        assert!(par.iter().all(Result::is_ok), "{par:?}");
        let imagenes = imagenes.unwrap();
        assert_eq!(imagenes.len(), 2);
        assert_ne!(imagenes[0].original.screenshot, imagenes[1].original.screenshot);
    }
}
