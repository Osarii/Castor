fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        use std::{path::PathBuf, process::Command};
        let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        let target = std::env::var("TARGET").unwrap();
        let arch = if target.starts_with("aarch64") {
            "arm64"
        } else {
            "x86_64"
        };
        println!("cargo:rerun-if-changed=src/voz_macos.m");
        assert!(Command::new("clang")
            .args(["-fobjc-arc", "-fblocks", "-mmacosx-version-min=13.0", "-arch", arch,
                "-c", "src/voz_macos.m", "-o"])
            .arg(out.join("voz.o"))
            .status().expect("Clang del SDK de macOS no está disponible").success());
        assert!(Command::new("ar")
            .arg("crs")
            .arg(out.join("libquimera_voz.a"))
            .arg(out.join("voz.o"))
            .status().expect("No se pudo archivar el puente de voz").success());
        println!("cargo:rustc-link-search=native={}", out.display());
        println!("cargo:rustc-link-lib=static=quimera_voz");
        for framework in ["Foundation", "AppKit"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
    // El icono se incrusta al compilar: sin esto, cambiarlo no recompila y el Dock muestra el viejo.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
