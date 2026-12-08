use serde::{Deserialize, Serialize};

const PROVEEDORES: [&str; 5] = ["anthropic", "openai", "deepseek", "google", "openrouter"];

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Estado { #[default] SinProbar, Valida, Invalida }

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Modo { #[default] Suscripcion, ApiKey, Automatico }

#[derive(Serialize, Deserialize)]
struct Secreto {
    llave: String,
    estado: Estado,
    modo: Modo,
}

#[derive(Serialize)]
pub struct Fila {
    proveedor: String,
    ultimos: String,
    estado: Estado,
    modo: Modo,
}

impl Secreto {
    fn fila(&self, p: &str) -> Fila {
        Fila { proveedor: p.into(), ultimos: self.llave[self.llave.len().saturating_sub(4)..].into(),
            estado: self.estado, modo: self.modo }
    }
}

trait Almacen {
    fn leer(&self, p: &str) -> Result<Option<Secreto>, String>;
    fn guardar(&self, p: &str, secreto: &Secreto) -> Result<(), String>;
    fn eliminar(&self, p: &str) -> Result<(), String>;
}

struct Llavero;
fn entrada(p: &str) -> Result<keyring::Entry, String> {
    if !PROVEEDORES.contains(&p) { return Err("Proveedor de API key inválido".into()); }
    keyring::Entry::new("quimera-llaves", p).map_err(|_| "No se pudo abrir el llavero".into())
}

impl Almacen for Llavero {
    fn leer(&self, p: &str) -> Result<Option<Secreto>, String> {
        match entrada(p)?.get_password() {
            Ok(valor) => serde_json::from_str::<Secreto>(&valor).ok()
                .filter(|s| llave_valida(&s.llave)).map(Some).ok_or("Entrada del llavero inválida".into()),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err("No se pudo leer la entrada del llavero".into()),
        }
    }
    fn guardar(&self, p: &str, secreto: &Secreto) -> Result<(), String> {
        let datos = serde_json::to_string(secreto).map_err(|_| "No se pudo preparar la entrada")?;
        entrada(p)?.set_password(&datos).map_err(|_| "No se pudo guardar en el llavero".into())
    }
    fn eliminar(&self, p: &str) -> Result<(), String> {
        match entrada(p)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err("No se pudo eliminar del llavero".into()),
        }
    }
}

fn llave_valida(llave: &str) -> bool {
    (8..=4096).contains(&llave.len()) &&
        llave.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'+' | b'/' | b'='))
}

fn credencial(almacen: &impl Almacen, agente: &str) -> Result<Option<fiber_rs::api_cli::Credencial>, String> {
    let p = match agente { "claude" => "anthropic", "codex" => "openai", "gemini" => "google", _ => return Ok(None) };
    Ok(almacen.leer(p)?.and_then(|s| match s.modo {
        Modo::Suscripcion => None,
        Modo::Automatico if matches!(s.estado, Estado::Invalida) => None,
        Modo::Automatico | Modo::ApiKey => Some(fiber_rs::api_cli::Credencial {
            llave: s.llave, automatica: matches!(s.modo, Modo::Automatico),
        }),
    }))
}

pub fn llave_planificador(proveedor: &str) -> Result<Option<String>, String> {
    if proveedor == "ollama" { return Ok(None); }
    Llavero.leer(proveedor)?.filter(|s| matches!(s.modo, Modo::ApiKey) && !matches!(s.estado, Estado::Invalida))
        .map(|s| Some(s.llave)).ok_or_else(|| "Activa una API key válida para este proveedor en Ajustes.".into())
}

pub fn conectar() { fiber_rs::api_cli::conectar_llavero(|agente| credencial(&Llavero, agente)); }

