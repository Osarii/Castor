//! Detección de reinicio del sistema y reconciliación de misiones en vuelo.
//!
//! Si un proceso o equipo se reinicia durante un intento:
//! 1. Si existe resultado final válido en `objetivos-resultados/` (con id, manifiesto y terminación limpia),
//!    se reconcilia y aplica una sola vez.
//! 2. Si falta la evidencia o su estado es incierto, vuelve a `EsperandoAprobacion` y nunca
//!    se reintenta automáticamente.

#[cfg(target_os = "linux")]
use std::fs;
use std::path::Path;

use crate::mission::ManifiestoMision;
use crate::objetivo_resultado::leer_resultado;
use crate::mission_orchestration::MOTIVO_FALLO_PRUEBAS;
use crate::objetivos::{EstadoTarea, Modo, Objetivo, Tarea};
use crate::objetivos_store::ObjetivosStore;

/// Obtiene un identificador persistente del arranque del sistema actual.
pub fn identidad_arranque() -> Option<String> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(id) = fs::read_to_string("/proc/sys/kernel/random/boot_id") {
            let trim = id.trim();
            if !trim.is_empty() {
                return Some(trim.to_string());
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        // En macOS podemos consultar sysctl kern.boottime vía libc o Command
        let salida = std::process::Command::new("sysctl")
            .arg("-n")
            .arg("kern.boottime")
            .output();
        if let Ok(out) = salida {
            if out.status.success() {
                let txt = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !txt.is_empty() {
                    return Some(txt);
                }
            }
        }
    }

    None
}


/// Reconcilia y recupera el estado de todos los objetivos tras reiniciar el servicio.
pub fn recuperar(store: &mut dyn ObjetivosStore, dir_resultados: &Path) -> Result<(), String> {
    crate::objetivos_store::limpiar_temporales(dir_resultados);
    crate::fases_git::reparar_registros(dir_resultados, &store.listar()?);
    recuperar_filtrado(store, dir_resultados, None, None, None)?;
    for o in store.listar()?.into_iter().filter(|o| !o.cancelado && !o.vencido
        && o.tareas.iter().any(|t| fallo_legado(t) || crate::cuota_espera::es_aprobacion_implementador_uno(t))) {
        let pausa_manual = o.pausado && store.eventos(&o.id)?.as_array().and_then(|eventos| {
            eventos.iter().rev().filter_map(|e| e["tipo"].as_str())
                .find(|tipo| matches!(*tipo, "pausar" | "continuar" | "despacho_detenido"))
        }) == Some("pausar");
        if o.tareas.iter().any(fallo_legado) {
            store.cambiar(&o.id, "migrar_fallos_pruebas", &mut |actual| {
                migrar_fallos_pruebas(actual);
                if pausa_manual { actual.pausado = true; }
                Ok(())
            })?;
        }
        if o.tareas.iter().any(crate::cuota_espera::es_aprobacion_implementador_uno) {
            let mut migrado = false;
            store.cambiar(&o.id, "migrar_cuota_agotada", &mut |actual| {
                migrado = crate::cuota_espera::migrar_cuota_agotada(actual, dir_resultados);
                if migrado && pausa_manual { actual.pausado = true; }
                Ok(())
            })?;
        }
    }
    for o in store.listar()? {
        migrar_presupuesto(store, dir_resultados, o)?;
    }
    Ok(())
}

fn migrar_presupuesto(store: &mut dyn ObjetivosStore, data: &Path, previo: Objetivo) -> Result<(), String> {
    let mut migrado = previo.clone();
    crate::objetivo_presupuesto::recalcular(&mut migrado, data);
    if previo.pausado && !migrado.pausado && store.eventos(&previo.id)?.as_array().is_some_and(|eventos| {
        eventos.iter().rev().filter_map(|e| e["tipo"].as_str())
            .find(|tipo| matches!(*tipo, "pausar" | "continuar" | "reanudar_fase"
                | "reintentar_fase" | "intento_concedido_usuario" | "aprobar_tarea" | "reejecutar_fase"))
            == Some("pausar")
    }) {
        migrado.pausado = true;
    }
    if previo != migrado {
        store.cambiar(&previo.id, "migrar_presupuesto", &mut |actual| {
            if *actual == previo { *actual = migrado.clone(); }
            Ok(())
        })?;
    }
    Ok(())
}

fn fallo_legado(t: &Tarea) -> bool {
    t.estado == EstadoTarea::EsperandoAprobacion && t.motivo == MOTIVO_FALLO_PRUEBAS
}

/// Recupera las fases que una versión anterior detuvo tras fallar las pruebas.
pub fn migrar_fallos_pruebas(o: &mut Objetivo) {
    if o.cancelado || o.vencido { return; }
    let mut migrado = false;
    for i in 0..o.tareas.len() {
        if fallo_legado(&o.tareas[i]) {
            o.fallo_pruebas(i);
            migrado = true;
        }
    }
    if migrado { o.pausado = false; }
}

