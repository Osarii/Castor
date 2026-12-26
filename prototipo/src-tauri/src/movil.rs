//! Conecta la puerta del iPhone con el mismo motor que usa el escritorio.

use std::sync::Arc;
use std::time::Duration;

use fiber_rs::resumen_movil::{self, AccionMovil, CapturaMovil};
use crate::cuotas::resumen::ResumenCuotaCuenta;
use movil_rs::{EstadoPuerta, Futuro, Motor, Pedido, Puerta, Rechazo, Respuesta, Consulta};
use serde_json::{json, Value};
use tauri::{AppHandle, Manager, State};

/// Volver a auditar puede tardar minutos: se espera solo lo necesario para detectar un rechazo inmediato.
const ESPERA_RECHAZO: Duration = Duration::from_secs(6);

struct MotorQuimera(AppHandle);

pub struct Movil(Result<Puerta, String>);

impl Movil {
    fn puerta(&self) -> Result<&Puerta, String> { self.0.as_ref().map_err(Clone::clone) }
}

async fn leer<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// Traduce una acción del teléfono a la del motor. Todo lo que no está aquí queda fuera de su alcance.
fn traducir(accion: AccionMovil, proyecto: &str, fase: Option<&str>) -> (&'static str, Value) {
    match (accion, fase) {
        (AccionMovil::Continuar, None) => ("continuar", json!({ "id": proyecto, "confirmado": true })),
        (AccionMovil::Continuar, Some(f)) => ("reintentar_fase", json!({ "id": proyecto, "tarea": f, "confirmado": true })),
        (AccionMovil::VolverAAuditar, f) => ("volver_a_auditar", json!({ "id": proyecto, "tarea": f, "confirmado": true })),
        (AccionMovil::Pausar, _) => ("pausar", json!({ "id": proyecto })),
        (AccionMovil::CancelarFase, f) => ("cancelar_fase", json!({ "id": proyecto, "tarea": f })),
    }
}

impl Motor for MotorQuimera {
    fn listar(&self) -> Futuro<Result<Value, String>> {
        let data = crate::rutas_datos::directorio_datos(&self.0);
        Box::pin(leer(move || {
            serde_json::to_value(resumen_movil::listar(&data?, &crate::objetivos::despacho::trabajando)?).map_err(|e| e.to_string())
        }))
    }

    fn detalle(&self, id: String) -> Futuro<Result<Option<Value>, String>> {
        let data = crate::rutas_datos::directorio_datos(&self.0);
        Box::pin(leer(move || {
            resumen_movil::detalle(&data?, &id, crate::objetivos::despacho::trabajando(&id))?
                .map(|d| serde_json::to_value(d).map_err(|e| e.to_string()))
                .transpose()
        }))
    }

    fn fase(&self, id: String, fase: String) -> Futuro<Result<Option<Value>, String>> {
        let data = crate::rutas_datos::directorio_datos(&self.0);
        let datos = self.0.path().app_data_dir().map_err(|e| e.to_string());
        Box::pin(leer(move || {
            let (data, datos) = (data?, datos?);
            let Some(mut d) = resumen_movil::detalle_fase(&data, &id, &fase)? else { return Ok(None) };
            d.capturas = [CapturaMovil::Antes, CapturaMovil::Despues, CapturaMovil::Movil].into_iter()
                .filter(|c| resumen_movil::captura(&data, &id, &fase, *c).ok().flatten()
                    .is_some_and(|r| crate::captura_movil::existe(&datos, &r, *c)))
                .collect();
            serde_json::to_value(d).map(Some).map_err(|e| e.to_string())
        }))
    }

    fn captura(&self, id: String, fase: String, cual: String) -> Futuro<Result<Option<Vec<u8>>, String>> {
        let data = crate::rutas_datos::directorio_datos(&self.0);
        let datos = self.0.path().app_data_dir().map_err(|e| e.to_string());
        Box::pin(leer(move || {
            let Some(cual) = CapturaMovil::desde(&cual) else { return Ok(None) };
            let Some(registrada) = resumen_movil::captura(&data?, &id, &fase, cual)? else { return Ok(None) };
            crate::captura_movil::imagen(&datos?, &registrada, cual)
        }))
    }

