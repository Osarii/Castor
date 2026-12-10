use crate::browser_lifecycle::ManagedBrowser;
use fiber_rs::{
    cierre_proyecto::{
        self as cierre, EstadoCierre, ProyectoCierre,
        recorrido::{self, Accion, EvidenciaPaso, Paso, ResultadoPaso},
    },
    objetivos_store::JsonObjetivosStore,
    planificacion_fases::codificar_ruta_url,
};
use quimera_design_mode::{browser::Browser, static_server::StaticServer, store::Store};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;
use uuid::Uuid;

struct VistaActiva {
    cancelar: Weak<AtomicBool>,
    origen: String,
}

static VISTAS: Mutex<BTreeMap<String, VistaActiva>> = Mutex::new(BTreeMap::new());

pub(crate) fn cerrar_vistas() -> bool {
    let mut vistas = VISTAS.lock().unwrap_or_else(|e| e.into_inner());
    vistas.retain(|_, vista| {
        vista.cancelar.upgrade().is_some_and(|c| {
            c.store(true, Ordering::Relaxed);
            true
        })
    });
    vistas.is_empty()
}

fn directorio_diseno(data: &Path) -> PathBuf {
    data.parent()
        .map(|p| p.join("design-mode"))
        .unwrap_or_else(|| data.join("design-mode"))
}

fn imagen(data: &Path, id: &str) -> Result<PathBuf, String> {
    let id = Uuid::parse_str(id).map_err(|_| "Identificador de captura inválido.")?;
    Ok(data.join("cierre-capturas").join(format!("{id}.png")))
}

fn url(origen: &str, ruta: &str) -> String {
    format!("{origen}{}", codificar_ruta_url(ruta))
}

fn vista_local(origen: &str, url: &str) -> bool {
    url.strip_prefix(origen)
        .is_some_and(|ruta| ruta.starts_with('/'))
}

fn guardada(data: &Path, base64: &str) -> Result<String, String> {
    use base64::{Engine, engine::general_purpose::STANDARD};
    let id = Uuid::new_v4().to_string();
    let ruta = imagen(data, &id)?;
    let bytes = STANDARD.decode(base64).map_err(|e| e.to_string())?;
    let carpeta = ruta.parent().ok_or("Falta la carpeta de capturas.")?;
    fiber_rs::datos_locales::crear_directorio(carpeta).map_err(|e| e.to_string())?;
    fiber_rs::datos_locales::opciones_archivo()
        .write(true)
        .create_new(true)
        .open(ruta)
        .and_then(|mut f| f.write_all(&bytes))
        .map_err(|e| e.to_string())?;
    Ok(id)
}

fn visible(
    browser: &mut Browser,
    selector: &str,
) -> Result<quimera_design_mode::inspection::Element, String> {
    let elemento = browser.select(json!({ "selector": selector }))?;
    if elemento.rect.width <= 0.0
        || elemento.rect.height <= 0.0
        || elemento
            .computed
            .get("visibility")
            .is_some_and(|v| v != "visible")
    {
        return Err(format!("El control {selector} no está visible."));
    }
    Ok(elemento)
}

