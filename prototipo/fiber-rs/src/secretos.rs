//! Claves efímeras de la interfaz. No se serializan ni se entregan al puente.
use std::collections::BTreeMap;
use std::fmt::{self, Write as _};
use std::io::Read as _;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use base64::{engine::general_purpose::{STANDARD, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD}, Engine as _};
use serde::Serialize;

#[derive(Clone, PartialEq, Eq)]
pub struct Valor(String);
impl fmt::Debug for Valor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("[REDACTADO]") }
}
impl Valor { pub fn as_str(&self) -> &str { &self.0 } }

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prestado { pub nombre: String, pub destino: String, pub valor: Valor }

#[derive(Clone, Debug, Serialize)]
pub struct Permiso { pub nombre: String, pub objetivo: String, pub tarea: String, pub destino: String }

#[derive(Default)]
struct Boveda {
    valores: BTreeMap<String, Valor>,
    permisos: Vec<Permiso>,
    activos: BTreeMap<String, Vec<Prestado>>,
    pares_cache: Arc<Vec<(String, String)>>,
}
impl Boveda {
    fn actualizar_cache(&mut self) {
        let mut lista = pares(self);
        lista.sort_by_key(|(s, _)| std::cmp::Reverse(s.len()));
        HAY_SECRETOS.store(!lista.is_empty(), Ordering::Release);
        self.pares_cache = Arc::new(lista);
    }
}
static BOVEDA: OnceLock<Mutex<Boveda>> = OnceLock::new();
static HAY_SECRETOS: AtomicBool = AtomicBool::new(false);
fn boveda() -> &'static Mutex<Boveda> { BOVEDA.get_or_init(|| Mutex::new(Boveda::default())) }
fn cierre() -> std::sync::MutexGuard<'static, Boveda> { boveda().lock().unwrap_or_else(|e| e.into_inner()) }
fn pares_activos() -> Option<Arc<Vec<(String, String)>>> {
    if !HAY_SECRETOS.load(Ordering::Acquire) {
        return None;
    }
    let pares = cierre().pares_cache.clone();
    if pares.is_empty() { None } else { Some(pares) }
}

// Variables de carga, rutas, entorno, herramientas, credenciales heredadas y endpoints
// alteran el comportamiento del proceso o de sus hijos; quedan reservadas.
const PROHIBIDOS: &[&str] = &["PATH", "HOME", "TMPDIR", "TMP", "TEMP", "USER", "LOGNAME", "SHELL", "LANG", "TERM", "IFS", "ENV", "BASH_ENV", "ZDOTDIR", "PWD", "NODE_OPTIONS", "PYTHONPATH", "PYTHONSTARTUP", "PERL5OPT", "RUBYOPT", "JAVA_TOOL_OPTIONS", "RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "SSH_AUTH_SOCK",
    "NODE_PATH", "NODE_EXTRA_CA_CERTS", "PYTHONHOME", "PERL5LIB", "RUBYLIB", "GEM_HOME", "CLASSPATH", "GOFLAGS", "MAKEFLAGS",
    "PROMPT_COMMAND", "SHELLOPTS", "BASHOPTS", "PS4", "CDPATH", "GLOBIGNORE", "SSL_CERT_FILE", "SSL_CERT_DIR", "NO_COLOR"];
const PREFIJOS: &[&str] = &["LD_", "DYLD_", "GIT_", "CARGO_", "CODEX_", "CLAUDE_", "ORCHESTOR_", "CASTOR_", "XDG_", "LC_", "NPM_CONFIG_", "BUN_", "RUSTUP_", "BASH_FUNC_"];
// Con destino «implementador» cambiarían la cuenta o la facturación del agente.
const PREFIJOS_PROVEEDOR: &[&str] = &["ANTHROPIC_", "OPENAI_", "GEMINI_", "GOOGLE_"];

