#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn quimera_voz(operation: i32, identifier: f64, accept: bool) -> *const std::ffi::c_char;
    #[cfg(test)]
    fn quimera_voz_permisos() -> bool;
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    #[test]
    fn plist_de_desarrollo_contiene_ambos_permisos_en_ejecucion() {
        // generate_context! incrusta el plist también en este ejecutable. No toca Speech ni audio.
        assert!(unsafe { super::quimera_voz_permisos() });
    }
}

#[tauri::command]
pub async fn asistente_voz(
    app: tauri::AppHandle,
    operacion: String,
    id: f64,
    aceptar_apple: bool,
) -> Result<serde_json::Value, String> {
    let operation = match operacion.as_str() {
        "iniciar" => 0,
        "detener" => 1,
        "estado" => 2,
        "cancelar" => 3,
        _ => return Err("Operación de voz inválida.".into()),
    };
    if !id.is_finite() || id <= 0.0 {
        return Err("Identificador de voz inválido.".into());
    }
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = tokio::sync::oneshot::channel();
        app.run_on_main_thread(move || {
            // El puente y la copia de su cadena se ejecutan exclusivamente en el hilo principal.
            let result = unsafe {
                let raw = quimera_voz(operation, id, aceptar_apple);
                if raw.is_null() {
                    Err("No se pudo leer el estado de voz.".into())
                } else {
                    serde_json::from_slice(std::ffi::CStr::from_ptr(raw).to_bytes())
                        .map_err(|_| "Estado de voz inválido.".into())
                }
            };
            let _ = tx.send(result);
        }).map_err(|_| "No se pudo acceder al hilo de audio.".to_string())?;
        rx.await.map_err(|_| "Se cerró el puente de voz.".to_string())?
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (app, operation, aceptar_apple);
        Err("La voz nativa del asistente está disponible solo en macOS.".into())
    }
}
