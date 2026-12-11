//! Acciones nativas y red de biblioteca. Carga diferida: no inicia nada al arrancar.
use fiber_rs::biblioteca::{
    cache::{
        self, CacheArchivo, CacheGithub, TTL_ARCHIVO_SEGS, TTL_CATALOGO_SEGS, TTL_GITHUB_SEGS,
    },
    consulta::{self, FiltroCatalogo},
    esquema::{
        construir_consulta_github, parsear_catalogo, parsear_respuesta_github,
        validar_url_web_segura, CatalogoValidado, VERSION_CATALOGO,
    },
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex, OnceLock},
};

mod instalacion;
mod rankings;
mod red;
mod seguridad;
mod reforzado;

#[derive(Clone)]
pub(super) struct CatalogoEnMemoria {
    fuente: String,
    actualizado_en: u64,
    pub(super) catalogo: Arc<CatalogoValidado>,
    huella: String,
    validadores: cache::ValidadoresCatalogo,
}

impl CatalogoEnMemoria {
    fn desde_disco(disco: cache::CacheCatalogo) -> Result<Self, String> {
        let huella = cache::huella_catalogo(&disco.catalogo)?;
        Ok(Self {
            fuente: disco.fuente,
            actualizado_en: disco.actualizado_en,
            catalogo: Arc::new(disco.catalogo),
            huella,
            validadores: disco.validadores,
        })
    }

    fn revalidar(&mut self, actualizado_en: u64, nuevos: cache::ValidadoresCatalogo) {
        self.actualizado_en = actualizado_en;
        if nuevos.etag.is_some() { self.validadores.etag = nuevos.etag; }
        if nuevos.last_modified.is_some() { self.validadores.last_modified = nuevos.last_modified; }
    }
}

#[derive(Default)]
struct PresupuestoGithub {
    intentos: Vec<u64>,
    bloqueo_hasta: u64,
    activa: bool,
}

impl PresupuestoGithub {
    fn comprobar_y_reservar(&mut self, ahora: u64) -> Result<(), String> {
        self.intentos.retain(|&t| ahora.saturating_sub(t) < TTL_GITHUB_SEGS && t <= ahora);
        let ultimo_minuto: Vec<u64> = self
            .intentos
            .iter()
            .copied()
            .filter(|&t| ahora.saturating_sub(t) < 60)
            .collect();
        let limite_minuto = if ultimo_minuto.len() >= 10 {
            ultimo_minuto[0].saturating_add(60)
        } else {
            0
        };
        let limite_hora = if self.intentos.len() >= 60 {
            self.intentos[0].saturating_add(TTL_GITHUB_SEGS)
        } else {
            0
        };
        let limite = self.bloqueo_hasta.max(limite_minuto).max(limite_hora);
        if limite > ahora {
            let espera = limite.saturating_sub(ahora).max(1);
            return Err(format!(
                "BIBLIOTECA_LIMITE: Límite de consultas a GitHub alcanzado. Reintenta en {espera} s."
            ));
        }
        if self.activa {
            return Err("BIBLIOTECA_OCUPADO: Ya hay una consulta a GitHub en curso. Espera a que termine.".into());
        }
        self.activa = true;
        self.intentos.push(ahora);
        Ok(())
    }

    fn registrar_bloqueo(&mut self, ahora: u64, retry_after: Option<&str>, reset: Option<&str>) {
        let mut hasta = ahora.saturating_add(60);
        if let Some(r) = reset.and_then(|s| s.trim().parse::<u64>().ok()) {
            hasta = hasta.max(r);
        }
        if let Some(ra) = retry_after.and_then(|s| s.trim().parse::<u64>().ok()) {
            hasta = hasta.max(ahora.saturating_add(ra));
        }
        self.bloqueo_hasta = self.bloqueo_hasta.max(hasta);
    }
}

struct GuardiaGithub<'a>(&'a Mutex<PresupuestoGithub>);
impl Drop for GuardiaGithub<'_> {
    fn drop(&mut self) {
        if let Ok(mut g) = self.0.lock() {
            g.activa = false;
        }
    }
}

