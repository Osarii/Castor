//! La página del proyecto en el navegador propio de Quimera: una vista hija nativa, sin capturas
//! ni procesos externos. Las fotos se toman solo cuando alguien las pide (dibujar, guardar, comparar).
use quimera_design_mode::{browser::{MASK, NavigationControl, UNMASK, validate_url}, inspection::{Element, Rect, Snapshot}};
use serde_json::{Value, json};
use std::{
    sync::{Arc, Mutex, atomic::{AtomicU64, Ordering}, mpsc},
    time::{Duration, Instant},
};
use tauri::{
    LogicalPosition, LogicalSize, Manager, Url, Webview, WebviewUrl,
    webview::{NewWindowResponse, PageLoadEvent, PermissionResponse, WebviewBuilder},
};

const META: &str = "({url:location.href,title:document.title,width:innerWidth,height:innerHeight,scroll_x:scrollX,scroll_y:scrollY})";
const PREFIJO: &str = "diseno-";
const MAX_PESTANAS: usize = 5;

/// Dónde va la vista. Vive aparte del motor para poder ocultarla aunque una página esté cargando.
#[derive(Default)]
struct Lugar {
    vista: Option<Webview>,
    area: Option<(f64, f64, f64, f64, f64)>,
    mostrada: bool,
}
#[derive(Clone, Default)]
pub(super) struct Marco(Arc<Mutex<Lugar>>);

impl Marco {
    pub(super) fn colocar(&self, data: &Value) -> Result<(), String> {
        let area = if data["visible"] == true { Some(area(data)?) } else { None };
        let mut lugar = self.0.lock().map_err(|e| e.to_string())?;
        lugar.area = area;
        lugar.aplicar()
    }
    fn usar(&self, vista: Option<Webview>) -> Result<(), String> {
        let mut lugar = self.0.lock().map_err(|e| e.to_string())?;
        if let Some(anterior) = lugar.vista.take() {
            let _ = anterior.hide();
        }
        lugar.vista = vista;
        lugar.mostrada = false;
        lugar.aplicar()
    }
}
impl Lugar {
    fn aplicar(&mut self) -> Result<(), String> {
        let Some(vista) = &self.vista else { return Ok(()) };
        if let Some((x, y, ancho, alto, zoom)) = self.area {
            vista.set_bounds(tauri::Rect {
                position: LogicalPosition::new(x, y).into(),
                size: LogicalSize::new(ancho, alto).into(),
            }).map_err(|e| e.to_string())?;
            vista.set_zoom(zoom).map_err(|e| e.to_string())?;
            if !self.mostrada {
                vista.show().map_err(|e| e.to_string())?;
                self.mostrada = true;
            }
        } else if self.mostrada {
            vista.hide().map_err(|e| e.to_string())?;
            self.mostrada = false;
        }
        Ok(())
    }
}

fn area(data: &Value) -> Result<(f64, f64, f64, f64, f64), String> {
    let n = |clave: &str, min: f64| data[clave].as_f64().filter(|n| n.is_finite() && *n >= min && *n <= 20000.)
        .ok_or_else(|| "Tamaño de vista inválido".to_string());
    let zoom = data["zoom"].as_f64().unwrap_or(1.);
    if !(0.1..=4.).contains(&zoom) {
        return Err("Tamaño de vista inválido".into());
    }
    Ok((n("x", 0.)?, n("y", 0.)?, n("width", 1.)?, n("height", 1.)?, zoom))
}

struct Pestana {
    web: Webview,
    cargas: Arc<AtomicU64>,
    titulo: String,
}
pub(super) struct VistaNativa {
    ventana: tauri::Window,
    marco: Marco,
    pestanas: Vec<Pestana>,
    activa: usize,
    firma: Value,
    pub(super) navegacion: Arc<NavigationControl>,
}

