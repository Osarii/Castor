use crate::{agents::RolAgente, isolation::{ModoAislamiento, SolicitudAislada}};
use serde::{Deserialize, Serialize};
use std::{path::{Path, PathBuf}, sync::OnceLock};

#[derive(Clone, Serialize, Deserialize)]
pub struct Personalizado {
    pub ejecutable: PathBuf,
    pub argumentos: Vec<String>,
    /// Ausente: solo terminal. Cadena vacía: stdout. Con / inicial: JSON Pointer.
    pub salida: Option<String>,
}

static PERFIL: OnceLock<PathBuf> = OnceLock::new();
pub fn conectar(data: &Path) { let _ = PERFIL.set(data.join("agente-personalizado.json")); }

pub fn leer() -> Result<Option<Personalizado>, String> {
    let Some(ruta) = PERFIL.get() else { return Ok(None) };
    match std::fs::read(ruta) {
        Ok(bytes) => serde_json::from_slice(&bytes).map(Some).map_err(|_| "Perfil de agente personalizado inválido".into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

pub fn guardar(perfil: Option<Personalizado>) -> Result<(), String> {
    let ruta = PERFIL.get().ok_or("Registro de agente personalizado no disponible")?;
    let Some(perfil) = perfil else {
        return match std::fs::remove_file(ruta) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        };
    };
    perfil.validar()?;
    crate::datos_locales::crear_directorio(ruta.parent().ok_or("Carpeta de registro inválida")?)
        .map_err(|e| e.to_string())?;
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(ruta, &serde_json::to_vec(&perfil).map_err(|e| e.to_string())?)
}

impl Personalizado {
    fn validar(&self) -> Result<(), String> {
        if !self.ejecutable.is_absolute() || !crate::objetivo_proveedores::es_archivo_ejecutable(&self.ejecutable) {
            return Err("Selecciona la ruta absoluta a un archivo ejecutable.".into());
        }
        if self.argumentos.len() > 64 || self.argumentos.iter().any(|a| a.len() > 8192 || a.contains('\0')) {
            return Err("Usa hasta 64 argumentos de hasta 8192 bytes.".into());
        }
        if let Some(salida) = &self.salida {
            if !self.argumentos.iter().any(|a| a.contains("{prompt}")) {
                return Err("El modo sin interacción requiere {prompt} en los argumentos.".into());
            }
            if !salida.is_empty() && (!salida.starts_with('/') || salida.len() > 256) {
                return Err("Usa un JSON Pointer que empiece con /, o deja el campo vacío para leer stdout.".into());
            }
        }
        Ok(())
    }

    pub fn preparar(&self, cwd: &Path, prompt: &str) -> Result<(PathBuf, Vec<String>), String> {
        self.validar()?;
        let cwd = cwd.to_str().ok_or("Ruta del repositorio inválida")?;
        let argumentos = self.argumentos.iter().map(|a| {
            let mut salida = String::new();
            let mut restante = a.as_str();
            while let Some(i) = restante.find('{') {
                salida.push_str(&restante[..i]);
                restante = &restante[i..];
                if let Some(cola) = restante.strip_prefix("{prompt}") {
                    salida.push_str(prompt); restante = cola;
                } else if let Some(cola) = restante.strip_prefix("{cwd}") {
                    salida.push_str(cwd); restante = cola;
                } else { salida.push('{'); restante = &restante[1..]; }
            }
            salida.push_str(restante);
            salida
        }).collect();
        Ok((self.ejecutable.clone(), argumentos))
    }

}

pub fn extraer(salida: Option<&str>, stdout: &str) -> Result<String, String> {
        match salida {
            Some("") => Ok(stdout.into()),
            Some(puntero) => serde_json::from_str::<serde_json::Value>(stdout).ok()
                .and_then(|v| v.pointer(puntero).and_then(serde_json::Value::as_str).map(str::to_owned))
                .ok_or("El JSON del agente no tiene texto en la ruta configurada.".into()),
            None => Err("Este agente está configurado solo para terminal.".into()),
        }
}

pub(crate) fn solicitud(cwd: &Path, rol: RolAgente, prompt: &str) -> Result<SolicitudAislada, String> {
    let perfil = leer()?.filter(|p| p.salida.is_some()).ok_or("Configura el agente personalizado sin interacción en Ajustes.")?;
    let (programa, args) = perfil.preparar(cwd, prompt)?;
    Ok(SolicitudAislada {
        limpiar_descendientes: false,
        programa: programa.to_string_lossy().into_owned(), args, cwd: cwd.into(), lectura_rx: vec![cwd.into()],
        escritura_rw: (rol == RolAgente::Implementacion).then(|| cwd.into()).into_iter().collect(),
        denegadas: vec![], permitir_red: true, modo: ModoAislamiento::ContenedorEstricto, permitir_llavero_agy: false,
        env: vec![("QUIMERA_SALIDA_JSON".into(), perfil.salida.unwrap_or_default())], timeout_ms: None, silence_timeout_ms: None,
    })
}

#[cfg(unix)]
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sustituye_por_argumento_sin_shell_y_lee_el_campo_exacto() {
        let perfil = Personalizado {
            ejecutable: "/bin/sh".into(),
            argumentos: vec!["{prompt}".into(), "dir={cwd}".into()],
            salida: Some("/salida/texto".into()),
        };
        let (_, args) = perfil.preparar(Path::new("/tmp/carpeta con espacio"), "hola {cwd}; texto").unwrap();
        assert_eq!(args, ["hola {cwd}; texto", "dir=/tmp/carpeta con espacio"]);
        assert_eq!(extraer(perfil.salida.as_deref(), r#"{"salida":{"texto":"respuesta"}}"#).unwrap(), "respuesta");
        assert!(extraer(perfil.salida.as_deref(), r#"{"respuesta":"no coincide"}"#).is_err());
    }
}
