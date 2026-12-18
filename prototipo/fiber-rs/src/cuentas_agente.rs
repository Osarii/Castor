//! Almacén común de cuentas aisladas para los CLI de agentes.
//! Codex conserva sus nombres históricos de archivo y rutas en disco.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::Read, path::{Path, PathBuf}, sync::Mutex};

pub const PREDETERMINADA: &str = "predeterminada";
static MUTACIONES: Mutex<()> = Mutex::new(());

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proveedor { Codex, Claude, Agy }

impl std::str::FromStr for Proveedor {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            "agy" => Ok(Self::Agy),
            _ => Err("Proveedor de agente inválido".into()),
        }
    }
}

impl Proveedor {
    fn nombre(self) -> &'static str { match self { Self::Codex => "codex", Self::Claude => "claude", Self::Agy => "agy" } }
    fn directorio(self) -> &'static str { match self { Self::Codex => "cuentas-codex", Self::Claude => "cuentas-claude", Self::Agy => "cuentas-agy" } }
    fn archivo(self) -> String { format!("cuentas_{}.json", self.nombre()) }
    fn archivo_elegida(self) -> String { format!("cuentas_{}_elegida.json", self.nombre()) }
    fn carpeta_nativa(self) -> &'static str { match self { Self::Codex => ".codex", Self::Claude => ".claude", Self::Agy => ".gemini" } }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetadatosCuenta {
    pub id: String,
    pub nombre: String,
    pub creada: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duplicada_de: Option<String>,
}

pub struct AlmacenCuentas { data: PathBuf, predeterminada: PathBuf, proveedor: Proveedor }

pub fn validar_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 32 || id.starts_with('-') || id.ends_with('-') || !id.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-') {
        return Err("ID de cuenta inválido: use entre 1 y 32 caracteres a-z, 0-9 y guiones interiores".into());
    }
    Ok(())
}

impl AlmacenCuentas {
    pub fn nuevo(data: &Path, home: &Path) -> Self { Self::para(data, home, Proveedor::Codex) }
    pub fn para(data: &Path, home: &Path, proveedor: Proveedor) -> Self {
        // Gravity recibe HOME; los demás CLI reciben su carpeta de configuración.
        let predeterminada = if proveedor == Proveedor::Agy { home.to_path_buf() } else { home.join(proveedor.carpeta_nativa()) };
        Self { data: data.to_path_buf(), predeterminada, proveedor }
    }
    pub fn listar(&self) -> Result<Vec<MetadatosCuenta>, String> {
        self.listar_con_huellas().map(|(cuentas, _)| cuentas)
    }
    pub(crate) fn listar_con_huellas(&self) -> Result<(Vec<MetadatosCuenta>, HashMap<String, String>), String> {
        let mut cuentas = self.leer_metadatos()?;
        let mut huellas = HashMap::new();
        if self.proveedor != Proveedor::Codex {
            return Ok((cuentas, huellas));
        }

        let mut primera = HashMap::new();
        if let Some(huella) = huella_codex(&self.predeterminada) {
            primera.insert(huella.clone(), PREDETERMINADA.to_owned());
            huellas.insert(PREDETERMINADA.to_owned(), huella);
        }
        for cuenta in &mut cuentas {
            cuenta.duplicada_de = None;
            let Some(huella) = self.ruta_aislada(&cuenta.id).ok().as_deref().and_then(huella_codex) else { continue };
            match primera.entry(huella.clone()) {
                std::collections::hash_map::Entry::Occupied(entrada) => cuenta.duplicada_de = Some(entrada.get().clone()),
                std::collections::hash_map::Entry::Vacant(entrada) => { entrada.insert(cuenta.id.clone()); }
            }
            huellas.insert(cuenta.id.clone(), huella);
        }
        Ok((cuentas, huellas))
    }
    fn leer_metadatos(&self) -> Result<Vec<MetadatosCuenta>, String> {
        let cuentas: Vec<MetadatosCuenta> = match fs::read(self.data.join(self.proveedor.archivo())) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "Metadatos de cuentas inválidos")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(format!("No se pudieron leer las cuentas: {e}")),
        };
        let mut ids = std::collections::HashSet::new();
        for c in &cuentas { validar_id(&c.id)?; if c.id == PREDETERMINADA || !ids.insert(&c.id) { return Err("Metadatos con ID reservado o duplicado".into()); } }
        Ok(cuentas)
    }
    fn escribir(&self, bytes: &[u8]) -> Result<(), String> {
        crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&self.data.join(self.proveedor.archivo_elegida()), bytes)
    }
    fn raiz(&self) -> Result<PathBuf, String> {
        let data = fs::canonicalize(&self.data).map_err(|e| format!("Directorio de cuentas no disponible: {e}"))?;
        let path = data.join(self.proveedor.directorio());
        let raiz = fs::canonicalize(&path).map_err(|e| format!("Directorio de cuentas no disponible: {e}"))?;
        if raiz.parent() != Some(data.as_path()) || fs::symlink_metadata(path).map_err(|e| e.to_string())?.file_type().is_symlink() { return Err("Directorio de cuentas fuera del almacén o enlazado".into()); }
        Ok(raiz)
    }
    pub fn ruta(&self, id: &str) -> Result<PathBuf, String> {
        validar_id(id)?;
        if id == PREDETERMINADA { return Ok(self.predeterminada.clone()); }
        if !self.leer_metadatos()?.iter().any(|c| c.id == id) { return Err("Cuenta no encontrada".into()); }
        self.ruta_aislada(id)
    }
    fn ruta_aislada(&self, id: &str) -> Result<PathBuf, String> {
        let raiz = self.raiz()?; let entrada = raiz.join(id);
        if fs::symlink_metadata(&entrada).map_err(|e| e.to_string())?.file_type().is_symlink() { return Err("La cuenta no puede ser un enlace simbólico".into()); }
        let ruta = fs::canonicalize(entrada).map_err(|e| e.to_string())?;
        if ruta.parent() != Some(raiz.as_path()) || !ruta.is_dir() { return Err("Cuenta fuera del almacén".into()); }
        Ok(ruta)
    }
    pub fn crear(&self, nombre: &str) -> Result<MetadatosCuenta, String> {
        let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner()); let nombre = nombre.trim();
        let id = nombre.split_whitespace().collect::<Vec<_>>().join("-").to_ascii_lowercase(); validar_id(&id)?;
        if id == PREDETERMINADA { return Err("El ID predeterminada está reservado".into()); }
        let mut cuentas = self.leer_metadatos()?; if cuentas.iter().any(|c| c.id == id) { return Err(format!("Ya existe una cuenta con el ID '{id}'")); }
        fs::create_dir_all(&self.data).map_err(|e| e.to_string())?; let root = self.data.join(self.proveedor.directorio());
        if !root.exists() { crear_privado(&root)?; }
        let ruta = self.raiz()?.join(&id); crear_privado(&ruta).map_err(|e| format!("No se pudo crear la cuenta (la carpeta puede existir): {e}"))?;
        let cuenta = MetadatosCuenta { id, nombre: nombre.into(), creada: crate::objetivos::tiempo_actual_rfc3339(), duplicada_de: None }; cuentas.push(cuenta.clone());
        if let Err(e) = crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&self.data.join(self.proveedor.archivo()), &serde_json::to_vec(&cuentas).map_err(|e| e.to_string())?) { let _ = fs::remove_dir(&ruta); return Err(e); }
        Ok(cuenta)
    }
    pub fn elegida(&self) -> Result<Option<String>, String> {
        match fs::read(self.data.join(self.proveedor.archivo_elegida())) {
            Ok(bytes) => { let id: Option<String> = serde_json::from_slice(&bytes).map_err(|_| "Selección de cuenta inválida")?; if let Some(id) = &id { self.ruta(id)?; } Ok(id) },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None), Err(e) => Err(format!("No se pudo leer la cuenta elegida: {e}")),
        }
    }
    pub fn elegir(&self, id: &str) -> Result<(), String> { let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner()); self.ruta(id)?; self.escribir(&serde_json::to_vec(id).map_err(|e| e.to_string())?) }
    pub fn eliminar(&self, id: &str) -> Result<(), String> {
        let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner()); validar_id(id)?; if id == PREDETERMINADA { return Err("La cuenta predeterminada no se puede eliminar".into()); }
        let ruta = self.ruta(id)?; let mut cuentas = self.leer_metadatos()?; if self.elegida()?.as_deref() == Some(id) { self.escribir(b"null")?; }
        fs::remove_dir_all(ruta).map_err(|e| format!("No se pudo eliminar la cuenta: {e}"))?; cuentas.retain(|c| c.id != id);
        crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&self.data.join(self.proveedor.archivo()), &serde_json::to_vec(&cuentas).map_err(|e| e.to_string())?)
    }
}