fn etiqueta(selector: &str, campo: &str) -> String {
    let anidada = format!(r#"label:not([for]):has(:is({selector}){campo})"#);
    if let Some(id) = selector.strip_prefix('#').filter(|s| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    }) {
        return format!(r#"{anidada}, :root:has([id="{id}"]{campo}) label[for="{id}"]"#);
    }
    anidada
}

fn control_web(
    browser: &mut Browser,
    selector: &str,
    accion: Accion,
) -> Result<quimera_design_mode::inspection::Element, String> {
    let opcion = r#":is(input[type=radio],input[type=checkbox]):not(:disabled,[hidden])"#;
    let seguro = match accion {
        Accion::Escribir => etiqueta(selector,
            r#":is(input:not([type]),input[type="text"],input[type="search"],textarea):not(:disabled,[readonly],[hidden])"#),
        Accion::Seleccionar => format!(":is({selector}):is(select):not(:disabled,[multiple])"),
        _ => format!(
            r##":is({selector}):is(summary,[role="tab"]:not(a,button),
            button:not([type="reset"],:disabled,[formaction],[form],
                form[action]:not([action=""],[action^="/"]:not([action^="//"])) *),
            a:is([href^="/"]:not([href^="//"]),[href^="#"]):not([download],[target]:not([target="_self"])),
            label:has({opcion})), {}"##, etiqueta(selector, opcion)
        ),
    };
    let mut elemento = visible(browser, &seguro).map_err(|e| format!("No se pudo usar el control {selector}: {e}"))?;
    for _ in 0..5 {
        let alto = browser.capture()?.height;
        if elemento.rect.y >= 0.0 && elemento.rect.y + elemento.rect.height * 0.5 < alto {
            break;
        }
        browser.input("scroll", json!({"delta": elemento.rect.y - alto / 3.0}))?;
        std::thread::sleep(Duration::from_millis(90));
        elemento = visible(browser, &seguro)?;
    }
    Ok(elemento)
}

fn ejecutar_web(
    data: &Path,
    proyecto_id: &str,
    browser: &mut Browser,
    origen: &str,
    paso: &Paso,
    pagina: &mut String,
    final_del_flujo: bool,
    cancelar: &AtomicBool,
) -> Result<EvidenciaPaso, String> {
    let destino = url(origen, &paso.ruta);
    if paso.accion == Accion::Navegar || pagina.is_empty() {
        crate::evidencia_fase::comprobar_vista(&destino)?;
        let inicial = browser.navigate(&destino)?;
        if !vista_local(origen, &inicial.url) {
            return Err(format!(
                "La ruta redirigió fuera de la vista previa: {}.",
                inicial.url
            ));
        }
        *pagina = inicial.url;
    }
    if let Some(selector) = &paso.selector {
        if pagina.split(['?', '#']).next() != Some(destino.as_str()) {
            return Err(format!("El control {selector} se esperaba en {destino} y la página está en {pagina}."));
        }
        if final_del_flujo && paso.esperado.as_ref().is_some_and(|s| visible(browser, s).is_ok()) {
            return Err("El selector del resultado final ya estaba visible antes de la acción.".into());
        }
        let elemento = control_web(browser, selector, paso.accion)?;
        let punto = [(0.5, 0.5), (0.15, 0.2), (0.15, 0.5)]
            .into_iter()
            .find_map(|(fx, fy)| {
                let x = elemento.rect.x + elemento.rect.width * fx;
                let y = elemento.rect.y + elemento.rect.height * fy;
                let destino = browser.inspect(json!({ "x": x, "y": y })).ok()?;
                (destino["element"]["selector"] == elemento.selector
                    || destino["element"]["details"]["parent"]["selector"] == elemento.selector)
                    .then(|| json!({ "x": x, "y": y }))
            })
            .ok_or_else(|| {
                format!("El punto de interacción no corresponde al control {selector}.")
            })?;
        let clic = browser.input("click", punto)?;
        if paso.accion == Accion::Seleccionar {
            seleccionar_opcion(browser, selector, paso.texto.as_deref().unwrap_or_default())?;
        }
        if let Some(texto) = paso.texto.as_ref().filter(|_| paso.accion == Accion::Escribir) {
            if clic.url != *pagina {
                return Err(format!(
                    "El control cambió la ruta a {} antes de escribir.",
                    clic.url
                ));
            }
            browser.input("text", json!({ "text": texto }))?;
        }
    }
    if let Some(selector) = &paso.esperado {
        let limite = std::time::Instant::now() + Duration::from_secs(10);
        loop {
            if cancelar.load(Ordering::Relaxed) { return Err("CANCELLED".into()); }
            error_visible(browser)?;
            match visible(browser, selector) {
                Ok(_) => break,
                Err(e) if std::time::Instant::now() >= limite => {
                    return Err(format!("No se encontró el resultado esperado: {e}"));
                }
                Err(_) => std::thread::sleep(Duration::from_millis(100)),
            }
        }
    }
    error_visible(browser)?;
    let mut captura = browser.capture()?;
    *pagina = captura.url.clone();
    if !vista_local(origen, pagina) {
        return Err(format!(
            "El paso terminó fuera de la vista previa: {pagina}."
        ));
    }
    let base64 = captura
        .screenshot
        .clone()
        .ok_or("El navegador no devolvió una captura.")?;
    captura.url = paso.ruta.clone();
    let id = guardar_en_galeria_diseno(data, proyecto_id, captura, paso)
        .or_else(|_| guardada(data, &base64))?;
    Ok(EvidenciaPaso::Captura(id))
}

fn error_visible(browser: &mut Browser) -> Result<(), String> {
    for selector in ["vite-error-overlay", "[data-quimera-error]", "[role=alert]:not([data-estado=exito])"] {
        if let Ok(elemento) = visible(browser, selector) {
            let texto = elemento.text.trim();
            if !selector.starts_with("[role=alert]") || indicio_error(texto) {
                return Err(format!("Error visible en la aplicación ({selector}). {texto}"));
            }
        }
    }
    if let Ok(body) = visible(browser, "body") {
        let texto = body.text.to_lowercase();
        for error in ["no se pudo completar la solicitud", "internal server error", "application error", "failed to fetch"] {
            if texto.contains(error) { return Err(format!("Error visible en la aplicación: {error}.")); }
        }
    }
    Ok(())
}

pub(super) fn indicio_error(texto: &str) -> bool {
    let texto = texto.to_lowercase();
    ["error", "falló", "no se pudo", "no responde", "no disponible", "failed", "unavailable"]
        .iter().any(|señal| texto.contains(señal))
}

fn seleccionar_opcion(browser: &mut Browser, selector: &str, valor: &str) -> Result<(), String> {
    let valor = serde_json::to_string(valor).map_err(|e| e.to_string())?;
    let opcion = format!(":is({selector}) option[value={valor}]:enabled:not([hidden])");
    if browser.select(json!({"selector": opcion})).is_err() {
        return Err(format!("No se encontró la opción {valor} en {selector}."));
    }
    let elegida = format!("{opcion}:checked");
    browser.input("key", json!({"key":"Escape"}))?;
    let cantidad = (1..=30).take_while(|i| {
        let s = format!(":is({selector}) option:nth-child({i} of option), :is({selector}) optgroup option:nth-child({i})");
        browser.select(json!({"selector": s})).is_ok()
    }).count().max(1);
    for direccion in ["ArrowUp", "ArrowDown"] {
        for _ in 0..cantidad {
            if browser.select(json!({"selector": elegida})).is_ok() { return Ok(()); }
            browser.input("key", json!({"key":direccion}))?;
        }
    }
    if browser.select(json!({"selector": elegida})).is_ok() { return Ok(()); }
    Err(format!("No se pudo seleccionar {valor} en {selector}."))
}

fn guardar_en_galeria_diseno(
    data: &Path,
    proyecto_id: &str,
    captura: quimera_design_mode::inspection::Snapshot,
    paso: &Paso,
) -> Result<String, String> {
    let diseno = directorio_diseno(data);
    fiber_rs::datos_locales::crear_directorio(&diseno).map_err(|e| e.to_string())?;
    let store = Store::open(&diseno.join("annotations.sqlite"))?;
    let comentario = format!("Recorrido · {} ({})", paso.titulo, paso.ruta);
    Ok(store.save_capture(proyecto_id, captura, vec![], comentario)?.id)
}

fn leer_captura_galeria(data: &Path, proyecto_id: &str, id: &str) -> Option<String> {
    let sqlite = directorio_diseno(data).join("annotations.sqlite");
    if !sqlite.is_file() {
        return None;
    }
    let store = Store::open(&sqlite).ok()?;
    let captura = store
        .captures(proyecto_id)
        .ok()?
        .into_iter()
        .find(|c| c.id == id)?;
    let imagen = captura.original.screenshot?;
    Some(if imagen.starts_with("data:") {
        imagen
    } else {
        format!("data:image/png;base64,{imagen}")
    })
}

fn con_web<T>(
    repo: &Path,
    proyecto: &ProyectoCierre,
    cancelar: &AtomicBool,
    duracion: u64,
    usar: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    con_web_y_api(repo, proyecto, cancelar, duracion, |web, _| usar(web))
}

fn con_estatica<T>(repo: &Path, raiz: &Path, usar: impl FnOnce(&str) -> Result<T, String>) -> Result<T, String> {
    if raiz != repo {
        let marca = raiz.join(".git");
        fs::create_dir(marca).map_err(|e| e.to_string())?;
    }
    let servidor = StaticServer::start(raiz)
        .map_err(|e| format!("{} {e}", fiber_rs::arranque_proyecto::PREFIJO_ENTORNO))?;
    usar(&servidor.url)
}

fn con_web_y_api<T>(
    repo: &Path,
    _proyecto: &ProyectoCierre,
    cancelar: &AtomicBool,
    duracion: u64,
    usar: impl FnOnce(&str, Option<&str>) -> Result<T, String>,
) -> Result<T, String> {
    use fiber_rs::arranque_proyecto as arranque;
    arranque::comprobar_requisitos(repo)?;
    let html = arranque::raiz_estatica(repo);
    if arranque::requiere_arranque(repo) {
        arranque::con_app(repo, cancelar, duracion, |origen, api| {
            if api == Some(origen) {
                if let Some(raiz) = html {
                    return con_estatica(repo, &raiz, |web| usar(web, api));
                }
            }
            usar(origen, api)
        })
    } else {
        let raiz = html.ok_or("No se encontró index.html ni un comando para levantar la aplicación.")?;
        con_estatica(repo, &raiz, |web| usar(web, None))
    }
}

fn comprobar_readme(repo: &Path) -> Result<(), String> {
    let ruta = fiber_rs::scope_audit::ruta_segura(repo, "README.md")?;
    let texto = fs::read_to_string(ruta)
        .map_err(|_| "Falta README.md con los pasos de preparación y el comando real de arranque.")?;
    if texto.lines().any(|linea| {
        let l = linea.trim().trim_matches('`');
        ["bun ", "bunx ", "python3 ", "python ", "uvicorn ", "uv run ", "bash ",
         "sh ", "./", "open ", "cargo run", "go run", "deno task", "docker compose", "make "]
            .iter().any(|prefijo| l.starts_with(prefijo) || linea.contains(&format!("`{prefijo}")))
    }) { return Ok(()); }
    Err("README.md no documenta un comando de arranque local. Incluye el comando comprobado y los requisitos reales.".into())
}

pub(super) fn tomar_recorrido(
    data: &Path,
    proyecto: &ProyectoCierre,
    pasos: &[Paso],
    cancelar: &AtomicBool,
    progreso: &mut dyn FnMut(usize) -> Result<(), String>,
) -> Result<Vec<ResultadoPaso>, String> {
    if proyecto.api && !proyecto.web && proyecto.endpoints.is_empty() {
        return Err("El proyecto declara un backend que no tiene una ruta de lectura para el humo. Agrega una ruta local de lectura en endpoints de quimera.arranque.json.".into());
    }
    if pasos.is_empty() { return Ok(vec![]); }
    cierre::copia(proyecto, |repo| {
        if proyecto.web {
            return con_web_y_api(repo, proyecto, cancelar, 240_000, |origen, api| {
                let perfiles = data.join("cierre-navegador");
                let mut browser = ManagedBrowser::launch(&perfiles).map_err(|error| {
                    format!("{} No se pudo abrir el navegador de Diseño. {error}", fiber_rs::arranque_proyecto::PREFIJO_ENTORNO)
                })?;
                let mut pagina = String::new();
                let resultados = recorrido::ejecutar(pasos, progreso, |i, paso| {
                    if cancelar.load(Ordering::Relaxed) { return Err("CANCELLED".into()); }
                    ejecutar_web(data, proyecto.proyecto_id(), browser.get(true), origen, paso, &mut pagina, i + 1 == pasos.len(), cancelar)
                })?;
                if resultados.iter().all(|p| p.estado == recorrido::EstadoPaso::Funciono) {
                    for ruta in &proyecto.endpoints {
                        crate::evidencia_fase::comprobar_endpoint(&url(api.unwrap_or(origen), ruta))
                            .map_err(|error| format!("GET {ruta} falló durante el recorrido. {error}"))?;
                    }
                    comprobar_readme(repo)?;
                }
                Ok(resultados)
            });
        }
        let aislamiento = fiber_rs::isolation::aislamiento_nativo();
        let mut ejecutar = |origen: Option<&str>| {
            recorrido::ejecutar(pasos, progreso, |_, paso| match paso.accion {
                Accion::Get => recorrido::consultar(origen.ok_or("Falta el servidor de la API.")?, paso),
                _ => recorrido::cli(repo, paso, &*aislamiento, cancelar),
            })
        };
        if pasos.iter().any(|p| p.accion == Accion::Get) {
            return fiber_rs::arranque_proyecto::con_app(repo, cancelar, 90_000, |origen, api| ejecutar(Some(api.unwrap_or(origen))));
        }
        ejecutar(None)
    })
}

fn iniciar_vista_web(proyecto: ProyectoCierre, ruta: String) -> Result<String, String> {
    let existente = {
        let mut vistas = VISTAS.lock().unwrap_or_else(|e| e.into_inner());
        vistas.retain(|_, v| v.cancelar.strong_count() > 0);
        vistas
            .get(&proyecto.id)
            .filter(|v| v.cancelar.strong_count() > 0)
            .map(|v| v.origen.clone())
    };
    if let Some(origen) = existente {
        let destino = url(&origen, &ruta);
        if crate::evidencia_fase::comprobar_vista(&destino).is_ok() {
            return Ok(destino);
        }
    }
    let (enviar, recibir) = std::sync::mpsc::sync_channel(1);
    let cancelar = Arc::new(AtomicBool::new(false));
    let id_proyecto = proyecto.id.clone();
    std::thread::Builder::new()
        .name("quimera-web-terminada".into())
        .spawn(move || {
            let resultado = cierre::copia(&proyecto, |repo| {
                let abrir = |origen: &str| {
                    if cancelar.load(Ordering::Relaxed) {
                        return Err("Se canceló la apertura de la vista previa.".into());
                    }
                    let destino = url(origen, &ruta);
                    crate::evidencia_fase::comprobar_vista(&destino)?;
                    {
                        let mut vistas = VISTAS.lock().unwrap_or_else(|e| e.into_inner());
                        vistas.retain(|_, v| v.cancelar.strong_count() > 0);
                        if let Some(anterior) = vistas
                            .insert(
                                id_proyecto.clone(),
                                VistaActiva {
                                    cancelar: Arc::downgrade(&cancelar),
                                    origen: origen.to_owned(),
                                },
                            )
                            .and_then(|v| v.cancelar.upgrade())
                        {
                            anterior.store(true, Ordering::Relaxed);
                        }
                    }
                    let _ = enviar.send(Ok(destino));
                    let fin = Instant::now() + Duration::from_secs(15 * 60);
                    while !cancelar.load(Ordering::Relaxed) && Instant::now() < fin {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    Ok(())
                };
                con_web(repo, &proyecto, &cancelar, 15 * 60 * 1000 + 10_000, abrir)
            });
            if let Err(error) = resultado {
                let _ = enviar.send(Err(fiber_rs::secretos::redactar(&error)));
            }
        })
        .map_err(|e| e.to_string())?;
    recibir
        .recv()
        .map_err(|_| "El servidor de la vista previa se detuvo.".to_owned())?
}

fn ruta_web(c: &cierre::CierreProyecto, paso: Option<usize>) -> String {
    paso.and_then(|i| c.pasos.get(i))
        .map(|p| p.ruta.as_str())
        .filter(|r| fiber_rs::planificacion_fases::ruta_local(r))
        .or_else(|| {
            c.pasos
                .iter()
                .find(|p| p.captura.is_some())
                .map(|p| p.ruta.as_str())
        })
        .unwrap_or("/")
        .to_owned()
}

#[tauri::command]
pub async fn proyecto_cierre(
    app: tauri::AppHandle,
    id: String,
    accion: String,
    paso: Option<usize>,
) -> Result<Value, String> {
    if crate::prueba_ui::activa() && accion == "rehacer" {
        return Err("El cierre de objetivos está en modo de consulta durante la prueba de interfaz".into());
    }
    let data = crate::rutas_datos::directorio_datos_o_temporal(&app);
    tauri::async_runtime::spawn_blocking(move || {
        if accion == "rehacer" {
            let _turno = crate::objetivos::CERROJO
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let o = JsonObjetivosStore::obtener_solo_lectura(&data, &id)?;
            cierre::rehacer(&data, &o)?;
            crate::objetivos::despacho::despertar(data, id)?;
            return Ok(Value::Null);
        }
        let c = cierre::leer(&data, &id)?;
        if accion == "estado" {
            let Some(c) = c else {
                return Ok(Value::Null);
            };
            return Ok(json!({
                "estado": c.estado, "error": c.error, "paso": c.paso, "total": c.total,
                "espera": c.espera.as_ref().map(fiber_rs::cuota_espera::mensaje_espera),
                "resumen": (c.estado == EstadoCierre::Terminado).then_some(c.resumen).flatten(),
                "pasos": c.pasos, "web": c.web, "terminado_en": c.terminado_en, "humo_superado": c.humo_superado,
            }));
        }
        let c = c
            .filter(|c| c.estado == EstadoCierre::Terminado)
            .ok_or("El cierre todavía no está disponible.")?;
        match accion.as_str() {
            "captura" => {
                use base64::{Engine, engine::general_purpose::STANDARD};
                let cap_id = paso
                    .and_then(|i| c.pasos.get(i))
                    .and_then(|p| p.captura.as_deref())
                    .ok_or("Este paso no tiene captura.")?;
                if let Ok(o) = JsonObjetivosStore::obtener_solo_lectura(&data, &id) {
                    if let Ok(p) = ProyectoCierre::nuevo(&o, c.commit.as_deref()) {
                        if let Some(uri) = leer_captura_galeria(&data, p.proyecto_id(), cap_id) {
                            return Ok(json!(uri));
                        }
                    }
                }
                if let Some(uri) = leer_captura_galeria(&data, &id, cap_id) {
                    return Ok(json!(uri));
                }
                let bytes = fs::read(imagen(&data, cap_id)?).map_err(|e| e.to_string())?;
                Ok(json!(format!(
                    "data:image/png;base64,{}",
                    STANDARD.encode(bytes)
                )))
            }
            "guardar" => {
                if let Some(archivo) = app
                    .dialog()
                    .file()
                    .set_file_name("RESUMEN-QUIMERA.md")
                    .add_filter("Markdown", &["md"])
                    .blocking_save_file()
                {
                    let ruta = archivo.into_path().map_err(|e| e.to_string())?;
                    c.exportar(&ruta)?;
                }
                Ok(Value::Null)
            }
            "preparar_web" if c.web => {
                let o = JsonObjetivosStore::obtener_solo_lectura(&data, &id)?;
                let p = ProyectoCierre::nuevo(&o, c.commit.as_deref())?;
                let destino = iniciar_vista_web(p, ruta_web(&c, paso))?;
                Ok(json!(destino))
            }
            "abrir_web" if c.web => {
                let o = JsonObjetivosStore::obtener_solo_lectura(&data, &id)?;
                let p = ProyectoCierre::nuevo(&o, c.commit.as_deref())?;
                let destino = iniciar_vista_web(p, ruta_web(&c, paso))?;
                app.opener()
                    .open_url(destino, None::<&str>)
                    .map_err(|e| e.to_string())?;
                Ok(Value::Null)
            }
            _ => Err("Acción de cierre desconocida.".into()),
        }
    })
    .await
    .map_err(|e| format!("Falló el trabajador del cierre: {e}"))?
}
