fn main() {
    // El icono se incrusta al compilar: sin esto, cambiarlo no recompila y el Dock muestra el viejo.
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-env-changed=VITE_SUPABASE_URL");
    // Valores públicos de Supabase: si el entorno no los trae, se leen de ../.env para que la app
    // compilada desde el código fuente funcione sin configurar nada.
    println!("cargo:rerun-if-changed=../.env");
    if let Ok(texto) = std::fs::read_to_string("../.env") {
        for linea in texto.lines() {
            let Some((clave, valor)) = linea.split_once('=') else { continue };
            let clave = clave.trim();
            if clave.starts_with("VITE_") && std::env::var_os(clave).is_none() {
                println!("cargo:rustc-env={clave}={}", valor.trim().trim_matches('"'));
            }
        }
    }
    tauri_build::build()
}
