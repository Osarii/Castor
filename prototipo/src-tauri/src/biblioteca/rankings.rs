//! Descarga segura, caché diferida y despacho nativo para rankings y empresas (L2).
use super::red;
use fiber_rs::biblioteca::{
    cache::{self, TTL_EMPRESAS_SEGS, TTL_TENDENCIAS_SEGS},
    empresas::{self, FiltroEmpresas},
    esquema::{
        parsear_empresas, parsear_tendencias, validar_slug_empresa, CatalogoValidado,
        DatosEmpresas, DatosTendencias,
    },
    rankings::{self, FiltroRanking, TipoRanking},
};
use serde_json::Value;
use std::{
    path::Path,
    sync::{Arc, Mutex, OnceLock},
};

#[derive(Clone)]
struct TendenciasEnMemoria {
    fuente: String,
    actualizado_en: u64,
    datos: Arc<DatosTendencias>,
}

#[derive(Clone)]
struct EmpresasEnMemoria {
    fuente: String,
    actualizado_en: u64,
    datos: Arc<DatosEmpresas>,
}

#[derive(Default)]
struct EstadoRankings {
    tendencias: Mutex<Option<TendenciasEnMemoria>>,
    empresas: Mutex<Option<EmpresasEnMemoria>>,
}

static ESTADO_RANKINGS: OnceLock<EstadoRankings> = OnceLock::new();
fn estado() -> &'static EstadoRankings {
    ESTADO_RANKINGS.get_or_init(EstadoRankings::default)
}

pub fn limpiar_memoria() {
    if let Some(st) = ESTADO_RANKINGS.get() {
        if let Ok(mut g) = st.tendencias.lock() {
            *g = None;
        }
        if let Ok(mut g) = st.empresas.lock() {
            *g = None;
        }
    }
}

fn resolver_respaldo<T: Clone>(
    slot: &Mutex<Option<T>>,
    respaldo: Option<T>,
    aviso_cache: &str,
    error_sin_cache: &str,
) -> Result<(T, bool, String), String> {
    if let Some(mem) = respaldo {
        if let Ok(mut g) = slot.lock() {
            *g = Some(mem.clone());
        }
        Ok((mem, true, aviso_cache.into()))
    } else {
        Err(error_sin_cache.into())
    }
}

async fn obtener_catalogo_cacheado_si_existe(
    data: &Path,
) -> Option<(String, u64, Arc<CatalogoValidado>)> {
    if let Some(mem) = super::catalogo_en_memoria_actual() {
        return Some(mem);
    }
    let ruta = data.to_path_buf();
    let en_disco = tauri::async_runtime::spawn_blocking(move || cache::leer_catalogo(&ruta))
        .await
        .ok()
        .flatten()?;
    Some((en_disco.fuente, en_disco.actualizado_en, Arc::new(en_disco.catalogo)))
}

async fn obtener_catalogo_para_rankings(data: &Path) -> Option<(String, u64, Arc<CatalogoValidado>)> {
    if let Some(cache) = obtener_catalogo_cacheado_si_existe(data).await {
        return Some(cache);
    }
    super::cargar_catalogo_si_disponible(data).await?;
    super::catalogo_en_memoria_actual()
}

