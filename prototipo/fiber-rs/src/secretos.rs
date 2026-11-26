//! Claves efímeras de la interfaz. No se serializan ni se entregan al puente.
use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;
use std::sync::{Mutex, OnceLock};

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
struct Boveda { valores: BTreeMap<String, Valor>, permisos: Vec<Permiso>, activos: BTreeMap<String, Vec<Prestado>> }
static BOVEDA: OnceLock<Mutex<Boveda>> = OnceLock::new();
fn boveda() -> &'static Mutex<Boveda> { BOVEDA.get_or_init(|| Mutex::new(Boveda::default())) }
fn cierre() -> std::sync::MutexGuard<'static, Boveda> { boveda().lock().unwrap_or_else(|e| e.into_inner()) }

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
    Ok(())
}
pub fn borrar(nombre: &str) { let mut b = cierre(); b.valores.remove(nombre); b.permisos.retain(|p| p.nombre != nombre); }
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
    if !prestados.is_empty() { b.activos.insert(mision.into(), prestados.clone()); }
    prestados
}
pub fn terminar(mision: &str) { cierre().activos.remove(mision); }

/// Mantiene redactados los valores prestados a una misión hasta que su resultado queda persistido.
pub struct Prestamo(String);
impl Prestamo { pub fn de(mision: &str) -> Self { Self(mision.into()) } }
impl Drop for Prestamo { fn drop(&mut self) { terminar(&self.0); } }

fn formas(valor: &str) -> Vec<String> {
    let bytes = valor.as_bytes();
    let mut v = vec![valor.into(), STANDARD.encode(bytes), STANDARD_NO_PAD.encode(bytes), URL_SAFE.encode(bytes), URL_SAFE_NO_PAD.encode(bytes),
        bytes.iter().map(|b| format!("{b:02x}")).collect(), bytes.iter().map(|b| format!("{b:02X}")).collect()];
    for mayus in [false, true] {
        v.push(bytes.iter().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(b) { (*b as char).to_string() } else if mayus { format!("%{b:02X}") } else { format!("%{b:02x}") }).collect());
    }
    let json = serde_json::to_string(valor).unwrap_or_default();
    v.push(json.trim_matches('"').to_string());
    v.sort_by_key(|s| std::cmp::Reverse(s.len())); v.dedup(); v
}
fn pares(b: &Boveda) -> Vec<(String, String)> {
    let mut todos: Vec<_> = b.valores.iter().map(|(n,v)| (n.clone(), v.clone())).collect();
    todos.extend(b.activos.values().flatten().map(|p| (p.nombre.clone(), p.valor.clone())));
    todos.into_iter().flat_map(|(n,v)| formas(v.as_str()).into_iter().filter(move |s| s.len() >= 8).map(move |s| (s, format!("[SECRETO:{n}]")))).collect()
}
pub fn redactar(texto: &str) -> String {
    let mut salida = texto.to_string();
    let mut reemplazos = pares(&cierre());
    reemplazos.sort_by_key(|(s,_)| std::cmp::Reverse(s.len()));
    for (forma, etiqueta) in reemplazos { salida = salida.replace(&forma, &etiqueta); }
    salida
}
pub fn contiene(texto: &str) -> bool { let b = cierre(); pares(&b).iter().any(|(f,_)| texto.contains(f)) }
/// Redacta la evidencia en memoria, antes de guardarla o copiar textos al objetivo.
pub fn redactar_evidencia(ev: &mut crate::evidence::EvidenciaCorrida) {
    let Ok(mut valor) = serde_json::to_value(&*ev) else { return };
    redactar_json(&mut valor);
    if let Ok(limpia) = serde_json::from_value(valor) { *ev = limpia; }
}
/// Solo redacta valores: las claves son nombres de campos y deben conservarse.
pub fn redactar_json(valor: &mut serde_json::Value) {
    match valor {
        serde_json::Value::String(s) => *s = redactar(s),
        serde_json::Value::Array(a) => for v in a { redactar_json(v); },
        serde_json::Value::Object(o) => for v in o.values_mut() { redactar_json(v); },
        _ => {}
    }
}
pub fn revisar_archivos(repo: &Path, archivos: &[String]) -> Result<(), String> {
    for ruta in archivos {
        if contiene(ruta) { return Err(format!("SECRETO_EN_ARCHIVO: {}", redactar(ruta))); }
        let ruta_abs = repo.join(ruta);
        let Ok(meta) = std::fs::symlink_metadata(&ruta_abs) else { continue };
        // De un enlace simbólico solo se revisa su destino textual; nunca se sigue.
        let bytes = if meta.file_type().is_symlink() {
            Some(std::fs::read_link(&ruta_abs).map(|d| d.to_string_lossy().into_owned().into_bytes()))
        } else if meta.is_file() { Some(std::fs::read(&ruta_abs)) } else { None };
        if let Some(bytes) = bytes {
            let bytes = bytes.map_err(|_| "No se pudo revisar un archivo cambiado".to_string())?;
            if contiene(&String::from_utf8_lossy(&bytes)) { return Err(format!("SECRETO_EN_ARCHIVO: {}", redactar(ruta))); }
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