#[derive(Default)]
struct EstadoBiblioteca {
    catalogo: Mutex<Option<CatalogoEnMemoria>>,
    github: Mutex<PresupuestoGithub>,
    refresco: tauri::async_runtime::Mutex<()>,
}

static ESTADO: OnceLock<EstadoBiblioteca> = OnceLock::new();
fn estado() -> &'static EstadoBiblioteca {
    ESTADO.get_or_init(EstadoBiblioteca::default)
}

pub(super) fn catalogo_en_memoria_actual() -> Option<(String, u64, Arc<CatalogoValidado>)> {
    ESTADO
        .get()?
        .catalogo
        .lock()
        .ok()
        .and_then(|g| g.clone())
        .map(|m| (m.fuente, m.actualizado_en, m.catalogo))
}

pub(super) async fn cargar_catalogo_si_disponible(data: &Path) -> Option<Arc<CatalogoValidado>> {
    cargar_catalogo_en_memoria(data, false)
        .await
        .ok()
        .map(|(m, _, _)| m.catalogo)
}

fn fecha_utc_yyyy_mm_dd(segundos_unix: u64) -> String {
    let z = (segundos_unix / 86_400) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

pub(super) async fn cargar_catalogo_en_memoria(
    data: &Path,
    forzar: bool,
) -> Result<(CatalogoEnMemoria, bool, String), String> {
    let _refresco = estado().refresco.lock().await;
    let ahora = cache::ahora_unix();
    let en_memoria = estado().catalogo.lock().ok().and_then(|g| g.clone());
    let respaldo = if en_memoria.is_some() {
        en_memoria
    } else {
        let ruta = data.to_path_buf();
        tauri::async_runtime::spawn_blocking(move || {
            cache::leer_catalogo(&ruta).and_then(|d| CatalogoEnMemoria::desde_disco(d).ok())
        }).await.ok().flatten()
    };
    if !forzar && respaldo.as_ref().is_some_and(|c| cache::es_vigente(c.actualizado_en, ahora, TTL_CATALOGO_SEGS)) {
        return devolver_respaldo(respaldo, "", "");
    }

    let condicional = respaldo.as_ref().filter(|m| m.validadores.disponibles())
        .map(|m| (m.fuente.as_str(), &m.validadores));
    let respuesta = match red::descargar_catalogo(condicional, forzar).await {
        Ok(r) if (200..300).contains(&r.estado) || r.estado == 304 => r,
        Ok(_) => return devolver_respaldo(
            respaldo,
            "BIBLIOTECA_RED: aitmpl.com no devolvió el catálogo. Se muestra la caché local.",
            "BIBLIOTECA_RED: aitmpl.com no pudo entregar el catálogo en este momento. Puedes usar el explorador de GitHub.",
        ),
        Err(err) => return devolver_respaldo(
            respaldo,
            &format!("No se pudo actualizar el catálogo ({err}). Se muestran los últimos datos guardados."),
            &err,
        ),
    };
    let actualizado_en = cache::ahora_unix();
    let desde_cache = respuesta.estado == 304;
    let mem = if desde_cache {
        let mut mem = respaldo.ok_or("BIBLIOTECA_RED: respuesta 304 sin catálogo guardado")?;
        mem.revalidar(actualizado_en, respuesta.validadores);
        mem
    } else {
        let validado = tauri::async_runtime::spawn_blocking(move || {
            let catalogo = parsear_catalogo(&respuesta.cuerpo)?;
            CatalogoEnMemoria::desde_disco(cache::CacheCatalogo {
                version: VERSION_CATALOGO,
                fuente: respuesta.url_final,
                actualizado_en,
                catalogo,
                validadores: respuesta.validadores,
            })
        }).await.map_err(|_| "BIBLIOTECA_FALLO: falló la validación del catálogo".to_string())?;
        match validado {
            Ok(mem) => mem,
            Err(err) => return devolver_respaldo(
                respaldo,
                &format!("El formato remoto del catálogo cambió o no pasó validación ({err}). Se muestran los últimos datos guardados."),
                &err,
            ),
        }
    };

    let ruta = data.to_path_buf();
    let guardar = mem.clone();
    let guardado = tauri::async_runtime::spawn_blocking(move || {
        cache::guardar_catalogo_validado(&ruta, &guardar.fuente, actualizado_en, &guardar.catalogo, guardar.validadores)
    }).await.is_ok_and(|r| r.is_ok());
    if let Ok(mut g) = estado().catalogo.lock() {
        *g = Some(mem.clone());
    }
    let aviso = if guardado { String::new() } else { "No se pudo guardar la caché local del catálogo.".into() };
    Ok((mem, desde_cache, aviso))
}

fn devolver_respaldo(
    respaldo: Option<CatalogoEnMemoria>,
    aviso_cache: &str,
    error_sin_cache: &str,
) -> Result<(CatalogoEnMemoria, bool, String), String> {
    if let Some(mem) = respaldo {
        if let Ok(mut g) = estado().catalogo.lock() {
            *g = Some(mem.clone());
        }
        Ok((mem, true, aviso_cache.into()))
    } else {
        Err(error_sin_cache.into())
    }
}

async fn accion_buscar(data: &Path, datos: Value) -> Result<Value, String> {
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let filtro: FiltroCatalogo = if datos.is_null() {
        FiltroCatalogo::default()
    } else {
        serde_json::from_value(datos)
            .map_err(|_| "BIBLIOTECA_FILTRO: parámetros de búsqueda inválidos".to_string())?
    };
    let (mem, desde_cache, aviso) = cargar_catalogo_en_memoria(data, forzar).await?;
    let ruta = data.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        let salida = consulta::consultar(
            Some(&ruta),
            &mem.huella,
            &mem.catalogo,
            &filtro,
            mem.fuente,
            mem.actualizado_en,
            desde_cache,
            aviso,
        )?;
        serde_json::to_value(salida)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el catálogo".to_string())
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la consulta del catálogo".to_string())?
}

async fn accion_detalle(data: &Path, datos: Value) -> Result<Value, String> {
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento")?
        .to_string();
    let (mem, _, _) = cargar_catalogo_en_memoria(data, false).await?;
    let ruta = data.to_path_buf();
    tauri::async_runtime::spawn_blocking(move || {
        let mut det = consulta::detalle(&mem.catalogo, &id)?;
        det.bytes_totales = consulta::bytes_cacheados(&ruta, &det.id, &det.archivos);
        serde_json::to_value(det)
            .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el detalle".to_string())
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la carga del detalle".to_string())?
}

async fn accion_archivo(data: &Path, datos: Value) -> Result<Value, String> {
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento")?
        .to_string();
    let ruta_solicitada = datos
        .get("rutaRepo")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let requiere_sha_original = datos.get("shaOriginal").and_then(Value::as_bool).unwrap_or(false);

    let (mem, _, _) = cargar_catalogo_en_memoria(data, false).await?;
    let id_buscar = id.clone();
    let det = tauri::async_runtime::spawn_blocking(move || consulta::detalle(&mem.catalogo, &id_buscar))
        .await
        .map_err(|_| "BIBLIOTECA_FALLO: falló la resolución de archivos".to_string())??;

    let archivo_info = match ruta_solicitada {
        Some(ref ruta) => det
            .archivos
            .iter()
            .find(|a| a.ruta_repo == *ruta || a.nombre == *ruta)
            .cloned()
            .ok_or("BIBLIOTECA_ARCHIVO: el archivo pedido no pertenece a este elemento")?,
        None => det
            .archivos
            .first()
            .cloned()
            .ok_or("BIBLIOTECA_ARCHIVO: este elemento no declara archivos")?,
    };

    let clave = format!("{}:{}", det.id, archivo_info.ruta_repo);
    let ahora = cache::ahora_unix();
    let ruta_cache = data.to_path_buf();
    let clave_leer = clave.clone();
    let cacheado = tauri::async_runtime::spawn_blocking(move || cache::leer_archivo(&ruta_cache, &clave_leer))
        .await
        .ok()
        .flatten();

    if !forzar {
        if let Some(ref c) = cacheado {
            if cache::es_vigente(c.actualizado_en, ahora, TTL_ARCHIVO_SEGS)
                && (!requiere_sha_original || c.sha256_original.is_some())
            {
                let contenido_seguro = fiber_rs::secretos::redactar(&c.contenido);
                return Ok(json!({
                    "version": VERSION_CATALOGO,
                    "id": det.id,
                    "rutaRepo": c.ruta_repo,
                    "nombre": c.nombre,
                    "fuente": c.fuente,
                    "actualizadoEn": c.actualizado_en,
                    "sha256": c.sha256,
                    "sha256Original": c.sha256_original,
                    "bytes": c.bytes,
                    "contenido": contenido_seguro,
                    "desdeCache": true,
                    "aviso": "",
                }));
            }
        }
    }

    let mut ultimo_error = "BIBLIOTECA_ARCHIVO: no se encontró el archivo en davila7/claude-code-templates".to_string();
    for candidato in &archivo_info.candidatos_repo {
        let url = red::url_archivo_repo(candidato)?;
        match red::descargar_url(&url, red::POLITICA_RAW_GITHUB).await {
            Ok(resp) if (200..300).contains(&resp.estado) => {
                if resp.cuerpo.contains(&0) {
                    return Err("BIBLIOTECA_ARCHIVO: el archivo remoto contiene bytes binarios no legibles".to_string());
                }
                let contenido_crudo = String::from_utf8(resp.cuerpo).map_err(|_| {
                    "BIBLIOTECA_ARCHIVO: el archivo remoto no es texto UTF-8 legible".to_string()
                })?;
                let contenido = fiber_rs::secretos::redactar(&contenido_crudo);
                let bytes = contenido.len();
                let sha256 = cache::sha256_hex(contenido.as_bytes());
                let actualizado_en = cache::ahora_unix();
                let registro = CacheArchivo {
                    version: VERSION_CATALOGO,
                    clave: clave.clone(),
                    ruta_repo: candidato.clone(),
                    nombre: archivo_info.nombre.clone(),
                    fuente: resp.url_final.clone(),
                    actualizado_en,
                    sha256: sha256.clone(),
                    sha256_original: Some(cache::sha256_hex(contenido_crudo.as_bytes())),
                    bytes,
                    contenido: contenido.clone(),
                };
                let ruta_guardar = data.to_path_buf();
                let reg_guardar = registro.clone();
                let guardado = tauri::async_runtime::spawn_blocking(move || {
                    cache::guardar_archivo(&ruta_guardar, &reg_guardar)
                })
                .await
                .ok()
                .and_then(Result::ok)
                .is_some();
                return Ok(json!({
                    "version": VERSION_CATALOGO,
                    "id": det.id,
                    "rutaRepo": registro.ruta_repo,
                    "nombre": registro.nombre,
                    "fuente": registro.fuente,
                    "actualizadoEn": registro.actualizado_en,
                    "sha256": registro.sha256,
                    "sha256Original": registro.sha256_original,
                    "bytes": registro.bytes,
                    "contenido": registro.contenido,
                    "desdeCache": false,
                    "aviso": if guardado { "" } else { "No se pudo guardar el archivo en la caché local." },
                }));
            }
            Ok(resp) if resp.estado == 404 => {
                ultimo_error = "BIBLIOTECA_ARCHIVO: el archivo no está disponible en la ruta esperada del repositorio.".into();
                continue;
            }
            Ok(_) => {
                ultimo_error = "BIBLIOTECA_ARCHIVO: GitHub no pudo entregar el archivo en este momento.".into();
                break;
            }
            Err(err) => {
                ultimo_error = err;
                break;
            }
        }
    }

    if let Some(c) = cacheado {
        let contenido_seguro = fiber_rs::secretos::redactar(&c.contenido);
        return Ok(json!({
            "version": VERSION_CATALOGO,
            "id": det.id,
            "rutaRepo": c.ruta_repo,
            "nombre": c.nombre,
            "fuente": c.fuente,
            "actualizadoEn": c.actualizado_en,
            "sha256": c.sha256,
            "bytes": c.bytes,
            "contenido": contenido_seguro,
            "desdeCache": true,
            "aviso": format!("No se pudo refrescar el archivo ({ultimo_error}). Se muestra la copia guardada."),
        }));
    }

    Err(ultimo_error)
}

async fn accion_github_buscar(data: &Path, datos: Value) -> Result<Value, String> {
    let vista = datos.get("vista").and_then(Value::as_str).unwrap_or("");
    let categoria = datos.get("categoria").and_then(Value::as_str);
    let texto = datos.get("texto").and_then(Value::as_str);
    let forzar = datos.get("forzar").and_then(Value::as_bool).unwrap_or(false);
    let ahora = cache::ahora_unix();
    let hace_7_dias = fecha_utc_yyyy_mm_dd(ahora.saturating_sub(7 * 86_400));
    let q = construir_consulta_github(vista, categoria, texto, &hace_7_dias)?;

    let ruta_leer = data.to_path_buf();
    let q_leer = q.clone();
    let anterior = tauri::async_runtime::spawn_blocking(move || cache::leer_github(&ruta_leer, &q_leer))
        .await
        .ok()
        .flatten();

    if !forzar {
        if let Some(ref c) = anterior {
            if cache::es_vigente(c.actualizado_en, ahora, TTL_GITHUB_SEGS) {
                return Ok(respuesta_github_json(c, true, ""));
            }
        }
    }

    let reserva = estado()
        .github
        .lock()
        .map_err(|_| "BIBLIOTECA_FALLO: estado bloqueado".to_string())?
        .comprobar_y_reservar(ahora);
    if let Err(err) = reserva {
        if let Some(c) = anterior {
            return Ok(respuesta_github_json(&c, true, &err));
        }
        return Err(err);
    }
    let _guardia = GuardiaGithub(&estado().github);

    let url = reqwest::Url::parse_with_params(
        red::URL_GITHUB_SEARCH,
        &[("q", q.as_str()), ("sort", "stars"), ("order", "desc"), ("per_page", "30")],
    )
    .map_err(|_| "BIBLIOTECA_GITHUB: no se pudo construir la consulta".to_string())?;

    let resp = match red::descargar_url(url.as_str(), red::POLITICA_API_GITHUB).await {
        Ok(r) => r,
        Err(err) => {
            if let Some(c) = anterior {
                return Ok(respuesta_github_json(
                    &c,
                    true,
                    "No se pudo conectar con GitHub. Se muestran los últimos datos guardados.",
                ));
            }
            return Err(err);
        }
    };

    if resp.estado == 403
        || resp.estado == 429
        || resp.rate_limit_remaining.as_deref() == Some("0")
    {
        if let Ok(mut g) = estado().github.lock() {
            g.registrar_bloqueo(
                cache::ahora_unix(),
                resp.retry_after.as_deref(),
                resp.rate_limit_reset.as_deref(),
            );
        }
    }

    if !(200..300).contains(&resp.estado) {
        let mensaje = if resp.estado == 403 || resp.estado == 429 {
            "GitHub limitó las consultas. Espera al menos un minuto y vuelve a intentar."
        } else {
            "GitHub no pudo completar la consulta. Vuelve a intentar más tarde."
        };
        if let Some(c) = anterior {
            return Ok(respuesta_github_json(&c, true, mensaje));
        }
        return Err(format!("BIBLIOTECA_GITHUB: {mensaje}"));
    }

    let cuerpo = resp.cuerpo;
    let (repos, parcial) = tauri::async_runtime::spawn_blocking(move || parsear_respuesta_github(&cuerpo))
        .await
        .map_err(|_| "BIBLIOTECA_FALLO: falló el análisis de GitHub".to_string())??;

    let registro = CacheGithub {
        version: VERSION_CATALOGO,
        clave: q,
        actualizado_en: cache::ahora_unix(),
        parcial,
        repos,
    };
    let ruta_guardar = data.to_path_buf();
    let reg_guardar = registro.clone();
    let guardado = tauri::async_runtime::spawn_blocking(move || cache::guardar_github(&ruta_guardar, &reg_guardar))
        .await
        .ok()
        .and_then(Result::ok)
        .is_some();

    let aviso = if guardado {
        ""
    } else {
        "No se pudo guardar la caché local."
    };
    Ok(respuesta_github_json(&registro, false, aviso))
}

fn respuesta_github_json(c: &CacheGithub, desde_cache: bool, aviso: &str) -> Value {
    let mut avisos = Vec::new();
    if !aviso.is_empty() {
        avisos.push(aviso);
    }
    if c.parcial {
        avisos.push("GitHub devolvió resultados parciales.");
    }
    json!({
        "version": VERSION_CATALOGO,
        "fecha": c.actualizado_en.saturating_mul(1_000),
        "repos": c.repos,
        "parcial": c.parcial,
        "cache": desde_cache,
        "aviso": avisos.join(" "),
    })
}

fn validar_url_abrir_empresa(raw: &str) -> Result<String, String> {
    let limpia = validar_url_web_segura(raw)?;
    let url = reqwest::Url::parse(&limpia)
        .map_err(|_| "BIBLIOTECA_ENLACE: la dirección web de la empresa no es válida".to_string())?;
    if url.scheme() != "https" {
        return Err("BIBLIOTECA_ENLACE: solo se abren enlaces externos con HTTPS".into());
    }
    if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
        return Err("BIBLIOTECA_ENLACE: la dirección externa contiene credenciales o fragmento no permitido".into());
    }
    match url.port() {
        None | Some(443) => {}
        Some(_) => return Err("BIBLIOTECA_ENLACE: el puerto de la dirección externa no está permitido".into()),
    }
    if url.host_str().is_none() {
        return Err("BIBLIOTECA_ENLACE: falta el dominio del enlace externo".into());
    }
    Ok(url.to_string())
}

async fn accion_abrir_url_empresa(datos: Value) -> Result<Value, String> {
    let raw = datos
        .get("url")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_ENLACE: falta la dirección web a abrir")?;
    let url = validar_url_abrir_empresa(raw)?;
    crate::auth_github::abrir_navegador(url).await?;
    Ok(json!({ "version": VERSION_CATALOGO, "abierta": true }))
}

fn carpeta_datos(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    use tauri::Manager;
    let raiz = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("BIBLIOTECA_DATOS: {e}"))?;
    if crate::prueba_ui::activa() {
        return Ok(raiz.join("biblioteca"));
    }
    Ok(std::env::var_os("ORCHESTOR_DATA_DIR")
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR"))
        .map(PathBuf::from).unwrap_or(raiz).join("biblioteca"))
}

#[tauri::command]
pub async fn biblioteca(app: tauri::AppHandle, accion: String, datos: Value) -> Result<Value, String> {
    let data = carpeta_datos(&app)?;
    match accion.as_str() {
        "catalogo" | "buscar" => accion_buscar(&data, datos).await,
        "detalle" => accion_detalle(&data, datos).await,
        "archivo" => accion_archivo(&data, datos).await,
        "comparar_copia" => seguridad::comparar_copia(&data, datos).await,
        "listar_instalados" | "detectar_skills_locales" | "seleccionar_skills_locales" => {
            seguridad::inventario(data, accion, datos).await
        }
        "ranking" => rankings::accion_ranking(&data, datos).await,
        "rankings_resumen" => rankings::accion_rankings_resumen(&data, datos).await,
        "empresas" => rankings::accion_empresas(&data, datos).await,
        "empresa_detalle" => rankings::accion_empresa_detalle(&data, datos).await,
        "abrir_url_empresa" => accion_abrir_url_empresa(datos).await,
        "preparar_instalacion" => instalacion::accion_preparar_instalacion(&data, datos).await,
        "preparar_reforzado" => reforzado::accion_preparar_reforzado(&data, datos).await,
        "github_buscar" => accion_github_buscar(&data, datos).await,
        "limpiar_cache" => {
            let _refresco = estado().refresco.lock().await;
            if let Ok(mut g) = estado().catalogo.lock() {
                *g = None;
            }
            rankings::limpiar_memoria();
            tauri::async_runtime::spawn_blocking(move || fiber_rs::biblioteca::comando(&data, "limpiar_cache", datos))
                .await
                .map_err(|_| "BIBLIOTECA_FALLO: falló el módulo".to_string())?
        }
        _ => tauri::async_runtime::spawn_blocking(move || fiber_rs::biblioteca::comando(&data, &accion, datos))
            .await
            .map_err(|_| "BIBLIOTECA_FALLO: falló el módulo".to_string())?,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revalidacion_304_conserva_el_catalogo_y_renueva_su_vigencia() {
        let catalogo = parsear_catalogo(br#"{"skills":[{"name":"Rust","path":"dev/rust"}]}"#).unwrap();
        let mut mem = CatalogoEnMemoria::desde_disco(cache::CacheCatalogo {
            version: VERSION_CATALOGO, fuente: red::URL_COMPONENTS_AITMPL.into(), actualizado_en: 1,
            catalogo, validadores: cache::ValidadoresCatalogo { etag: Some("\"v1\"".into()), last_modified: None },
        }).unwrap();
        let antes = mem.clone();
        let ahora = 1 + TTL_CATALOGO_SEGS;
        assert!(!cache::es_vigente(antes.actualizado_en, ahora, TTL_CATALOGO_SEGS));
        mem.revalidar(ahora, cache::ValidadoresCatalogo::default());
        assert!(cache::es_vigente(mem.actualizado_en, ahora, TTL_CATALOGO_SEGS));
        assert!(Arc::ptr_eq(&mem.catalogo, &antes.catalogo));
        assert_eq!(mem.huella, antes.huella);
        assert_eq!(mem.validadores.etag, antes.validadores.etag);
    }


    #[test]
    fn fecha_utc_convierte_fechas_conocidas() {
        assert_eq!(fecha_utc_yyyy_mm_dd(0), "1970-01-01");
        assert_eq!(fecha_utc_yyyy_mm_dd(1_795_910_400), "2026-11-29");
        assert_eq!(fecha_utc_yyyy_mm_dd(1_795_910_400 - 7 * 86_400), "2026-11-22");
    }

    #[test]
    fn presupuesto_github_respeta_limites_y_bloqueos() {
        let mut p = PresupuestoGithub::default();
        let mut t = 10_000u64;
        for _ in 0..10 {
            p.comprobar_y_reservar(t).unwrap();
            p.activa = false;
        }
        assert!(p.comprobar_y_reservar(t).unwrap_err().starts_with("BIBLIOTECA_LIMITE:"));
        t += 61;
        p.comprobar_y_reservar(t).unwrap();
        assert!(p.comprobar_y_reservar(t).unwrap_err().starts_with("BIBLIOTECA_OCUPADO:"));
        p.activa = false;
        p.registrar_bloqueo(t, Some("120"), None);
        assert!(p.comprobar_y_reservar(t + 60).unwrap_err().starts_with("BIBLIOTECA_LIMITE:"));
        p.comprobar_y_reservar(t + 121).unwrap();
    }

    #[test]
    fn comando_estado_agentes_sin_instalados_es_inactivo_y_honesto() {
        let dir = std::env::temp_dir().join(format!("quimera-tauri-l4-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let res = fiber_rs::biblioteca::comando(
            &dir,
            "estado_agentes",
            serde_json::json!({ "proyectoId": "proy-vacio" }),
        )
        .unwrap();
        assert_eq!(res["activo"], false);
        assert_eq!(res["pendientePruebaReal"], true);
        assert_eq!(res["agentesSoportados"].as_array().unwrap().len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn validar_url_abrir_empresa_bloquea_esquemas_puertos_y_locales() {
        assert_eq!(
            validar_url_abrir_empresa("https://anthropic.com").unwrap(),
            "https://anthropic.com/"
        );
        assert_eq!(
            validar_url_abrir_empresa("https://github.com/anthropics").unwrap(),
            "https://github.com/anthropics"
        );
        assert!(validar_url_abrir_empresa("http://anthropic.com").is_err());
        assert!(validar_url_abrir_empresa("https://127.0.0.1").is_err());
        assert!(validar_url_abrir_empresa("https://localhost/admin").is_err());
        assert!(validar_url_abrir_empresa("https://anthropic.com:8443/x").is_err());
        assert!(validar_url_abrir_empresa("https://user:pass@anthropic.com").is_err());
        assert!(validar_url_abrir_empresa("javascript:alert(1)").is_err());
    }
}