/// Recupera únicamente la tarea cuyo intento coincide con la misión indicada.
pub fn recuperar_mision(store: &mut dyn ObjetivosStore, dir_resultados: &Path, mision_id: &str) -> Result<(), String> {
    recuperar_filtrado(store, dir_resultados, None, Some(mision_id), None)
}

/// Reconcilia sólo el objetivo que el operador acaba de autorizar.
pub fn recuperar_objetivo(store: &mut dyn ObjetivosStore, dir_resultados: &Path, objetivo_id: &str) -> Result<(), String> {
    recuperar_filtrado(store, dir_resultados, Some(objetivo_id), None, None)?;
    let previo = store.obtener(objetivo_id)?;
    migrar_presupuesto(store, dir_resultados, previo)
}

/// Recupera un proyecto del objetivo mientras el llamador mantiene su reserva exclusiva.
pub fn recuperar_proyecto(store: &mut dyn ObjetivosStore, dir_resultados: &Path, objetivo_id: &str, proyecto_id: &str) -> Result<(), String> {
    recuperar_filtrado(store, dir_resultados, Some(objetivo_id), None, Some(proyecto_id))
}

fn recuperar_filtrado(store: &mut dyn ObjetivosStore, dir_resultados: &Path, objetivo_id: Option<&str>, mision_id: Option<&str>, proyecto_id: Option<&str>) -> Result<(), String> {
    let objetivos = store.listar()?;

    for o in objetivos {
        if objetivo_id.is_some_and(|id| o.id != id) { continue; }
        for (i, t) in o.tareas.iter().enumerate() {
            if proyecto_id.is_some_and(|id| t.entrada.variantes.get(t.variante)
                .and_then(|v| v.manifiesto.pointer("/project/id")).and_then(serde_json::Value::as_str) != Some(id)) { continue; }
            if t.estado == EstadoTarea::EnCurso && mision_id.is_none_or(|id| t.mision.as_deref() == Some(id)) {
                let tid = t.entrada.id.clone();
                let mision_id = match t.mision.clone() {
                    Some(id) => id,
                    None => {
                        // El estado persistido no demuestra que haya un proceso vivo.
                        store.cambiar(&o.id, "recuperacion_incierta", &mut |obj| {
                            obj.tareas[i].estado = EstadoTarea::EsperandoAprobacion;
                            obj.tareas[i].motivo = "Corrida interrumpida por reinicio de la app".into();
                            Ok(())
                        })?;
                        continue;
                    }
                };

                let variante = match t.entrada.variantes.get(t.variante) {
                    Some(v) => v,
                    None => {
                        let idx = t.variante;
                        store.cambiar(&o.id, "variante_invalida", &mut |obj| {
                            liquidar_interrupcion(obj, i, dir_resultados, &mision_id);
                            if let Some(tarea) = obj.tareas.get_mut(i) {
                                tarea.estado = EstadoTarea::Fallida;
                                tarea.motivo = format!("BLOQUEO: variante {idx} no disponible para la tarea '{tid}'");
                            }
                            Ok(())
                        })?;
                        continue;
                    }
                };
                let manifiesto: ManifiestoMision = match serde_json::from_value(variante.manifiesto.clone()) {
                    Ok(m) => m,
                    Err(e) => {
                        // Un plan ilegible es problema de su fase: los demás objetivos se recuperan igual.
                        store.cambiar(&o.id, "manifiesto_invalido", &mut |obj| {
                            liquidar_interrupcion(obj, i, dir_resultados, &mision_id);
                            obj.tareas[i].estado = EstadoTarea::EsperandoAprobacion;
                            obj.tareas[i].motivo = format!("BLOQUEO: el plan guardado de esta fase no es válido: {e}. El trabajo sigue en su copia.");
                            Ok(())
                        })?;
                        continue;
                    }
                };

                let verificada = crate::objetivo_resultado::leer_evidencia(dir_resultados, &mision_id).ok().flatten()
                    .is_some_and(|ev| ev.status == "VERIFIED");
                if !verificada {
                    match crate::fase_silencio::recuperar(dir_resultados, &manifiesto, &mision_id) {
                        Ok(Some(c)) => {
                            store.cambiar(&o.id, "checkpoint_interrumpido", &mut |obj| {
                                obj.tareas[i].checkpoint = Some(c.clone());
                                Ok(())
                            })?;
                        }
                        Ok(None) => {}
                        Err(error) => {
                            store.cambiar(&o.id, "checkpoint_no_disponible", &mut |obj| {
                                liquidar_interrupcion(obj, i, dir_resultados, &mision_id);
                                obj.tareas[i].estado = EstadoTarea::EsperandoAprobacion;
                                obj.tareas[i].motivo = format!("BLOQUEO: no se pudo guardar el punto de control: {error}. El respaldo se conserva; puedes elegir «Empezar de cero».");
                                Ok(())
                            })?;
                            continue;
                        }
                    }
                }

                match leer_resultado(dir_resultados, &mision_id, &manifiesto) {
                    Ok(Some(ev)) => {
                        // Resultado válido encontrado: aplicar una sola vez
                        store.cambiar(&o.id, "resultado_recuperado", &mut |obj| {
                            if obj.tareas[i].estado != EstadoTarea::EnCurso || obj.tareas[i].mision.as_deref() != Some(&mision_id) { return Ok(()); }
                            obj.liquidar_intento(i, &ev, Some(dir_resultados));
                            if crate::corrida_silencio::conciliar(obj, i, &ev, &manifiesto, None) { return Ok(()) }
                            if crate::cerebro::preguntas::conciliar(obj, i, &ev, false) { return Ok(()); }
                            if crate::cerebro::cupos::conciliar(obj, i, &ev) { return Ok(()); }
                            if crate::cuota_espera::conciliar(obj, i, &ev) { return Ok(()); }
                            if ev.status != "VERIFIED" && obj.presupuesto_agotado() {
                                obj.fallar_por_presupuesto(i);
                                return Ok(());
                            }
                            if crate::autonomia::intento::resolver_fallo_pruebas(obj, i, &ev) { return Ok(()); }
                            if crate::autonomia::intento::resolver_estado_auditoria(obj, i, &ev) { return Ok(()); }
                            let tarea = &mut obj.tareas[i];
                            if ev.status == "VERIFIED" {
                                tarea.estado = EstadoTarea::Verificada;
                                tarea.checkpoint = None;
                                tarea.motivo = "Verificación confirmada tras recuperación de reinicio".into();
                                if obj.politica.modo == Modo::Supervisado && !obj.ejecucion_automatica() {
                                    obj.pausado = true;
                                }
                            } else {
                                let err_msg = match (&ev.reason, &ev.error) {
                                    (Some(reason), Some(error)) => format!("{reason}: {error}"),
                                    (Some(reason), None) => reason.clone(),
                                    (None, Some(error)) => error.clone(),
                                    (None, None) => "Fallo en auditoría o pruebas".into(),
                                };
                                let firma = format!("{}:{}", ev.status, crate::contracts::sha256_hex(&err_msg));
                                obj.fallo_con_motivo(i, firma, format!("{}: {err_msg}", ev.status), false);
                            }
                            Ok(())
                        })?;
                    }
                    Ok(None) | Err(_) => {
                        // Sin proceso vivo ni resultado final, requiere autorización humana.
                        store.cambiar(&o.id, "bloqueo_recuperacion_incierta", &mut |obj| {
                            if obj.tareas[i].estado != EstadoTarea::EnCurso || obj.tareas[i].mision.as_deref() != Some(&mision_id) { return Ok(()); }
                            liquidar_interrupcion(obj, i, dir_resultados, &mision_id);
                            let tarea = &mut obj.tareas[i];
                            tarea.estado = EstadoTarea::EsperandoAprobacion;
                            tarea.motivo = "Corrida interrumpida por reinicio de la app".into();
                            Ok(())
                        })?;
                    }
                }
            }
        }
    }

    Ok(())
}