pub fn validar_nombre(nombre: &str) -> Result<(), String> {
    let b = nombre.as_bytes();
    if !(2..=64).contains(&b.len()) || !b[0].is_ascii_uppercase() || !b[1..].iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_')
        || PROHIBIDOS.contains(&nombre) || PREFIJOS.iter().any(|p| nombre.starts_with(p)) || nombre.ends_with("_PROXY") || nombre.ends_with("_BASE_URL") {
        return Err("Nombre de variable no permitido".into());
    }
    Ok(())
}
pub fn guardar(nombre: &str, valor: &str) -> Result<(), String> {
    validar_nombre(nombre)?;
    if !(8..=4096).contains(&valor.len()) || valor.contains(['\0', '\n', '\r']) { return Err("El valor debe tener entre 8 y 4096 bytes y no contener NUL ni saltos de línea".into()); }
    let mut b = cierre();
    if !b.valores.contains_key(nombre) && b.valores.len() >= 20 { return Err("La bóveda admite 20 claves como máximo".into()); }
    b.permisos.retain(|p| p.nombre != nombre);
    b.valores.insert(nombre.into(), Valor(valor.into()));
    b.actualizar_cache();
    Ok(())
}
pub fn borrar(nombre: &str) {
    let mut b = cierre();
    let cambio = b.valores.remove(nombre).is_some();
    b.permisos.retain(|p| p.nombre != nombre);
    if cambio { b.actualizar_cache(); }
}
pub fn listar() -> (Vec<String>, Vec<Permiso>) { let b = cierre(); (b.valores.keys().cloned().collect(), b.permisos.clone()) }
pub fn aprobar(nombre: &str, objetivo: &str, tarea: &str, destino: &str, confirmado: bool) -> Result<(), String> {
    if !confirmado { return Err("Confirme el permiso para un solo uso".into()); }
    if objetivo.is_empty() || tarea.is_empty() || !matches!(destino, "pruebas" | "implementador") { return Err("Destino, objetivo o tarea inválidos".into()); }
    if destino == "implementador" && PREFIJOS_PROVEEDOR.iter().any(|p| nombre.starts_with(p)) {
        return Err("Esa variable cambiaría la cuenta del agente; solo puede ir a las pruebas".into());
    }
    let mut b = cierre();
    if !b.valores.contains_key(nombre) { return Err("La clave no existe".into()); }
    b.permisos.retain(|p| !(p.nombre == nombre && p.objetivo == objetivo && p.tarea == tarea && p.destino == destino));
    b.permisos.push(Permiso { nombre: nombre.into(), objetivo: objetivo.into(), tarea: tarea.into(), destino: destino.into() });
    Ok(())
}
pub fn revocar(nombre: &str, objetivo: &str, tarea: &str, destino: &str) { cierre().permisos.retain(|p| !(p.nombre == nombre && p.objetivo == objetivo && p.tarea == tarea && p.destino == destino)); }
pub fn tomar(objetivo: &str, tarea: &str, mision: &str) -> Vec<Prestado> {
    let mut b = cierre();
    let mut prestados = Vec::new();
    let permisos = std::mem::take(&mut b.permisos);
    for p in permisos {
        if p.objetivo == objetivo && p.tarea == tarea {
            if let Some(valor) = b.valores.get(&p.nombre) { prestados.push(Prestado { nombre: p.nombre.clone(), destino: p.destino.clone(), valor: valor.clone() }); }
        } else { b.permisos.push(p); }
    }
    if !prestados.is_empty() {
        b.activos.insert(mision.into(), prestados.clone());
        b.actualizar_cache();
    }
    prestados
}
pub fn terminar(mision: &str) {
    let mut b = cierre();
    if b.activos.remove(mision).is_some() {
        b.actualizar_cache();
    }
}

/// Mantiene redactados los valores prestados a una misión hasta que su resultado queda persistido.
pub struct Prestamo(String);
impl Prestamo { pub fn de(mision: &str) -> Self { Self(mision.into()) } }
impl Drop for Prestamo { fn drop(&mut self) { terminar(&self.0); } }

