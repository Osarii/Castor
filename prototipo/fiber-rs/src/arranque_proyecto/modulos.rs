use super::*;
// No seguir enlaces del código ni recorrer dependencias/cachés para construir los permisos.
pub(super) fn modulos_enlazados(carpeta: &Path, lecturas: &mut Vec<PathBuf>) -> Result<(), String> {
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

pub(crate) fn copiar_cache_bun(origen: &Path, destino: &Path) -> Result<(), String> {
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