fn liquidar_interrupcion(o: &mut Objetivo, i: usize, data: &Path, run: &str) {
    let ev = crate::objetivo_resultado::leer_evidencia(data, run).ok().flatten();
    o.liquidar_uso(i, run, ev.as_ref(), Some(data));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objetivos::{NuevoObjetivo, Politica, TareaInput, Variante};
    use crate::objetivos_store::JsonObjetivosStore;
    use serde_json::json;

    #[test]
    fn recuperar_no_hace_panico_si_variante_esta_fuera_de_rango() {
        let dir = std::env::temp_dir().join(format!("fiber-reinicio-var-{}", uuid::Uuid::new_v4()));
        let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
        let entrada = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: "sol-corrupta".into(),
            titulo: "Objetivo con variante corrupta".into(),
            politica: Politica::default(),
            tareas: vec![TareaInput {
                id: "t1".into(),
                criterio: "criterio".into(),
                depende_de: vec![],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: json!({ "project": { "id": "p1" } }),
                }],
            }],
        };
        let creado = entrada.construir();
        store.crear(&creado).unwrap();
        store
            .cambiar(&creado.id, "corromper_estado", &mut |obj| {
                obj.tareas[0].estado = EstadoTarea::EnCurso;
                obj.tareas[0].mision = Some("mision-1".into());
                obj.tareas[0].variante = 5; // índice fuera de rango
                Ok(())
            })
            .unwrap();

        recuperar(&mut store, &dir).expect("la recuperación no debe abortar por variante inválida");

        let tras = store.obtener(&creado.id).unwrap();
        assert_eq!(tras.tareas[0].estado, EstadoTarea::Fallida);
        assert!(tras.tareas[0].motivo.contains("variante 5 no disponible"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