    fn actuar(&self, pedido: Pedido) -> Futuro<Result<(), Rechazo>> {
        let app = self.0.clone();
        Box::pin(async move {
            let cambio = || Rechazo::NoDisponible("El proyecto cambió y esa acción ya no está disponible.".into());
            let accion = AccionMovil::desde(&pedido.accion).ok_or_else(cambio)?;
            let data = crate::rutas_datos::directorio_datos(&app).map_err(Rechazo::Fallo)?;
            let id = pedido.proyecto.clone();
            let actual = leer(move || resumen_movil::detalle(&data, &id, crate::objetivos::despacho::trabajando(&id)))
                .await.map_err(|_| Rechazo::Fallo("Quimera no pudo leer el proyecto.".into()))?
                .ok_or_else(cambio)?;
            // La pantalla del teléfono puede estar atrasada: decide el estado actual del motor.
            if !actual.proyecto.acciones.iter().any(|a| a.accion == accion && a.fase == pedido.fase) { return Err(cambio()); }
            let (nombre, datos) = traducir(accion, &pedido.proyecto, pedido.fase.as_deref());
            let tarea = tokio::spawn(crate::objetivos::objetivos(app, nombre.into(), datos));
            match tokio::time::timeout(ESPERA_RECHAZO, tarea).await {
                Ok(Ok(Ok(_))) | Err(_) => Ok(()),
                Ok(Ok(Err(e))) => Err(Rechazo::Fallo(fiber_rs::ahora_fase::lenguaje_llano(&e, "Quimera no pudo completar la acción. Revisala en la Mac."))),
                Ok(Err(_)) => Err(Rechazo::Fallo("Quimera no pudo completar la acción.".into())),
            }
        })
    }

    fn cuotas(&self) -> Futuro<Result<Value, String>> {
        let app = self.0.clone();
        Box::pin(async move {
            Ok(crate::cuotas::cuotas_resumen_hoy(app).await?.iter().map(cuota_visible).collect())
        })
    }

    fn preguntar(&self, c: Consulta) -> Futuro<Result<String, Rechazo>> {
        let app = self.0.clone();
        Box::pin(async move {
            crate::plan_vivo::preguntar_desde_telefono(app, c.proyecto, c.fase, &c.pregunta).await.map_err(|e| rechazo_pregunta(&e))
        })
    }

    fn responder(&self, r: Respuesta) -> Futuro<Result<(), Rechazo>> {
        let app = self.0.clone();
        Box::pin(async move {
            // La copia de prueba conserva las carpetas reales de los proyectos: ahí no se despacha nada.
            if crate::prueba_ui::activa() { return Err(Rechazo::NoDisponible("En el modo de prueba no se envían respuestas.".into())); }
            let data = crate::rutas_datos::directorio_datos(&app).map_err(Rechazo::Fallo)?;
            let datos = leer(move || resumen_movil::datos_respuesta(&data, &r.proyecto, &r.fase, &r.mision, &r.respuesta))
                .await.map_err(|_| Rechazo::Fallo("Quimera no pudo leer la pregunta.".into()))?
                .ok_or_else(|| rechazo_respuesta("CEREBRO_PREGUNTA_CAMBIO"))?;
            crate::cerebro::cerebro(app, "responder".into(), datos).await.map(|_| ()).map_err(|e| rechazo_respuesta(&e))
        })
    }
}

fn rechazo_pregunta(error: &str) -> Rechazo {
    if error == crate::asistente::OCUPADO { return Rechazo::NoDisponible("Claude está contestando otra pregunta. Probá en un momento.".into()); }
    Rechazo::Fallo(fiber_rs::ahora_fase::lenguaje_llano(error, "Claude no pudo responder. Probá de nuevo en un momento."))
}

/// Lo que el teléfono necesita de una cuenta. El motivo técnico se queda en la Mac.
fn cuota_visible(c: &ResumenCuotaCuenta) -> Value {
    let motivo = c.sin_dato.then(|| match c.motivo.as_deref() {
        Some("Solo uso local") => "No informa cuánto queda.".into(),
        m => fiber_rs::ahora_fase::lenguaje_llano(&fiber_rs::pregunta_fase::limpiar_texto_seguro(m.unwrap_or_default(), 160), "No se pudo leer la cuota."),
    });
    json!({
        "id": c.id, "agente": c.proveedor_nombre, "cuenta": c.cuenta_nombre,
        "sesion": c.sesion_disponible.map(|p| json!({ "disponible": p, "reinicio": c.sesion_reinicio_unix })),
        "semana": c.semana_disponible.map(|p| json!({ "disponible": p, "reinicio": c.semana_reinicio_unix })),
        "motivo": motivo,
    })
}

