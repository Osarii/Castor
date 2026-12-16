//! Comandos Tauri de solo lectura para «Hoy con plan vivo».

use fiber_rs::avance_fase::AvanceFaseActiva;

/// Devuelve el avance en curso de todas las fases activas, combinando plan,
/// reporte `.quimera/avance.json` (si existe) y evidencia disponible.
#[tauri::command]
pub async fn avance_fases_en_curso(
    app: tauri::AppHandle,
) -> Result<Vec<AvanceFaseActiva>, String> {
    let data = crate::rutas_datos::directorio_datos_o_temporal(&app);
    tauri::async_runtime::spawn_blocking(move || fiber_rs::avance_fase::avance_fases_en_curso(&data))
        .await
        .map_err(|e| format!("Fallo interno al leer el avance de las fases: {e}"))?
}

#[cfg(test)]
mod tests {
    use std::fs;
    use uuid::Uuid;

    #[test]
    fn sin_objetivos_devuelve_lista_vacia_sin_error() {
        let dir = std::env::temp_dir().join(format!("plan-vivo-vacio-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let activas = fiber_rs::avance_fase::avance_fases_en_curso(&dir).unwrap();
        assert!(activas.is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