impl VistaNativa {
    pub(super) fn nueva(ventana: tauri::Window, marco: Marco) -> Self {
        Self { ventana, marco, pestanas: vec![], activa: 0, firma: Value::Null, navegacion: Arc::default() }
    }
    fn actual(&self) -> Result<&Pestana, String> {
        self.pestanas.get(self.activa).ok_or_else(|| "Abre primero una página".into())
    }
    fn crear(&mut self, url: Url) -> Result<(), String> {
        let app = self.ventana.app_handle().clone();
        let label = format!("{PREFIJO}{}", uuid::Uuid::new_v4());
        let cargas = Arc::new(AtomicU64::new(0));
        let (terminadas, abridor) = (cargas.clone(), label.clone());
        // La página no recibe permisos de Quimera: las capacidades son solo de la vista «main».
        let vista = WebviewBuilder::new(&label, WebviewUrl::External("about:blank".parse().map_err(|_| "URL inválida")?))
            .incognito(true)
            .disable_drag_drop_handler()
            .on_navigation(|url| url.as_str() == "about:blank" || url.as_str() == "about:srcdoc" || validate_url(url.as_str()).is_ok())
            .on_new_window(move |url, _| {
                if validate_url(url.as_str()).is_ok() && let Some(vista) = app.get_webview(&abridor) {
                    let _ = vista.navigate(url);
                }
                NewWindowResponse::Deny
            })
            .on_download(|_, _| false)
            .on_permission_request(|_, _| PermissionResponse::Deny)
            .on_page_load(move |_, carga| {
                if matches!(carga.event(), PageLoadEvent::Finished) && carga.url().scheme() != "about" {
                    terminadas.fetch_add(1, Ordering::SeqCst);
                }
            });
        // add_child espera al hilo de interfaz: aquí siempre se llega desde un hilo de trabajo.
        let web = self.ventana.add_child(vista, LogicalPosition::new(-10000., -10000.), LogicalSize::new(1000., 700.))
            .map_err(|e| e.to_string())?;
        let _ = web.hide();
        redondear(&web);
        responder_avisos(&web);
        quitar_scripts(&web)?;
        web.navigate(url).map_err(|e| e.to_string())?;
        self.pestanas.push(Pestana { web: web.clone(), cargas, titulo: String::new() });
        self.activa = self.pestanas.len() - 1;
        self.marco.usar(Some(web))
    }
    /// Evalúa y espera el valor. La página puede no responder: nunca se espera para siempre.
    fn evaluar(&self, expresion: &str) -> Result<Value, String> {
        let (envio, recibo) = mpsc::channel();
        let codigo = format!("(()=>{{try{{const v=({expresion});return JSON.stringify({{v:v===undefined?null:v}})}}catch(e){{return JSON.stringify({{e:String(e)}})}}}})()");
        self.actual()?.web.eval_with_callback(codigo, move |texto| { let _ = envio.send(texto); }).map_err(|e| e.to_string())?;
        let texto = recibo.recv_timeout(Duration::from_secs(5)).map_err(|_| "La página no respondió")?;
        let mut valor: Value = serde_json::from_str(&texto).unwrap_or(Value::Null);
        if let Some(interno) = valor.as_str() {
            valor = serde_json::from_str(interno).map_err(|e| e.to_string())?;
        }
        if !valor["e"].is_null() {
            return Err("La inspección no pudo completarse en la página actual".into());
        }
        Ok(valor["v"].take())
    }
    fn esperar(&self, listo: impl Fn(&Self) -> bool) -> Result<(), String> {
        let limite = Instant::now() + Duration::from_secs(10);
        while !listo(self) {
            if self.navegacion.is_cancelled() {
                let _ = self.evaluar("window.stop()");
                return Err("Navegación cancelada".into());
            }
            if Instant::now() > limite {
                return Err("Tiempo agotado al cargar la página".into());
            }
            std::thread::sleep(Duration::from_millis(25));
        }
        Ok(())
    }
    fn navegando(&mut self, tarea: impl FnOnce(&mut Self) -> Result<Snapshot, String>) -> Result<Snapshot, String> {
        self.navegacion.begin();
        let resultado = tarea(self);
        self.navegacion.end();
        resultado
    }
    pub(super) fn navigate(&mut self, url: &str) -> Result<Snapshot, String> {
        let destino = validate_url(url)?;
        responde(&destino)?;
        self.navegando(|v| {
            let antes = v.pestanas.get(v.activa).map_or(0, |p| p.cargas.load(Ordering::SeqCst));
            if v.pestanas.is_empty() {
                v.crear(destino)?;
            } else {
                // Volver a la misma dirección también recarga: así se ve el archivo recién escrito.
                let web = &v.pestanas[v.activa].web;
                if web.url().is_ok_and(|u| u == destino) { web.reload() } else { web.navigate(destino) }.map_err(|e| e.to_string())?;
            }
            v.esperar(|v| v.pestanas[v.activa].cargas.load(Ordering::SeqCst) > antes)?;
            v.vista()
        })
    }
    pub(super) fn go(&mut self, pasos: i64) -> Result<Snapshot, String> {
        self.navegando(|v| {
            let antes = v.evaluar("location.href")?;
            v.evaluar(&format!("history.go({pasos})"))?;
            let limite = Instant::now() + Duration::from_millis(1500);
            while Instant::now() < limite {
                std::thread::sleep(Duration::from_millis(40));
                if v.evaluar("document.readyState==='complete'?location.href:null").is_ok_and(|u| !u.is_null() && u != antes) {
                    return v.vista();
                }
            }
            Err("No hay más historial".into())
        })
    }
    /// Datos de la página abierta, sin foto: la persona ya la está viendo.
    pub(super) fn vista(&mut self) -> Result<Snapshot, String> {
        let meta = self.evaluar(META)?;
        self.firma = meta.clone();
        let url = meta["url"].as_str().ok_or("Página todavía no disponible")?;
        validate_url(url)?;
        if let Some(p) = self.pestanas.get_mut(self.activa) {
            p.titulo = meta["title"].as_str().unwrap_or("").chars().take(80).collect();
        }
        let n = |clave: &str| meta[clave].as_f64().unwrap_or(0.) as f32;
        Ok(Snapshot {
            session_id: String::new(),
            url: url.into(),
            title: meta["title"].as_str().unwrap_or("").chars().take(300).collect(),
            width: n("width"), height: n("height"), scroll_x: n("scroll_x"), scroll_y: n("scroll_y"),
            elements: vec![], paint: vec![],
            capabilities: ["nativa", "javascript", "computed-css", "png-capture"].map(String::from).into(),
            screenshot: None, region: None,
        })
    }
    pub(super) fn poll(&mut self) -> Result<Option<Snapshot>, String> {
        if self.pestanas.is_empty() { return Ok(None); }
        // Con un aviso abierto la página no contesta: no es un error, se vuelve a preguntar.
        let Ok(meta) = self.evaluar(META) else { return Ok(None) };
        if meta == self.firma { return Ok(None); }
        self.vista().map(Some)
    }
    /// Igual que `vista`, con foto. Los campos privados se ocultan solo mientras se toma.
    pub(super) fn foto(&mut self) -> Result<Snapshot, String> {
        use base64::Engine;
        let mut snap = self.vista()?;
        self.evaluar(&format!("(()=>{{window.__quimeraEditor?.ocultar(true);return {MASK}}})()"))?;
        let png = imagen(&self.actual()?.web, false);
        let restaurada = self.evaluar(&format!("(()=>{{window.__quimeraEditor?.ocultar(false);return {UNMASK}}})()"));
        snap.screenshot = Some(base64::engine::general_purpose::STANDARD.encode(png?));
        restaurada?;
        Ok(snap)
    }
    /// Imagen ligera para dejar en lugar de la vista mientras un menú la tapa. No sale de la pantalla.
    pub(super) fn quieta(&self) -> Result<Value, String> {
        use base64::Engine;
        Ok(json!({"image": base64::engine::general_purpose::STANDARD.encode(imagen(&self.actual()?.web, true)?)}))
    }
    pub(super) fn inspect(&self, punto: &Value) -> Result<Value, String> {
        if punto.to_string().len() > 4000 { return Err("Selector demasiado largo".into()); }
        let valor = self.evaluar(&format!("({})({punto})", quimera_design_mode::browser::INSPECT.trim().trim_end_matches(';')))?;
        if valor.is_null() { return Err("No se puede inspeccionar este elemento o contiene campos privados".into()); }
        Ok(valor)
    }
    pub(super) fn preview_edit(&mut self, cambio: &Value) -> Result<(Value, Snapshot), String> {
        if cambio.to_string().len() > 20_000 { return Err("El cambio es demasiado largo".into()); }
        let valor = self.evaluar(&format!("({})({cambio})", quimera_design_mode::browser::PREVIEW.trim().trim_end_matches(';')))?;
        if valor.is_null() { return Err("Ese elemento ya no está en la página".into()); }
        Ok((valor, self.vista()?))
    }
    /// Enciende o apaga la edición sobre la página y devuelve lo que se tocó desde la última vez.
    pub(super) fn marcar(&self, datos: &Value) -> Result<Value, String> {
        if self.pestanas.is_empty() { return Ok(Value::Null); }
        if datos.to_string().len() > 8000 { return Err("Selector demasiado largo".into()); }
        self.evaluar(&format!("({})({datos})", include_str!("editor.js").trim().trim_end_matches(';')))
    }
    pub(super) fn capture_element(&mut self, selector: &str) -> Result<Snapshot, String> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        let valor = self.inspect(&json!({"selector":selector}))?;
        let e: Element = serde_json::from_value(valor["element"].clone()).map_err(|e| e.to_string())?;
        let mut snap = self.foto()?;
        let bytes = STANDARD.decode(snap.screenshot.as_ref().ok_or("Captura ausente")?).map_err(|e| e.to_string())?;
        let foto = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
        let escala = foto.width() as f32 / snap.width.max(1.);
        let (x, y) = (e.rect.x.max(0.).floor(), e.rect.y.max(0.).floor());
        let (ancho, alto) = ((e.rect.x + e.rect.width).ceil().min(snap.width) - x, (e.rect.y + e.rect.height).ceil().min(snap.height) - y);
        if ancho < 1. || alto < 1. { return Err("El elemento está fuera del viewport".into()); }
        let px = |n: f32| (n * escala).round() as u32;
        let mut salida = std::io::Cursor::new(Vec::new());
        foto.crop_imm(px(x), px(y), px(ancho), px(alto)).write_to(&mut salida, image::ImageFormat::Png).map_err(|e| e.to_string())?;
        snap.screenshot = Some(STANDARD.encode(salida.into_inner()));
        (snap.width, snap.height) = (ancho, alto);
        snap.region = Some(Rect { x, y, width: ancho, height: alto });
        Ok(snap)
    }
    pub(super) fn tabs(&self) -> Value {
        Value::Array(self.pestanas.iter().enumerate().map(|(i, p)| {
            let url = p.web.url().map(|u| u.to_string()).unwrap_or_default();
            json!({"id":p.web.label(),"title":if p.titulo.is_empty() { &url } else { &p.titulo },"url":url,"active":i == self.activa})
        }).collect())
    }
    pub(super) fn new_tab(&mut self, url: &str) -> Result<Snapshot, String> {
        let destino = validate_url(url)?;
        if self.pestanas.len() >= MAX_PESTANAS { return Err("Máximo cinco pestañas por proyecto".into()); }
        responde(&destino)?;
        self.navegando(|v| {
            v.crear(destino)?;
            v.esperar(|v| v.pestanas[v.activa].cargas.load(Ordering::SeqCst) > 0)?;
            v.vista()
        })
    }
    fn posicion(&self, id: &str) -> Result<usize, String> {
        self.pestanas.iter().position(|p| p.web.label() == id).ok_or_else(|| "Pestaña desconocida".into())
    }
    pub(super) fn switch_tab(&mut self, id: &str) -> Result<Snapshot, String> {
        self.activa = self.posicion(id)?;
        self.marco.usar(Some(self.pestanas[self.activa].web.clone()))?;
        self.vista()
    }
    pub(super) fn close_tab(&mut self, id: &str) -> Result<Snapshot, String> {
        if self.pestanas.len() <= 1 { return Err("Conserva al menos una pestaña abierta".into()); }
        let i = self.posicion(id)?;
        let cerrada = self.pestanas.remove(i);
        if i < self.activa || self.activa == self.pestanas.len() { self.activa -= 1; }
        self.marco.usar(Some(self.pestanas[self.activa].web.clone()))?;
        let _ = cerrada.web.close();
        self.vista()
    }
}
impl Drop for VistaNativa {
    fn drop(&mut self) {
        let _ = self.marco.usar(None);
        for p in self.pestanas.drain(..) { let _ = p.web.close(); }
    }
}