fn huella_codex(ruta: &Path) -> Option<String> {
    const LIMITE_AUTH: u64 = 256 * 1024;
    let ruta = ruta.join("auth.json");
    let metadata = fs::symlink_metadata(&ruta).ok()?;
    if !metadata.is_file() || metadata.len() > LIMITE_AUTH { return None; }
    let mut bytes = Vec::new();
    fs::File::open(ruta).ok()?.take(LIMITE_AUTH + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > LIMITE_AUTH { return None; }
    let auth: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    let campo = |ruta| auth.pointer(ruta).and_then(serde_json::Value::as_str).filter(|s| !s.trim().is_empty());
    let hash = |tipo, id| crate::contracts::sha256_hex(&format!("{tipo}:{id}"));
    if let Some(id) = campo("/tokens/account_id").or_else(|| campo("/account_id")) {
        return Some(hash("account_id", id));
    }

    let token = campo("/tokens/id_token").or_else(|| campo("/id_token"))?;
    let (_, resto) = token.split_once('.')?;
    let (carga, _) = resto.split_once('.')?;
    let carga = URL_SAFE_NO_PAD.decode(carga).ok()?;
    let datos: serde_json::Value = serde_json::from_slice(&carga).ok()?;
    for (tipo, campo) in [
        ("account_id", "/https:~1~1api.openai.com~1auth/chatgpt_account_id"),
        ("sub", "/sub"),
        ("email", "/email"),
    ] {
        if let Some(id) = datos.pointer(campo).and_then(serde_json::Value::as_str).filter(|s| !s.trim().is_empty()) {
            return Some(if tipo == "email" { hash(tipo, &id.trim().to_ascii_lowercase()) } else { hash(tipo, id) });
        }
    }
    None
}

fn crear_privado(ruta: &Path) -> Result<(), String> {
    #[cfg(unix)]
    { use std::os::unix::fs::DirBuilderExt; let mut b = fs::DirBuilder::new(); b.mode(0o700); b.create(ruta).map_err(|e| e.to_string()) }
    #[cfg(not(unix))]
    { fs::DirBuilder::new().create(ruta).map_err(|e| e.to_string()) }
}

#[cfg(test)]
mod tests;