fn formas(valor: &str) -> Vec<String> {
    let bytes = valor.as_bytes();
    let mut hex_min = String::with_capacity(bytes.len() * 2);
    let mut hex_may = String::with_capacity(bytes.len() * 2);
    let mut pct_min = String::with_capacity(bytes.len() * 3);
    let mut pct_may = String::with_capacity(bytes.len() * 3);
    for &b in bytes {
        let _ = write!(hex_min, "{b:02x}");
        let _ = write!(hex_may, "{b:02X}");
        if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
            pct_min.push(b as char);
            pct_may.push(b as char);
        } else {
            let _ = write!(pct_min, "%{b:02x}");
            let _ = write!(pct_may, "%{b:02X}");
        }
    }
    let mut v = vec![
        valor.into(),
        STANDARD.encode(bytes),
        STANDARD_NO_PAD.encode(bytes),
        URL_SAFE.encode(bytes),
        URL_SAFE_NO_PAD.encode(bytes),
        hex_min,
        hex_may,
        pct_min,
        pct_may,
    ];
    let json = serde_json::to_string(valor).unwrap_or_default();
    v.push(json.trim_matches('"').to_string());
    v.sort_by_key(|s| std::cmp::Reverse(s.len())); v.dedup(); v
}
fn pares(b: &Boveda) -> Vec<(String, String)> {
    let mut todos: Vec<_> = b.valores.iter().map(|(n,v)| (n.clone(), v.clone())).collect();
    todos.extend(b.activos.values().flatten().map(|p| (p.nombre.clone(), p.valor.clone())));
    todos.into_iter().flat_map(|(n,v)| formas(v.as_str()).into_iter().filter(move |s| s.len() >= 8).map(move |s| (s, format!("[SECRETO:{n}]")))).collect()
}
fn redactar_con(texto: &str, reemplazos: &[(String, String)]) -> String {
    let mut salida = texto.to_string();
    for (forma, etiqueta) in reemplazos {
        if salida.contains(forma.as_str()) {
            salida = salida.replace(forma.as_str(), etiqueta);
        }
    }
    salida
}
fn contiene_con(texto: &str, reemplazos: &[(String, String)]) -> bool {
    reemplazos.iter().any(|(f, _)| texto.contains(f.as_str()))
}
pub fn redactar(texto: &str) -> String {
    let Some(reemplazos) = pares_activos() else { return texto.to_string(); };
    redactar_con(texto, &reemplazos)
}
pub fn contiene(texto: &str) -> bool {
    let Some(reemplazos) = pares_activos() else { return false; };
    contiene_con(texto, &reemplazos)
}
/// Redacta la evidencia en memoria, antes de guardarla o copiar textos al objetivo.
pub fn redactar_evidencia(ev: &mut crate::evidence::EvidenciaCorrida) {
    let Some(reemplazos) = pares_activos() else { return; };
    let Ok(mut valor) = serde_json::to_value(&*ev) else { return };
    redactar_json_con(&mut valor, &reemplazos);
    if let Ok(limpia) = serde_json::from_value(valor) { *ev = limpia; }
}
fn redactar_json_con(valor: &mut serde_json::Value, reemplazos: &[(String, String)]) {
    match valor {
        serde_json::Value::String(s) => {
            if contiene_con(s, reemplazos) {
                *s = redactar_con(s, reemplazos);
            }
        }
        serde_json::Value::Array(a) => for v in a { redactar_json_con(v, reemplazos); },
        serde_json::Value::Object(o) => for v in o.values_mut() { redactar_json_con(v, reemplazos); },
        _ => {}
    }
}
/// Solo redacta valores: las claves son nombres de campos y deben conservarse.
pub fn redactar_json(valor: &mut serde_json::Value) {
    let Some(reemplazos) = pares_activos() else { return; };
    redactar_json_con(valor, &reemplazos);
}
fn archivo_contiene_secreto(ruta: &Path, reemplazos: &[(String, String)]) -> Result<bool, String> {
    const CHUNK: usize = 256 * 1024;
    let mut archivo = std::fs::File::open(ruta).map_err(|_| "No se pudo revisar un archivo cambiado".to_string())?;
    let solape = reemplazos.first().map_or(0, |(f, _)| f.len());
    let mut cola: Vec<u8> = Vec::new();
    let mut buf = vec![0u8; CHUNK];
    loop {
        let n = archivo.read(&mut buf).map_err(|_| "No se pudo revisar un archivo cambiado".to_string())?;
        if n == 0 { return Ok(false); }
        cola.extend_from_slice(&buf[..n]);
        if contiene_con(&String::from_utf8_lossy(&cola), reemplazos) {
            return Ok(true);
        }
        if solape > 0 && cola.len() > solape {
            let inicio = cola.len() - solape;
            cola.drain(..inicio);
        } else if solape == 0 {
            cola.clear();
        }
    }
}
pub fn revisar_archivos(repo: &Path, archivos: &[String]) -> Result<(), String> {
    let Some(reemplazos) = pares_activos() else { return Ok(()); };
    for ruta in archivos {
        if contiene_con(ruta, &reemplazos) { return Err(format!("SECRETO_EN_ARCHIVO: {}", redactar_con(ruta, &reemplazos))); }
        let ruta_abs = repo.join(ruta);
        let Ok(meta) = std::fs::symlink_metadata(&ruta_abs) else { continue };
        // De un enlace simbólico solo se revisa su destino textual; nunca se sigue.
        if meta.file_type().is_symlink() {
            let bytes = std::fs::read_link(&ruta_abs)
                .map(|d| d.to_string_lossy().into_owned().into_bytes())
                .map_err(|_| "No se pudo revisar un archivo cambiado".to_string())?;
            if contiene_con(&String::from_utf8_lossy(&bytes), &reemplazos) {
                return Err(format!("SECRETO_EN_ARCHIVO: {}", redactar_con(ruta, &reemplazos)));
            }
        } else if meta.is_file() && archivo_contiene_secreto(&ruta_abs, &reemplazos)? {
            return Err(format!("SECRETO_EN_ARCHIVO: {}", redactar_con(ruta, &reemplazos)));
        }
    }
    Ok(())
}