/// WebKit no avisa cuando nadie atiende en esa dirección: se pregunta antes para no esperar en vano.
fn responde(url: &Url) -> Result<(), String> {
    use std::net::{TcpStream, ToSocketAddrs};
    let (host, puerto) = (url.host_str().unwrap_or("127.0.0.1").trim_matches(['[', ']']), url.port_or_known_default().unwrap_or(80));
    let atiende = (host, puerto).to_socket_addrs().map_err(|e| e.to_string())?
        .any(|a| TcpStream::connect_timeout(&a, Duration::from_millis(800)).is_ok());
    if atiende { Ok(()) } else { Err("ERR_CONNECTION_REFUSED".into()) }
}

/// Oculta las vistas de Diseño que queden vivas si la interfaz se recarga.
pub(super) fn recoger(app: &tauri::AppHandle) {
    for (label, vista) in app.webviews() {
        if label.starts_with(PREFIJO) { let _ = vista.close(); }
    }
}

#[cfg(target_os = "macos")]
fn redondear(web: &Webview) {
    let _ = web.with_webview(|w| unsafe {
        use objc2::{msg_send, runtime::AnyObject};
        let vista: *mut AnyObject = w.inner().cast();
        let _: () = msg_send![vista, setWantsLayer: true];
        let capa: *mut AnyObject = msg_send![vista, layer];
        if !capa.is_null() {
            let _: () = msg_send![capa, setCornerRadius: 12.0f64];
            let _: () = msg_send![capa, setMasksToBounds: true];
        }
    });
}
#[cfg(not(target_os = "macos"))]
fn redondear(_: &Webview) {}

