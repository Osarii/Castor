//! Metadatos y rutas de cuentas: nunca se lee auth.json.
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

pub const PREDETERMINADA: &str = "predeterminada";
static MUTACIONES: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct MetadatosCuenta {
    pub id: String,
    pub nombre: String,
    pub creada: String,
}

pub struct AlmacenCuentas {
    data: PathBuf,
    predeterminada: PathBuf,
}

pub fn validar_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.len() > 32
        || id.starts_with('-')
        || id.ends_with('-')
        || !id
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
    {
        return Err(
            "ID de cuenta inválido: use entre 1 y 32 caracteres a-z, 0-9 y guiones interiores"
                .into(),
        );
    }
    Ok(())
}

impl AlmacenCuentas {
    pub fn nuevo(data: &Path, home: &Path) -> Self {
        Self {
            data: data.to_path_buf(),
            predeterminada: home.join(".codex"),
        }
    }

    pub fn listar(&self) -> Result<Vec<MetadatosCuenta>, String> {
        let cuentas: Vec<MetadatosCuenta> = match fs::read(self.data.join("cuentas_codex.json")) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .map_err(|_| "Metadatos de cuentas Codex inválidos")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(format!("No se pudieron leer las cuentas Codex: {e}")),
        };
        let mut ids = std::collections::HashSet::new();
        for cuenta in &cuentas {
            validar_id(&cuenta.id)?;
            if cuenta.id == PREDETERMINADA || !ids.insert(&cuenta.id) {
                return Err("Metadatos de cuentas Codex con ID reservado o duplicado".into());
            }
        }
        Ok(cuentas)
    }

    fn guardar(&self, cuentas: &[MetadatosCuenta]) -> Result<(), String> {
        self.escribir(
            "cuentas_codex.json",
            &serde_json::to_vec(cuentas).map_err(|e| e.to_string())?,
        )
    }

    fn escribir(&self, nombre: &str, bytes: &[u8]) -> Result<(), String> {
        crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&self.data.join(nombre), bytes)
    }

    fn raiz(&self) -> Result<PathBuf, String> {
        let data = fs::canonicalize(&self.data)
            .map_err(|e| format!("Directorio de cuentas no disponible: {e}"))?;
        let raiz = fs::canonicalize(data.join("cuentas-codex"))
            .map_err(|e| format!("Directorio de cuentas no disponible: {e}"))?;
        if raiz.parent() != Some(data.as_path())
            || fs::symlink_metadata(data.join("cuentas-codex"))
                .map_err(|e| e.to_string())?
                .file_type()
                .is_symlink()
        {
            return Err("Directorio de cuentas fuera del almacén o enlazado".into());
        }
        Ok(raiz)
    }

    pub fn ruta(&self, id: &str) -> Result<PathBuf, String> {
        validar_id(id)?;
        if id == PREDETERMINADA {
            return Ok(self.predeterminada.clone());
        }
        if !self.listar()?.iter().any(|c| c.id == id) {
            return Err("Cuenta Codex no encontrada".into());
        }
        let raiz = self.raiz()?;
        let entrada = raiz.join(id);
        if fs::symlink_metadata(&entrada)
            .map_err(|e| e.to_string())?
            .file_type()
            .is_symlink()
        {
            return Err("La cuenta Codex no puede ser un enlace simbólico".into());
        }
        let ruta = fs::canonicalize(entrada).map_err(|e| e.to_string())?;
        if ruta.parent() != Some(raiz.as_path()) || !ruta.is_dir() {
            return Err("Cuenta Codex fuera del almacén".into());
        }
        Ok(ruta)
    }

    pub fn crear(&self, nombre: &str) -> Result<MetadatosCuenta, String> {
        let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner());
        let nombre = nombre.trim();
        let id = nombre
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-")
            .to_ascii_lowercase();
        validar_id(&id)?;
        if id == PREDETERMINADA {
            return Err("El ID predeterminada está reservado".into());
        }
        let mut cuentas = self.listar()?;
        if cuentas.iter().any(|c| c.id == id) {
            return Err(format!("Ya existe una cuenta Codex con el ID '{id}'"));
        }
        fs::create_dir_all(&self.data).map_err(|e| e.to_string())?;
        let root = self.data.join("cuentas-codex");
        if !root.exists() {
            crear_privado(&root)?;
        }
        let raiz = self.raiz()?;
        let ruta = raiz.join(&id);
        crear_privado(&ruta)
            .map_err(|e| format!("No se pudo crear la cuenta (la carpeta puede existir): {e}"))?;
        let cuenta = MetadatosCuenta {
            id,
            nombre: nombre.into(),
            creada: crate::objetivos::tiempo_actual_rfc3339(),
        };
        cuentas.push(cuenta.clone());
        if let Err(e) = self.guardar(&cuentas) {
            let _ = fs::remove_dir(&ruta);
            return Err(e);
        }
        Ok(cuenta)
    }

    pub fn elegida(&self) -> Result<Option<String>, String> {
        match fs::read(self.data.join("cuentas_codex_elegida.json")) {
            Ok(bytes) => {
                let id: Option<String> = serde_json::from_slice(&bytes)
                    .map_err(|_| "Selección de cuenta Codex inválida")?;
                if let Some(id) = &id {
                    self.ruta(id)?;
                }
                Ok(id)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("No se pudo leer la cuenta Codex elegida: {e}")),
        }
    }

    pub fn elegir(&self, id: &str) -> Result<(), String> {
        let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner());
        self.ruta(id)?;
        self.escribir(
            "cuentas_codex_elegida.json",
            &serde_json::to_vec(id).map_err(|e| e.to_string())?,
        )
    }

    pub fn eliminar(&self, id: &str) -> Result<(), String> {
        let _guard = MUTACIONES.lock().unwrap_or_else(|e| e.into_inner());
        validar_id(id)?;
        if id == PREDETERMINADA {
            return Err("La cuenta predeterminada no se puede eliminar".into());
        }
        let ruta = self.ruta(id)?;
        let mut cuentas = self.listar()?;
        if self.elegida()?.as_deref() == Some(id) {
            self.escribir("cuentas_codex_elegida.json", b"null")?;
        }
        fs::remove_dir_all(ruta)
            .map_err(|e| format!("No se pudo eliminar la cuenta Codex: {e}"))?;
        cuentas.retain(|c| c.id != id);
        self.guardar(&cuentas)
    }
}

fn crear_privado(ruta: &Path) -> Result<(), String> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(ruta).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests;
