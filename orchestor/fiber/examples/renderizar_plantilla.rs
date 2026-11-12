use fiber::{load_template_zip, rendered_template_files};
use std::path::PathBuf;

fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("Uso: cargo run -p fiber --example renderizar_plantilla -- <zip> <valores.json> <directorio_salida>");
        std::process::exit(2);
    }
    let run = || -> Result<(), String> {
        let zip = std::fs::read(&args[1]).map_err(|e| format!("No se pudo leer ZIP: {e}"))?;
        let values =
            std::fs::read(&args[2]).map_err(|e| format!("No se pudo leer valores: {e}"))?;
        let template =
            load_template_zip(&zip).map_err(|e| format!("Plantilla inválida: {}", e.code))?;
        let values: serde_json::Value =
            serde_json::from_slice(&values).map_err(|e| format!("valores.json inválido: {e}"))?;
        for (path, bytes) in rendered_template_files(&template, &values)
            .map_err(|e| format!("No se pudo renderizar: {}", e.code))?
        {
            let destination = PathBuf::from(&args[3]).join(path);
            if let Some(parent) = destination.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            std::fs::write(destination, bytes).map_err(|e| e.to_string())?;
        }
        Ok(())
    };
    if let Err(error) = run() {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}