#[cfg(target_os = "macos")]
fn imagen(web: &Webview, ligera: bool) -> Result<Vec<u8>, String> {
    use block2::RcBlock;
    use objc2::AnyThread;
    use objc2_app_kit::{NSBitmapImageFileType, NSBitmapImageRep, NSImage, NSImageCompressionFactor};
    use objc2_foundation::{NSDictionary, NSError, NSNumber};
    use objc2_web_kit::WKWebView;
    let (envio, recibo) = mpsc::channel::<Option<Vec<u8>>>();
    web.with_webview(move |w| unsafe {
        let vista = &*w.inner().cast::<WKWebView>();
        let listo = RcBlock::new(move |foto: *mut NSImage, _: *mut NSError| {
            let bytes = foto.as_ref().and_then(|f| f.TIFFRepresentation())
                .and_then(|t| NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &t))
                .and_then(|r| {
                    if ligera {
                        let calidad = NSNumber::new_f64(0.8);
                        let opciones = NSDictionary::from_slices(&[NSImageCompressionFactor], &[calidad.as_ref()]);
                        r.representationUsingType_properties(NSBitmapImageFileType::JPEG, &opciones)
                    } else {
                        r.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
                    }
                })
                .map(|d| d.to_vec());
            let _ = envio.send(bytes);
        });
        vista.takeSnapshotWithConfiguration_completionHandler(None, &listo);
    }).map_err(|e| e.to_string())?;
    recibo.recv_timeout(Duration::from_secs(8)).ok().flatten().ok_or_else(|| "No se pudo tomar la foto de la página".into())
}
#[cfg(not(target_os = "macos"))]
fn imagen(_: &Webview, _: bool) -> Result<Vec<u8>, String> { Err("No disponible en este sistema".into()) }