/// Los códigos del motor se traducen: el teléfono solo recibe frases para la persona.
fn rechazo_respuesta(error: &str) -> Rechazo {
    if error.starts_with("CEREBRO_PREGUNTA_CAMBIO") { return Rechazo::NoDisponible("Esa pregunta ya se respondió o cambió.".into()); }
    if error.starts_with("CEREBRO_DESPACHO") {
        return Rechazo::Fallo("La respuesta quedó guardada, pero el agente no arrancó. Tocá Continuar en el proyecto.".into());
    }
    Rechazo::Fallo(fiber_rs::ahora_fase::lenguaje_llano(error, "Quimera no pudo guardar la respuesta. Probá de nuevo o respondé en la Mac."))
}

fn nombre_equipo() -> String {
    #[cfg(target_os = "macos")]
    if let Ok(s) = std::process::Command::new("/usr/sbin/scutil").args(["--get", "ComputerName"]).output() {
        let nombre = String::from_utf8_lossy(&s.stdout).trim().to_owned();
        if s.status.success() && !nombre.is_empty() { return nombre; }
    }
    "Computadora con Quimera".into()
}

pub fn iniciar(app: &AppHandle) {
    let puerta = crate::rutas_datos::directorio_datos(app).and_then(|data| {
        Puerta::nueva(&data.join("telefonos.json"), &nombre_equipo(), Arc::new(MotorQuimera(app.clone())))
    });
    if let Ok(p) = &puerta {
        let emisor = app.clone();
        p.al_vincular_github(Arc::new(move |nombre| {
            use tauri_plugin_notification::NotificationExt;
            let _ = emisor
                .notification()
                .builder()
                .title("Quimera")
                .body(format!("«{nombre}» entró con GitHub"))
                .show();
        }));
        if !crate::prueba_ui::activa() { tauri::async_runtime::spawn(p.clone().mantener()); }
        // La copia de prueba nunca escucha en Tailscale. Ver docs/tester-codex.md.
        #[cfg(debug_assertions)]
        if let (Some(datos), Some(puerto)) = (crate::prueba_ui::datos(), std::env::var("CASTOR_PRUEBA_TELEFONO").ok().and_then(|v| v.parse().ok())) {
            let (p, archivo) = (p.clone(), datos.join("telefono-prueba.txt"));
            tauri::async_runtime::spawn(async move {
                if let Err(e) = p.atender_prueba(puerto, archivo).await { eprintln!("La puerta de prueba del teléfono no abrió: {e}"); }
            });
        }
    }
    app.manage(Movil(puerta));
}

