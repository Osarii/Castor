use fiber_rs::vista_cambios::{self, PasoActividad};

#[tauri::command]
pub fn diff_lineas(antes: String, despues: String) -> Vec<fiber_rs::vista_cambios::LineaDiff> { vista_cambios::diff_lineas(&antes, &despues) }

#[tauri::command]
pub fn resumen_actividad(pasos: Vec<PasoActividad>) -> String { vista_cambios::resumen_actividad(&pasos) }
