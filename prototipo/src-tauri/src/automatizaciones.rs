mod codex;
mod fases;
mod motor;

use automatas_rs::{Automatizacion, Corrida, EntradaAutomatizacion, ahora, ejecutar_con};
use motor::Motor;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, Listener, Manager, State};

pub fn iniciar(app: &AppHandle) -> Result<(), String> {
    let datos = crate::rutas_datos::directorio_datos(app)?;
    let ejecutor = app.clone();
    let fuente_fases = datos.clone();
    let (motor, despertar) = Motor::con_progreso(
        &datos,
        move |a, corrida, cancelar, cambio| {
            ejecutar_con(
                a,
                &codex::Codex::nuevo(&ejecutor, corrida.tiempo_activo),
                corrida,
                cancelar,
                ahora,
                cambio,
            )
        },
        move || fases::leer(&fuente_fases),
    );
    if let Err(error) = motor.recuperar(ahora()) {
        log::warn!("{error}");
    }
    let emisor = app.clone();
    motor.vigilar(despertar, ahora, move |cambio| {
        if cambio.corrida.estado == automatas_rs::Estado::EsperaAprobacion {
            use tauri_plugin_notification::NotificationExt;
            let _ = emisor
                .notification()
                .builder()
                .title("Automatizaciones")
                .body("Una corrida espera tu aprobación.")
                .show();
        }
        if emisor.emit("automatizaciones:cambio", cambio).is_err() {
            log::warn!("No se pudo emitir el cambio de la corrida.");
        }
    })?;
    let aviso = motor.aviso();
    app.listen("corridas-despertar", move |_| {
        let _ = aviso.try_send(());
    });
    app.manage(motor);
    Ok(())
}

#[tauri::command]
pub fn automatizaciones_listar(
    motor: State<'_, Arc<Motor>>,
    proyecto_id: Option<String>,
) -> Result<Vec<Automatizacion>, String> {
    motor.almacen.listar(proyecto_id.as_deref())
}

#[tauri::command]
pub fn automatizaciones_guardar(
    motor: State<'_, Arc<Motor>>,
    automatizacion: EntradaAutomatizacion,
) -> Result<Automatizacion, String> {
    motor.almacen.guardar(automatizacion, ahora())
}

#[tauri::command]
pub fn automatizaciones_borrar(motor: State<'_, Arc<Motor>>, id: String) -> Result<(), String> {
    motor.almacen.borrar(&id)
}

#[tauri::command]
pub fn automatizaciones_pausar(
    motor: State<'_, Arc<Motor>>,
    id: String,
    pausada: bool,
) -> Result<Automatizacion, String> {
    motor.almacen.pausar(&id, pausada, ahora())
}

#[tauri::command]
pub fn automatizaciones_ejecutar(
    motor: State<'_, Arc<Motor>>,
    id: String,
) -> Result<Corrida, String> {
    motor.manual(&id, ahora())
}

#[tauri::command]
pub fn automatizaciones_corridas(
    motor: State<'_, Arc<Motor>>,
    id: String,
) -> Result<Vec<Corrida>, String> {
    motor.almacen.corridas(&id)
}

#[tauri::command]
pub fn automatizaciones_cancelar(
    motor: State<'_, Arc<Motor>>,
    corrida_id: String,
) -> Result<(), String> {
    motor.cancelar(&corrida_id)
}

#[tauri::command]
pub fn automatizaciones_probar_paso(
    motor: State<'_, Arc<Motor>>,
    automatizacion: EntradaAutomatizacion,
    paso_id: String,
    entrada: String,
) -> Result<Corrida, String> {
    motor.probar(automatizacion, &paso_id, entrada, ahora())
}

fn permite_aprobar(prueba: bool, puente: bool, ventana: &str) -> bool {
    !prueba && !puente && ventana == "main"
}

#[tauri::command]
pub fn automatizaciones_aprobar(
    motor: State<'_, Arc<Motor>>,
    id: String,
    huella: String,
    ventana: tauri::WebviewWindow,
) -> Result<(), String> {
    #[cfg(debug_assertions)]
    let puente = crate::ui_bridge::activa();
    #[cfg(not(debug_assertions))]
    let puente = false;
    if !permite_aprobar(crate::prueba_ui::activa(), puente, ventana.label()) {
        return Err("No se puede aprobar desde esta ventana.".into());
    }
    motor.aprobar(&id, &huella)
}

#[tauri::command]
pub fn automatizaciones_rechazar(motor: State<'_, Arc<Motor>>, id: String) -> Result<(), String> {
    motor.rechazar(&id)
}

#[cfg(test)]
#[test]
fn aprobar_requiere_ventana_principal_sin_puentes() {
    assert!(permite_aprobar(false, false, "main"));
    assert!(!permite_aprobar(false, true, "main"));
    assert!(!permite_aprobar(true, false, "main"));
    assert!(!permite_aprobar(false, false, "otra"));
}