pub struct AislamientoRedactado(pub std::sync::Arc<dyn crate::isolation::Aislamiento>);
impl crate::isolation::Aislamiento for AislamientoRedactado {
    fn nombre(&self) -> &'static str { self.0.nombre() }
    fn ejecutar(&self, s: &crate::isolation::SolicitudAislada) -> Result<crate::isolation::SalidaAislada, String> {
        comprobar_solicitud(s)?;
        self.0.ejecutar(s).map(sanear_salida).map_err(|e| redactar(&e))
    }
    fn ejecutar_cancelable(&self, s: &crate::isolation::SolicitudAislada, c: &std::sync::atomic::AtomicBool) -> Result<crate::isolation::SalidaAislada, String> {
        comprobar_solicitud(s)?;
        self.0.ejecutar_cancelable(s, c).map(sanear_salida).map_err(|e| redactar(&e))
    }
    fn ejecutar_cancelable_con_lineas(&self, s: &crate::isolation::SolicitudAislada, c: &std::sync::atomic::AtomicBool, f: &(dyn Fn(crate::isolation::CanalSalida, &str) + Send + Sync)) -> Result<crate::isolation::SalidaAislada, String> {
        comprobar_solicitud(s)?;
        self.0.ejecutar_cancelable_con_lineas(s, c, &|canal, linea| f(canal, &redactar(linea))).map(sanear_salida).map_err(|e| redactar(&e))
    }
    #[cfg(windows)]
    fn ejecutar_chat_codex(&self, s: &crate::isolation::SolicitudAislada, c: &std::sync::atomic::AtomicBool, f: &(dyn Fn(crate::isolation::CanalSalida, &str) + Send + Sync)) -> Result<crate::isolation::SalidaAislada, String> {
        comprobar_solicitud(s)?;
        self.0.ejecutar_chat_codex(s, c, &|canal, linea| f(canal, &redactar(linea))).map(sanear_salida).map_err(|e| redactar(&e))
    }
}
fn comprobar_solicitud(s: &crate::isolation::SolicitudAislada) -> Result<(), String> {
    if contiene(&s.programa) || s.args.iter().any(|a| contiene(a)) || contiene(&s.cwd.to_string_lossy()) {
        Err("La invocación contiene una clave privada fuera del entorno".into())
    } else { Ok(()) }
}
fn sanear_salida(mut s: crate::isolation::SalidaAislada) -> crate::isolation::SalidaAislada {
    s.stdout = redactar(&s.stdout); s.stderr = redactar(&s.stderr); s
}

#[cfg(test)] #[path = "secretos/tests.rs"] mod tests;
