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
use crate::objetivos::{EstadoTarea, Modo};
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
    recuperar_filtrado(store, dir_resultados, None, None, None)
}

/// Recupera únicamente la tarea cuyo intento coincide con la misión indicada.
pub fn recuperar_mision(store: &mut dyn ObjetivosStore, dir_resultados: &Path, mision_id: &str) -> Result<(), String> {
    recuperar_filtrado(store, dir_resultados, None, Some(mision_id), None)
}

/// Reconcilia sólo el objetivo que el operador acaba de autorizar.
pub fn recuperar_objetivo(store: &mut dyn ObjetivosStore, dir_resultados: &Path, objetivo_id: &str) -> Result<(), String> {
    recuperar_filtrado(store, dir_resultados, Some(objetivo_id), None, None)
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
                            if let Some(tarea) = obj.tareas.get_mut(i) {
                                tarea.estado = EstadoTarea::Fallida;
                                tarea.motivo = format!("BLOQUEO: variante {idx} no disponible para la tarea '{tid}'");
                            }
                            Ok(())
                        })?;
                        continue;
                    }
                };
                let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido en recuperación de tarea '{tid}': {e}"))?;

                match leer_resultado(dir_resultados, &mision_id, &manifiesto) {
                    Ok(Some(ev)) => {
                        // Resultado válido encontrado: aplicar una sola vez
                        store.cambiar(&o.id, "resultado_recuperado", &mut |obj| {
                            if crate::corrida_silencio::conciliar(obj, i, &ev, &manifiesto, None) { return Ok(()) }
                            if crate::cerebro::preguntas::conciliar(obj, i, &ev, false) { return Ok(()) }
                            if crate::autonomia::intento::resolver_estado_auditoria(obj, i, &ev) { return Ok(()); }
                            let tarea = &mut obj.tareas[i];
                            if ev.status == "VERIFIED" {
                                tarea.estado = EstadoTarea::Verificada;
                                tarea.motivo = "Verificación confirmada tras recuperación de reinicio".into();
                                if obj.politica.modo == Modo::Supervisado {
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