async fn cargar_tendencias_en_memoria(
    data: &Path,
    forzar: bool,
) -> Result<(TendenciasEnMemoria, bool, String), String> {
    let ahora = cache::ahora_unix();
    let en_memoria = estado().tendencias.lock().ok().and_then(|g| g.clone());

    if !forzar {
        if let Some(ref mem) = en_memoria {
            if cache::es_vigente(mem.actualizado_en, ahora, TTL_TENDENCIAS_SEGS) {
                return Ok((mem.clone(), true, String::new()));
            }
        }
    }

    let ruta_disco = data.to_path_buf();
    let en_disco = tauri::async_runtime::spawn_blocking(move || cache::leer_tendencias(&ruta_disco))
        .await
        .ok()
        .flatten();

    if !forzar {
        if let Some(ref disco) = en_disco {
            if cache::es_vigente(disco.actualizado_en, ahora, TTL_TENDENCIAS_SEGS) {
                let mem = TendenciasEnMemoria {
                    fuente: disco.fuente.clone(),
                    actualizado_en: disco.actualizado_en,
                    datos: Arc::new(disco.datos.clone()),
                };
                if let Ok(mut g) = estado().tendencias.lock() {
                    *g = Some(mem.clone());
                }
                return Ok((mem, true, String::new()));
            }
        }
    }

    let respaldo = en_memoria.or_else(|| {
        en_disco.map(|d| TendenciasEnMemoria {
            fuente: d.fuente,
            actualizado_en: d.actualizado_en,
            datos: Arc::new(d.datos),
        })
    });

    let descarga = red::descargar_url(red::URL_TRENDING_AITMPL, red::POLITICA_AITMPL_DATOS).await;
    let respuesta = match descarga {
        Ok(r) if (200..300).contains(&r.estado) => r,
        Ok(_) => {
            return resolver_respaldo(
                &estado().tendencias,
                respaldo,
                "BIBLIOTECA_RED: aitmpl.com no devolvió los rankings. Se muestra la caché local.",
                "BIBLIOTECA_RED: aitmpl.com no pudo entregar los rankings en este momento. Puedes usar el explorador de GitHub.",
            );
        }
        Err(err) => {
            return resolver_respaldo(
                &estado().tendencias,
                respaldo,
                &format!("No se pudieron actualizar los rankings ({err}). Se muestran los últimos datos guardados."),
                &err,
            );
        }
    };

    let cuerpo = respuesta.cuerpo;
    let url_final = respuesta.url_final;
    let validado = tauri::async_runtime::spawn_blocking(move || parsear_tendencias(&cuerpo))
        .await
        .map_err(|_| "BIBLIOTECA_FALLO: falló la validación de rankings".to_string())?;

    let datos = match validado {
        Ok(t) => Arc::new(t),
        Err(err) => {
            return resolver_respaldo(
                &estado().tendencias,
                respaldo,
                &format!("El formato remoto de rankings cambió o no pasó validación ({err}). Se muestran los últimos datos guardados."),
                &err,
            );
        }
    };

    let actualizado_en = cache::ahora_unix();
    let ruta_guardar = data.to_path_buf();
    let fuente_guardar = url_final.clone();
    let datos_guardar = datos.clone();
    let guardado = tauri::async_runtime::spawn_blocking(move || {
        cache::guardar_tendencias(&ruta_guardar, &fuente_guardar, actualizado_en, &datos_guardar)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .is_some();

    let mem = TendenciasEnMemoria {
        fuente: url_final,
        actualizado_en,
        datos,
    };
    if let Ok(mut g) = estado().tendencias.lock() {
        *g = Some(mem.clone());
    }
    let aviso = if guardado {
        String::new()
    } else {
        "No se pudo guardar la caché local de rankings.".into()
    };
    Ok((mem, false, aviso))
}

async fn cargar_empresas_en_memoria(
    data: &Path,
    forzar: bool,
) -> Result<(EmpresasEnMemoria, bool, String), String> {
    let ahora = cache::ahora_unix();
    let en_memoria = estado().empresas.lock().ok().and_then(|g| g.clone());

    if !forzar {
        if let Some(ref mem) = en_memoria {
            if cache::es_vigente(mem.actualizado_en, ahora, TTL_EMPRESAS_SEGS) {
                return Ok((mem.clone(), true, String::new()));
            }
        }
    }

    let ruta_disco = data.to_path_buf();
    let en_disco = tauri::async_runtime::spawn_blocking(move || cache::leer_empresas(&ruta_disco))
        .await
        .ok()
        .flatten();

    if !forzar {
        if let Some(ref disco) = en_disco {
            if cache::es_vigente(disco.actualizado_en, ahora, TTL_EMPRESAS_SEGS) {
                let mem = EmpresasEnMemoria {
                    fuente: disco.fuente.clone(),
                    actualizado_en: disco.actualizado_en,
                    datos: Arc::new(disco.datos.clone()),
                };
                if let Ok(mut g) = estado().empresas.lock() {
                    *g = Some(mem.clone());
                }
                return Ok((mem, true, String::new()));
            }
        }
    }

    let respaldo = en_memoria.or_else(|| {
        en_disco.map(|d| EmpresasEnMemoria {
            fuente: d.fuente,
            actualizado_en: d.actualizado_en,
            datos: Arc::new(d.datos),
        })
    });

    let descarga = red::descargar_url(red::URL_COMPANIES_AITMPL, red::POLITICA_AITMPL_DATOS).await;
    let respuesta = match descarga {
        Ok(r) if (200..300).contains(&r.estado) => r,
        Ok(_) => {
            return resolver_respaldo(
                &estado().empresas,
                respaldo,
                "BIBLIOTECA_RED: aitmpl.com no devolvió la lista de empresas. Se muestra la caché local.",
                "BIBLIOTECA_RED: aitmpl.com no pudo entregar las empresas en este momento. Puedes usar el explorador de GitHub.",
            );
        }
        Err(err) => {
            return resolver_respaldo(
                &estado().empresas,
                respaldo,
                &format!("No se pudo actualizar la lista de empresas ({err}). Se muestran los últimos datos guardados."),
                &err,
            );
        }
    };

    let cuerpo = respuesta.cuerpo;
    let url_final = respuesta.url_final;
    let validado = tauri::async_runtime::spawn_blocking(move || parsear_empresas(&cuerpo))
        .await
        .map_err(|_| "BIBLIOTECA_FALLO: falló la validación de empresas".to_string())?;

    let datos = match validado {
        Ok(e) => Arc::new(e),
        Err(err) => {
            return resolver_respaldo(
                &estado().empresas,
                respaldo,
                &format!("El formato remoto de empresas cambió o no pasó validación ({err}). Se muestran los últimos datos guardados."),
                &err,
            );
        }
    };

    let actualizado_en = cache::ahora_unix();
    let ruta_guardar = data.to_path_buf();
    let fuente_guardar = url_final.clone();
    let datos_guardar = datos.clone();
    let guardado = tauri::async_runtime::spawn_blocking(move || {
        cache::guardar_empresas(&ruta_guardar, &fuente_guardar, actualizado_en, &datos_guardar)
    })
    .await
    .ok()
    .and_then(Result::ok)
    .is_some();

    let mem = EmpresasEnMemoria {
        fuente: url_final,
        actualizado_en,
        datos,
    };
    if let Ok(mut g) = estado().empresas.lock() {
        *g = Some(mem.clone());
    }
    let aviso = if guardado {
        String::new()
    } else {
        "No se pudo guardar la caché local de empresas.".into()
    };
    Ok((mem, false, aviso))
}

pub async fn accion_ranking(data: &Path, datos: Value) -> Result<Value, String> {
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let filtro: FiltroRanking = if datos.is_null() {
        FiltroRanking::default()
    } else {
        serde_json::from_value(datos)
            .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de ranking inválidos".to_string())?
    };
    let es_mas_instalados = filtro
        .lista
        .as_deref()
        .and_then(TipoRanking::desde_clave)
        == Some(TipoRanking::Instalados);
    let catalogo_cache = obtener_catalogo_para_rankings(data).await;

    match cargar_tendencias_en_memoria(data, forzar).await {
        Ok((mem, desde_cache, aviso)) => {
            let cat_arc = catalogo_cache.as_ref().map(|(_, _, c)| c.clone());
            tauri::async_runtime::spawn_blocking(move || {
                let salida = rankings::consultar_ranking(
                    &mem.datos,
                    cat_arc.as_deref(),
                    &filtro,
                    mem.fuente,
                    mem.actualizado_en,
                    desde_cache,
                    aviso,
                )?;
                serde_json::to_value(salida)
                    .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el ranking".to_string())
            })
            .await
            .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta del ranking".to_string())?
        }
        Err(err) if es_mas_instalados => {
            let Some((fuente_cat, actualizado_cat, cat_arc)) = catalogo_cache else {
                return Err(err);
            };
            let aviso = format!(
                "No se pudo consultar trending-data.json ({err}). Se muestran los más instalados según el catálogo guardado."
            );
            tauri::async_runtime::spawn_blocking(move || {
                let salida = rankings::consultar_mas_instalados_catalogo(
                    &cat_arc,
                    filtro.tipo.as_deref(),
                    filtro.limite,
                    filtro.mostrar_bloqueadas,
                    fuente_cat,
                    actualizado_cat,
                    true,
                    aviso,
                )?;
                serde_json::to_value(salida)
                    .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el ranking".to_string())
            })
            .await
            .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta del ranking".to_string())?
        }
        Err(err) => Err(err),
    }
}

pub async fn accion_rankings_resumen(data: &Path, datos: Value) -> Result<Value, String> {
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let mostrar_bloqueadas = datos.get("mostrarBloqueadas").and_then(Value::as_bool).unwrap_or(false);
    let tipo = datos
        .get("tipo")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let limite = datos
        .get("limite")
        .and_then(Value::as_u64)
        .map(|n| n as usize);
    let (mem, desde_cache, aviso) = cargar_tendencias_en_memoria(data, forzar).await?;
    let cat_arc = obtener_catalogo_para_rankings(data).await.map(|(_, _, c)| c);
    tauri::async_runtime::spawn_blocking(move || {
        let salida = rankings::consultar_resumen_rankings(
            &mem.datos,
            cat_arc.as_deref(),
            tipo.as_deref(),
            limite,
            mostrar_bloqueadas,
            mem.fuente,
            mem.actualizado_en,
            desde_cache,
            aviso,
        )?;
        serde_json::to_value(salida)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el resumen de rankings".to_string())
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta del resumen de rankings".to_string())?
}

pub async fn accion_empresas(data: &Path, datos: Value) -> Result<Value, String> {
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let filtro: FiltroEmpresas = if datos.is_null() {
        FiltroEmpresas::default()
    } else {
        serde_json::from_value(datos)
            .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de empresas inválidos".to_string())?
    };
    let (mem, desde_cache, aviso) = cargar_empresas_en_memoria(data, forzar).await?;
    let cat_arc = obtener_catalogo_cacheado_si_existe(data)
        .await
        .map(|(_, _, c)| c);
    tauri::async_runtime::spawn_blocking(move || {
        let salida = empresas::consultar_empresas(
            &mem.datos,
            cat_arc.as_deref(),
            &filtro,
            mem.fuente,
            mem.actualizado_en,
            desde_cache,
            aviso,
        )?;
        serde_json::to_value(salida)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar la lista de empresas".to_string())
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta de empresas".to_string())?
}

pub async fn accion_empresa_detalle(data: &Path, datos: Value) -> Result<Value, String> {
    let mostrar_bloqueadas = datos.get("mostrarBloqueadas").and_then(Value::as_bool).unwrap_or(false);
    let raw_slug = datos
        .get("slug")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("BIBLIOTECA_DATOS: falta el identificador (slug) de la empresa")?;
    let slug = validar_slug_empresa(raw_slug)
        .map_err(|_| "BIBLIOTECA_DATOS: slug de empresa inválido".to_string())?;
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let cargar_catalogo = datos
        .get("cargarCatalogo")
        .and_then(Value::as_bool)
        .unwrap_or(true);

    let (mem, desde_cache, aviso) = cargar_empresas_en_memoria(data, forzar).await?;
    let tiene_declarados = mem
        .datos
        .companies
        .iter()
        .find(|e| e.slug == slug)
        .is_some_and(|e| !e.components.is_empty());

    let mut cat_arc = obtener_catalogo_cacheado_si_existe(data)
        .await
        .map(|(_, _, c)| c);
    if cat_arc.is_none() && cargar_catalogo && tiene_declarados {
        cat_arc = super::cargar_catalogo_si_disponible(data).await;
    }

    tauri::async_runtime::spawn_blocking(move || {
        let det = empresas::detalle_empresa(
            &mem.datos,
            cat_arc.as_deref(),
            &slug,
            mostrar_bloqueadas,
            mem.fuente,
            mem.actualizado_en,
            desde_cache,
            aviso,
        )?;
        serde_json::to_value(det)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el detalle de empresa".to_string())
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta de detalle de empresa".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respaldo_devuelve_cache_cuando_existe_y_error_si_no() {
        let slot = Mutex::new(None::<u32>);
        let err = resolver_respaldo(&slot, None, "aviso", "BIBLIOTECA_RED: fallo").unwrap_err();
        assert_eq!(err, "BIBLIOTECA_RED: fallo");
        assert_eq!(*slot.lock().unwrap(), None);

        let (val, desde_cache, aviso) =
            resolver_respaldo(&slot, Some(42), "se usa caché", "error").unwrap();
        assert_eq!(val, 42);
        assert!(desde_cache);
        assert_eq!(aviso, "se usa caché");
        assert_eq!(*slot.lock().unwrap(), Some(42));
    }

    #[test]
    fn limpiar_memoria_es_segura_antes_y_despues_de_inicializar() {
        limpiar_memoria();
        let _ = estado();
        limpiar_memoria();
        assert!(estado().tendencias.lock().unwrap().is_none());
        assert!(estado().empresas.lock().unwrap().is_none());
    }
}
