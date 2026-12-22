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
                &codex::Codex::nuevo(&ejecutor),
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
