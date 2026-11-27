fn main() {
    // El icono se incrusta al compilar: sin esto, cambiarlo no recompila y el Dock muestra el viejo.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
