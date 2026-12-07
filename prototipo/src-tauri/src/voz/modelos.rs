use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::AppHandle;
use tokio::io::AsyncWriteExt;

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Modelo {
    Preciso,
    Rapido,
}

const ORIGEN: &str = "https://huggingface.co/ggerganov/whisper.cpp/resolve/main";

impl Modelo {
    pub fn archivo(self) -> &'static str {
        match self {
            Self::Preciso => "ggml-small-q5_1.bin",
            Self::Rapido => "ggml-base-q5_1.bin",
        }
    }

    pub fn bytes(self) -> u64 {
        match self {
            Self::Preciso => 190_085_487,
            Self::Rapido => 59_707_625,
        }
    }

    fn sha256(self) -> &'static str {
        match self {
            Self::Preciso => "ae85e4a935d7a567bd102fe55afc16bb595bdb618e11b2fc7591bc08120411bb",
            Self::Rapido => "422f1ae452ade6f30a004d7e5c6a43195e4433bc370bf23fac9cc591f01a8898",
        }
    }
}

pub fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(crate::rutas_datos::directorio_datos(app)?
        .join("voz")
        .join("modelos"))
}

pub fn instalado(ruta: &Path, modelo: Modelo) -> bool {
    ruta.metadata()
        .is_ok_and(|m| m.is_file() && m.len() == modelo.bytes())
}

struct Temporal(PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

async fn instalar(
    temporal: &Path,
    destino: &Path,
    hash: Sha256,
    esperado: &str,
) -> Result<(), String> {
    if format!("{:x}", hash.finalize()) != esperado {
        return Err("El modelo descargado no coincide con su SHA-256 y se descartó.".into());
    }
    // En Windows un renombrado puede fallar si existe un archivo incompleto.
    if cfg!(windows) && destino.is_file() {
        tokio::fs::remove_file(destino).await.map_err(error_disco)?;
    }
    tokio::fs::rename(temporal, destino)
        .await
        .map_err(error_disco)
}

fn error_disco(error: std::io::Error) -> String {
    format!("No se pudo guardar el modelo de voz: {error}")
}

pub async fn descargar(
    carpeta: &Path,
    modelo: Modelo,
    progreso: impl Fn(u64),
) -> Result<(), String> {
    let destino = carpeta.join(modelo.archivo());
    if instalado(&destino, modelo) {
        progreso(modelo.bytes());
        return Ok(());
    }
    tokio::fs::create_dir_all(carpeta)
        .await
        .map_err(error_disco)?;

    // La copia de desarrollo pasa por la misma verificación que una descarga.
    #[cfg(debug_assertions)]
    let mut local = match std::env::var_os("HOME") {
        Some(casa) => tokio::fs::File::open(
            PathBuf::from(casa)
                .join("Documents/Quimera_noche/modelos-whisper")
                .join(modelo.archivo()),
        )
        .await
        .ok(),
        None => None,
    };
    #[cfg(not(debug_assertions))]
    let mut local: Option<tokio::fs::File> = None;
    let mut remoto = if local.is_none() {
        let cliente = reqwest::Client::builder()
            .timeout(Duration::from_secs(900))
            .build()
            .map_err(|_| "No se pudo preparar la descarga del modelo.")?;
        Some(cliente.get(format!("{ORIGEN}/{}", modelo.archivo())).send().await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|_| "No se pudo descargar el modelo de voz. Revisa la conexión e inténtalo de nuevo.")?)
    } else {
        None
    };

    let temporal = Temporal(carpeta.join(format!(".{}.part", uuid::Uuid::new_v4())));
    let mut archivo = tokio::fs::File::create_new(&temporal.0)
        .await
        .map_err(error_disco)?;
    let mut buffer = vec![0; 128 * 1024];
    let mut hash = Sha256::new();
    let mut recibidos = 0;
    let mut ultimo_progreso = 0;
    loop {
        let bloque = if let Some(ref mut respuesta) = remoto {
            match respuesta
                .chunk()
                .await
                .map_err(|_| "Se interrumpió la descarga del modelo de voz.")?
            {
                Some(bloque) => bloque,
                None => break,
            }
        } else {
            use tokio::io::AsyncReadExt;
            let n = local
                .as_mut()
                .expect("origen local")
                .read(&mut buffer)
                .await
                .map_err(error_disco)?;
            if n == 0 {
                break;
            }
            buffer[..n].to_vec().into()
        };
        recibidos += bloque.len() as u64;
        if recibidos > modelo.bytes() {
            return Err(
                "El tamaño del modelo de voz no coincide con el esperado y se descartó.".into(),
            );
        }
        hash.update(&bloque);
        archivo.write_all(&bloque).await.map_err(error_disco)?;
        if recibidos - ultimo_progreso >= modelo.bytes() / 100 {
            ultimo_progreso = recibidos;
            progreso(recibidos);
        }
    }
    archivo.sync_all().await.map_err(error_disco)?;
    drop(archivo);
    instalar(&temporal.0, &destino, hash, modelo.sha256()).await?;
    progreso(recibidos);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechaza_sha_incorrecto_y_elimina_el_temporal() {
        let ruta = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let destino = ruta.with_extension("bin");
        std::fs::write(&ruta, b"datos de prueba").unwrap();
        let temporal = Temporal(ruta.clone());
        let mut hash = Sha256::new();
        hash.update(b"datos de prueba");
        let resultado = tauri::async_runtime::block_on(instalar(
            &ruta,
            &destino,
            hash,
            Modelo::Preciso.sha256(),
        ));
        assert!(resultado.unwrap_err().contains("SHA-256"));
        drop(temporal);
        assert!(!ruta.exists());
        assert!(!destino.exists());
    }
}