async fn probar(p: &str, llave: &str) -> (Estado, Option<String>) {
    let consultar = async {
        let cliente = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none()).no_proxy()
            .timeout(std::time::Duration::from_secs(12)).build()?;
        let solicitud = match p {
            "anthropic" => cliente.get("https://api.anthropic.com/v1/models")
                .header("anthropic-version", "2023-06-01").header("x-api-key", llave),
            "openai" => cliente.get("https://api.openai.com/v1/models").bearer_auth(llave),
            "deepseek" => cliente.get("https://api.deepseek.com/models").bearer_auth(llave),
            "google" => cliente.get("https://generativelanguage.googleapis.com/v1beta/models").header("x-goog-api-key", llave),
            "openrouter" => cliente.get("https://openrouter.ai/api/v1/key").bearer_auth(llave),
            _ => unreachable!("proveedor validado antes de probar"),
        };
        let mut respuesta = solicitud.send().await?;
        let codigo = respuesta.status();
        if codigo.is_success() { return Ok((Estado::Valida, None)); }
        let mut detalle = Vec::new();
        while let Some(bloque) = respuesta.chunk().await? {
            let longitud = bloque.len().min(8192 - detalle.len());
            detalle.extend_from_slice(&bloque[..longitud]);
            if detalle.len() == 8192 { break; }
        }
        let detalle = String::from_utf8_lossy(&detalle);
        let detalle: String = detalle.replace(llave, "[redactado]").chars().take(1500).collect();
        let estado = if matches!(codigo.as_u16(), 400 | 401 | 403) { Estado::Invalida } else { Estado::SinProbar };
        Ok::<_, reqwest::Error>((estado, Some(format!("HTTP {codigo} {detalle}").trim().to_owned())))
    };
    consultar.await.unwrap_or_else(|error| (
        Estado::SinProbar, Some(error.to_string().replace(llave, "[redactado]")),
    ))
}

static CAMBIOS: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[tauri::command]
pub async fn agentes_registro() -> Result<Vec<fiber_rs::registro_agentes::EstadoAgente>, String> {
    tauri::async_runtime::spawn_blocking(fiber_rs::registro_agentes::detectar)
        .await.map_err(|_| "No se pudo consultar el registro de agentes".into())
}

#[derive(Serialize)]
pub struct InstalacionAgente {
    ruta: std::path::PathBuf,
    version: Option<String>,
}

#[tauri::command]
pub async fn agente_instalacion(id: String) -> Result<Option<InstalacionAgente>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        use fiber_rs::objetivo_proveedores as cli;
        let ruta = if id == "personalizado" {
            fiber_rs::agente_personalizado::leer().ok().flatten().map(|perfil| perfil.ejecutable)
                .filter(|ruta| cli::es_archivo_ejecutable(ruta))
        } else {
            cli::resolver_binario(&id, None)
        }?;
        let version = if id == "personalizado" { None } else { cli::version_cli(&ruta) };
        Some(InstalacionAgente { ruta, version })
    }).await.map_err(|_| "No se pudo consultar la instalación.".into())
}

#[tauri::command]
pub async fn api_keys_listar() -> Result<Vec<Fila>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        PROVEEDORES.into_iter().filter_map(|p| Llavero.leer(p).map(|s| s.map(|s| s.fila(p))).transpose()).collect()
    }).await.map_err(|_| "No se pudo consultar el llavero")?
}

#[derive(Serialize)]
pub struct ResultadoPrueba {
    fila: Fila,
    error: Option<String>,
}

#[tauri::command]
pub async fn api_key_guardar(proveedor: String, llave: String) -> Result<ResultadoPrueba, String> {
    let llave = llave.trim().to_owned();
    if !llave_valida(&llave) { return Err("El formato de la API key es inválido".into()); }
    {
        let _cambio = CAMBIOS.lock().map_err(|_| "Llavero ocupado")?;
        let modo = Llavero.leer(&proveedor)?.map_or(Modo::Suscripcion, |s| s.modo);
        Llavero.guardar(&proveedor, &Secreto { llave, estado: Estado::SinProbar, modo })?;
    }
    api_key_probar(proveedor).await
}

#[tauri::command]
pub async fn api_key_probar(proveedor: String) -> Result<ResultadoPrueba, String> {
    let original = Llavero.leer(&proveedor)?.ok_or("No hay API key para este proveedor")?;
    let (estado, error) = probar(&proveedor, &original.llave).await;
    let _cambio = CAMBIOS.lock().map_err(|_| "Llavero ocupado")?;
    let mut actual = Llavero.leer(&proveedor)?.filter(|s| s.llave == original.llave)
        .ok_or("La API key cambió durante la prueba")?;
    actual.estado = estado;
    Llavero.guardar(&proveedor, &actual)?;
    Ok(ResultadoPrueba { fila: actual.fila(&proveedor), error })
}

