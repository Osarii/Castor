fn main() {
    // El icono se incrusta al compilar: sin esto, cambiarlo no recompila y el Dock muestra el viejo.
    println!("cargo:rerun-if-changed=icons");
    println!("cargo:rerun-if-env-changed=VITE_SUPABASE_URL");
    tauri_build::build()
}