#[tauri::command]
pub fn telefono_estado(movil: State<'_, Movil>) -> Result<EstadoPuerta, String> { Ok(movil.puerta()?.estado()) }

#[tauri::command]
pub fn telefono_codigo(movil: State<'_, Movil>) -> Result<String, String> { movil.puerta()?.crear_codigo() }

#[tauri::command]
pub fn telefono_olvidar_codigo(movil: State<'_, Movil>) -> Result<(), String> { movil.puerta()?.olvidar_codigo(); Ok(()) }

#[tauri::command]
pub fn telefono_responder(movil: State<'_, Movil>, id: String, aprobar: bool) -> Result<(), String> {
    let p = movil.puerta()?;
    if aprobar { p.aprobar(&id) } else { p.rechazar(&id); Ok(()) }
}

#[tauri::command]
pub fn telefono_quitar(movil: State<'_, Movil>, id: String) -> Result<(), String> { movil.puerta()?.quitar(&id) }

#[tauri::command]
pub fn telefono_acceso_github(movil: State<'_, Movil>, activo: bool) -> Result<(), String> {
    if crate::prueba_ui::activa() { return Ok(()); }
    movil.puerta()?.configurar_acceso_github(activo)
}

#[tauri::command]
pub fn telefono_cuenta_configurar(
    movil: State<'_, Movil>,
    usuario_id: Option<String>,
    supabase_url: Option<String>,
    supabase_anon_key: Option<String>,
) -> Result<(), String> {
    if crate::prueba_ui::activa() { return Ok(()); }
    let sesion = match (usuario_id, supabase_url, supabase_anon_key) {
        (Some(uid), Some(url), Some(key)) if !uid.is_empty() && !url.is_empty() && !key.is_empty() => {
            Some(movil_rs::SesionCuenta { usuario_id: uid, supabase_url: url, supabase_anon_key: key })
        }
        _ => None,
    };
    movil.puerta()?.configurar_cuenta(sesion);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn una_cuota_sin_dato_lo_dice_y_no_muestra_el_motivo_tecnico() {
        let cuenta = |v: Value| cuota_visible(&serde_json::from_value(v).unwrap());
        let base = json!({ "id": "codex:1", "proveedor": "codex", "proveedor_nombre": "Codex", "cuenta_id": "1", "cuenta_nombre": "Trabajo", "tono": "rojo", "sin_dato": false,
            "sesion_disponible": 12, "sesion_reinicio_unix": 1_800_000_000u64 });
        let v = cuenta(base.clone());
        assert_eq!((&v["sesion"]["disponible"], &v["sesion"]["reinicio"]), (&json!(12), &json!(1_800_000_000u64)));
        assert!(v["semana"].is_null() && v["motivo"].is_null() && v.get("cuenta_id").is_none());
        let mut sin = base;
        sin["sesion_disponible"] = Value::Null;
        sin["sin_dato"] = json!(true);
        sin["motivo"] = json!("CODEX_RPC stderr en /Users/persona/.codex/auth.json");
        let v = cuenta(sin);
        assert!(v["sesion"].is_null());
        assert_eq!(v["motivo"], "No se pudo leer la cuota.");
    }

    #[test]
    fn preguntar_sin_ventana_queda_solo_para_el_telefono() {
        // El escritorio conserva su control y la entrada sin ventana no es un comando de la interfaz.
        let (asistente, lib) = (include_str!("asistente.rs"), include_str!("lib.rs"));
        let escritorio = asistente.split("pub(crate) async fn ejecutar_consulta_estructurada").nth(1).unwrap().split("consulta_sin_ventana(").next().unwrap();
        assert!(escritorio.contains("is_focused") && escritorio.contains("return Err"));
        assert!(!lib.contains("consulta_sin_ventana") && !lib.contains("preguntar_desde_telefono"));
        assert!(matches!(rechazo_pregunta(crate::asistente::OCUPADO), Rechazo::NoDisponible(_)));
        let Rechazo::Fallo(m) = rechazo_pregunta("stderr: {\"x\"} CLI_FAILED") else { panic!() };
        assert!(!m.contains("stderr"));
    }

    #[test]
    fn una_respuesta_rechazada_no_muestra_codigos_del_motor() {
        assert!(matches!(rechazo_respuesta("CEREBRO_PREGUNTA_CAMBIO: actualiza"), Rechazo::NoDisponible(_)));
        for e in ["CEREBRO_DESPACHO: respuesta guardada; continúa", "CEREBRO_PROYECTO: carpeta local no disponible", "STORE_LOCKED: ocupado"] {
            let Rechazo::Fallo(m) = rechazo_respuesta(e) else { panic!("{e}") };
            assert!(!m.contains("CEREBRO") && !m.contains("STORE"), "{m}");
        }
    }

    #[test]
    fn el_telefono_solo_alcanza_cinco_ordenes_del_motor() {
        let casos = [
            (AccionMovil::Continuar, None, "continuar"),
            (AccionMovil::Continuar, Some("f"), "reintentar_fase"),
            (AccionMovil::VolverAAuditar, Some("f"), "volver_a_auditar"),
            (AccionMovil::Pausar, None, "pausar"),
            (AccionMovil::CancelarFase, Some("f"), "cancelar_fase"),
        ];
        for (accion, fase, esperada) in casos {
            let (orden, datos) = traducir(accion, "p", fase);
            assert_eq!(orden, esperada);
            assert_eq!(datos["id"], "p");
            assert_eq!(datos["tarea"].as_str(), fase);
            assert!(datos.get("empezar_de_cero").is_none());
        }
        for prohibida in ["cancelar", "crear", "borrar", "aprobar_tarea", "confirmar_integracion", "ampliar_alcance", ""] {
            assert!(AccionMovil::desde(prohibida).is_none());
        }
    }
}