#[tauri::command]
pub async fn api_key_modo(proveedor: String, modo: String) -> Result<Fila, String> {
    let modo = match modo.as_str() {
        "suscripcion" => Modo::Suscripcion, "api_key" => Modo::ApiKey, "automatico" => Modo::Automatico,
        _ => return Err("Modo de autenticación inválido".into()),
    };
    if matches!(proveedor.as_str(), "google" | "deepseek" | "openrouter") && matches!(modo, Modo::Automatico) {
        return Err("Este proveedor requiere seleccionar la API key de forma explícita.".into());
    }
    let _cambio = CAMBIOS.lock().map_err(|_| "Llavero ocupado")?;
    let mut secreto = Llavero.leer(&proveedor)?.ok_or("Agrega una API key para este proveedor")?;
    secreto.modo = modo;
    Llavero.guardar(&proveedor, &secreto)?;
    Ok(secreto.fila(&proveedor))
}

#[tauri::command]
pub async fn api_key_eliminar(proveedor: String) -> Result<(), String> {
    let _cambio = CAMBIOS.lock().map_err(|_| "Llavero ocupado")?;
    Llavero.eliminar(&proveedor)
}

/// Permite al asistente reconocer el CLI por llave sin consultar ni devolver el secreto.
pub fn usa_api(agente: &str) -> bool {
    fiber_rs::api_cli::usa_llave(agente)
}

#[tauri::command]
pub fn api_costos_config(app: tauri::AppHandle) -> Result<fiber_rs::api_costos::Configuracion, String> {
    fiber_rs::api_costos::leer(&crate::vista_fases::directorio_datos(&app)?)
}

#[tauri::command]
pub fn api_costos_guardar(app: tauri::AppHandle, configuracion: fiber_rs::api_costos::Configuracion) -> Result<(), String> {
    fiber_rs::api_costos::guardar(&crate::vista_fases::directorio_datos(&app)?, &configuracion)
}

#[tauri::command]
pub fn agente_personalizado_leer() -> Result<Option<fiber_rs::agente_personalizado::Personalizado>, String> {
    fiber_rs::agente_personalizado::leer()
}

#[tauri::command]
pub fn agente_personalizado_guardar(perfil: Option<fiber_rs::agente_personalizado::Personalizado>) -> Result<(), String> {
    fiber_rs::agente_personalizado::guardar(perfil)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};
    #[derive(Default)]
    struct Memoria(RefCell<HashMap<String, String>>);
    impl Almacen for Memoria {
        fn leer(&self, p: &str) -> Result<Option<Secreto>, String> {
            self.0.borrow().get(p).map(|s| serde_json::from_str(s).map_err(|e| e.to_string())).transpose()
        }
        fn guardar(&self, p: &str, s: &Secreto) -> Result<(), String> {
            self.0.borrow_mut().insert(p.into(), serde_json::to_string(s).unwrap());
            Ok(())
        }
        fn eliminar(&self, p: &str) -> Result<(), String> { self.0.borrow_mut().remove(p); Ok(()) }
    }

    #[test]
    fn guarda_reemplaza_y_elimina_sin_exponer_la_llave() {
        let almacen = Memoria::default();
        let llave = "sk-secreto-1234";
        almacen.guardar("openai", &Secreto { llave: llave.into(), estado: Estado::Valida, modo: Modo::ApiKey }).unwrap();
        assert_eq!(credencial(&almacen, "codex").unwrap().unwrap().llave, llave);
        let mut secreto = almacen.leer("openai").unwrap().unwrap();
        let json = serde_json::to_string(&secreto.fila("openai")).unwrap();
        assert!(json.contains("1234"));
        assert!(!json.contains(llave));
        secreto.llave = "sk-otro-5678".into();
        almacen.guardar("openai", &secreto).unwrap();
        assert_eq!(almacen.leer("openai").unwrap().unwrap().fila("openai").ultimos, "5678");
        almacen.eliminar("openai").unwrap();
        assert!(credencial(&almacen, "codex").unwrap().is_none());
    }
}