/// Tauri pone sus scripts en toda vista. Con ellos la página cree que es una app de escritorio
/// (`isTauri`) y le pide sus datos a Quimera, y `confirm` contesta «sí» sin preguntar.
/// Se retiran antes de cargarla: queda como en cualquier navegador.
#[cfg(not(target_os = "macos"))]
fn quitar_scripts(_: &Webview) -> Result<(), String> { Ok(()) }
#[cfg(target_os = "macos")]
fn quitar_scripts(web: &Webview) -> Result<(), String> {
    web.with_webview(|w| unsafe {
        let vista: &objc2_web_kit::WKWebView = &*w.inner().cast();
        vista.configuration().userContentController().removeAllUserScripts();
    }).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "macos"))]
fn responder_avisos(_: &Webview) {}

/// Muestra los avisos de la página como hojas de macOS. Solo cambia el delegado de esta vista:
/// se le agrega una subclase sin datos propios, así lo que ya hacía sigue igual.
#[cfg(target_os = "macos")]
fn responder_avisos(web: &Webview) {
    use block2::{Block, RcBlock};
    use objc2::{MainThreadMarker, msg_send, runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel}, sel};
    use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSWindow};
    use objc2_foundation::NSString;

    fn hoja(vista: &AnyObject, mensaje: &NSString, cancelable: bool, fin: impl Fn(bool) + 'static) {
        let Some(mtm) = MainThreadMarker::new() else { return fin(false) };
        let ventana: Option<objc2::rc::Retained<NSWindow>> = unsafe { msg_send![vista, window] };
        let Some(ventana) = ventana else { return fin(false) };
        let aviso = NSAlert::new(mtm);
        aviso.setMessageText(mensaje);
        aviso.addButtonWithTitle(&NSString::from_str("Aceptar"));
        if cancelable { aviso.addButtonWithTitle(&NSString::from_str("Cancelar")); }
        aviso.beginSheetModalForWindow_completionHandler(&ventana, Some(&RcBlock::new(move |r| fin(r == NSAlertFirstButtonReturn))));
    }
    extern "C-unwind" fn alerta(_: &AnyObject, _: Sel, vista: &AnyObject, mensaje: &NSString, _: *mut AnyObject, fin: &Block<dyn Fn()>) {
        let fin = fin.copy();
        hoja(vista, mensaje, false, move |_| fin.call(()));
    }
    extern "C-unwind" fn confirma(_: &AnyObject, _: Sel, vista: &AnyObject, mensaje: &NSString, _: *mut AnyObject, fin: &Block<dyn Fn(Bool)>) {
        let fin = fin.copy();
        hoja(vista, mensaje, true, move |si| fin.call((Bool::new(si),)));
    }
    let _ = web.with_webview(|w| unsafe {
        let vista: &AnyObject = &*w.inner().cast();
        let delegado: Option<objc2::rc::Retained<AnyObject>> = msg_send![vista, UIDelegate];
        let Some(delegado) = delegado else { return };
        let nombre = c"QuimeraDisenoAvisos";
        let clase = AnyClass::get(nombre).or_else(|| {
            let mut c = ClassBuilder::new(nombre, delegado.class())?;
            c.add_method(sel!(webView:runJavaScriptAlertPanelWithMessage:initiatedByFrame:completionHandler:), alerta as extern "C-unwind" fn(_, _, _, _, _, _));
            c.add_method(sel!(webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:), confirma as extern "C-unwind" fn(_, _, _, _, _, _));
            Some(c.register())
        });
        let Some(clase) = clase else { return };
        AnyObject::set_class(&delegado, clase);
        // WebKit anota al asignarlo qué sabe responder: hay que asignarlo otra vez.
        let _: () = msg_send![vista, setUIDelegate: std::ptr::null::<AnyObject>()];
        let _: () = msg_send![vista, setUIDelegate: &*delegado];
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn la_vista_no_acepta_tamanos_imposibles() {
        let bien = json!({"x":1.5,"y":10,"width":800,"height":450});
        assert_eq!(area(&bien).unwrap(), (1.5, 10., 800., 450., 1.));
        for (clave, valor) in [("x", json!(-1)), ("width", json!(0)), ("height", Value::Null), ("zoom", json!(0)), ("y", json!(20001))] {
            let mut mal = bien.clone();
            mal[clave] = valor;
            assert!(area(&mal).is_err(), "{mal}");
        }
    }
    #[test]
    fn sin_vista_el_lugar_se_recuerda() {
        let marco = Marco::default();
        marco.colocar(&json!({"visible":true,"x":0,"y":0,"width":10,"height":10})).unwrap();
        assert!(marco.0.lock().unwrap().area.is_some());
        marco.colocar(&json!({"visible":false})).unwrap();
        assert!(marco.0.lock().unwrap().area.is_none());
    }
    #[test]
    fn avisa_cuando_nadie_atiende() {
        let puerto = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = Url::parse(&format!("http://{}/", puerto.local_addr().unwrap())).unwrap();
        assert!(responde(&url).is_ok());
        drop(puerto);
        assert_eq!(responde(&url).unwrap_err(), "ERR_CONNECTION_REFUSED");
    }
}
