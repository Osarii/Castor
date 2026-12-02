use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct ResumenGit {
    rama: String,
    cambios: usize,
    adelante: usize,
    atras: usize,
}

fn interpretar_estado(salida: &str) -> Result<ResumenGit, String> {
    let mut lineas = salida.lines();
    let cabecera = lineas.next().ok_or("Git no devolvió una cabecera de estado.")?;
    let cabecera = cabecera.strip_prefix("## ").ok_or("La respuesta de Git no es porcelain v1 con rama.")?;
    let rama = cabecera.split_once("...").map_or_else(|| cabecera.split(" [").next().unwrap_or(cabecera), |(nombre, _)| nombre).to_string();
    let estado = cabecera.split_once(" [").map(|(_, resto)| resto.trim_end_matches(']')).unwrap_or("");
    let mut resumen = ResumenGit { rama, cambios: lineas.count(), adelante: 0, atras: 0 };
    for parte in estado.split(", ") {
        if let Some(valor) = parte.strip_prefix("ahead ") { resumen.adelante = valor.parse().map_err(|_| "Conteo ahead inválido en Git.")?; }
        if let Some(valor) = parte.strip_prefix("behind ") { resumen.atras = valor.parse().map_err(|_| "Conteo behind inválido en Git.")?; }
    }
    Ok(resumen)
}

#[tauri::command]
pub async fn estado_git(repo: String) -> Result<ResumenGit, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if repo.trim().is_empty() { return Err("Configura la ruta del repositorio.".into()); }
        let resultado = fiber_rs::safe_git::comando_git_local(Path::new(&repo))
            .args(["--no-optional-locks", "status", "--porcelain=v1", "--branch", "--untracked-files=normal"])
            .output()
            .map_err(|e| format!("No se pudo leer Git: {e}"))?;
        if !resultado.status.success() { return Err(String::from_utf8_lossy(&resultado.stderr).trim().to_string()); }
        interpretar_estado(&String::from_utf8(resultado.stdout).map_err(|_| "Git devolvió texto no UTF-8.")?)
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::interpretar_estado;

    #[test]
    fn interpreta_rama_cambios_y_divergencia() {
        let estado = interpretar_estado("## tarea...origin/tarea [ahead 2, behind 1]\n M src/a.rs\n?? nuevo.txt\n").unwrap();
        assert_eq!((estado.rama.as_str(), estado.cambios, estado.adelante, estado.atras), ("tarea", 2, 2, 1));
        assert_eq!(interpretar_estado("## main\n").unwrap().cambios, 0);
    }
}
