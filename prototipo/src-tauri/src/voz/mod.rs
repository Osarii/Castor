mod modelos;
mod motor;

use modelos::{Modelo, carpeta, descargar, instalado};
use motor::{Cache, MAX_MUESTRAS, Transcripcion, transcribir};
use serde::{Deserialize, Serialize};
use std::{
    borrow::Cow,
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{
    AppHandle, Manager, State,
    ipc::{Channel, InvokeBody, Request},
};

#[derive(Default)]
pub struct Voz {
    cache: Arc<Mutex<Option<Cache>>>,
    descarga: tokio::sync::Mutex<()>,
}

pub fn iniciar_expiracion(app: &AppHandle) {
    let cache = app.state::<Voz>().cache.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            let anterior = cache.try_lock().ok().and_then(|mut cache| {
                if cache.as_ref().is_some_and(Cache::vencido) {
                    cache.take()
                } else {
                    None
                }
            });
            if let Some(anterior) = anterior {
                let _ = tauri::async_runtime::spawn_blocking(move || drop(anterior)).await;
            }
        }
    });
}

#[derive(Serialize)]
pub struct EstadoVoz {
    activo: Modelo,
    instalado: bool,
    bytes: u64,
}

#[tauri::command]
pub async fn voz_estado(app: AppHandle, modelo: Modelo) -> Result<EstadoVoz, String> {
    let ruta = carpeta(&app)?.join(modelo.archivo());
    Ok(EstadoVoz {
        activo: modelo,
        instalado: instalado(&ruta, modelo),
        bytes: modelo.bytes(),
    })
}

#[tauri::command]
pub async fn voz_descargar_modelo(
    app: AppHandle,
    voz: State<'_, Voz>,
    modelo: Modelo,
    progreso: Channel<u64>,
) -> Result<(), String> {
    let _descarga = voz
        .descarga
        .try_lock()
        .map_err(|_| "Ya hay una descarga de voz en curso.")?;
    descargar(&carpeta(&app)?, modelo, |bytes| {
        let _ = progreso.send(bytes);
    })
    .await
}

#[tauri::command]
pub async fn transcribir_audio(
    app: AppHandle,
    voz: State<'_, Voz>,
    solicitud: Request<'_>,
) -> Result<Transcripcion, String> {
    let bytes = bytes_pcm(solicitud.body())?.into_owned();
    let modelo = match solicitud
        .headers()
        .get("x-quimera-voz")
        .and_then(|v| v.to_str().ok())
    {
        Some("rapido") => Modelo::Rapido,
        Some("preciso") | None => Modelo::Preciso,
        _ => return Err("Modelo de voz desconocido.".into()),
    };
    let ruta = carpeta(&app)?.join(modelo.archivo());
    let cache = voz.cache.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let pcm_16k_mono: Vec<f32> = bytes
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        transcribir(
            &ruta,
            modelo,
            &pcm_16k_mono,
            |ruta: &std::path::Path, recortado: &[f32]| {
                let mut cache = cache
                    .lock()
                    .map_err(|_| "No se pudo acceder al motor de voz.")?;
                Cache::usar(&mut cache, ruta, recortado)
            },
        )
    })
    .await
    .map_err(|_| "No se pudo completar la transcripción.")?
}

fn bytes_pcm(cuerpo: &InvokeBody) -> Result<Cow<'_, [u8]>, String> {
    let longitud = match cuerpo {
        InvokeBody::Raw(bytes) => bytes.len(),
        InvokeBody::Json(valor) => valor
            .as_array()
            .map(Vec::len)
            .ok_or("Se esperaba audio PCM mono de 16 kHz.")?,
    };
    if longitud > MAX_MUESTRAS * 4 || longitud % 4 != 0 {
        return Err("El audio debe ser PCM de hasta 60 segundos.".into());
    }
    match cuerpo {
        InvokeBody::Raw(bytes) => Ok(Cow::Borrowed(bytes)),
        // Si WebKit usa postMessage para IPC, Tauri serializa Uint8Array como JSON.
        InvokeBody::Json(valor) => Vec::<u8>::deserialize(valor)
            .map(Cow::Owned)
            .map_err(|_| "El audio contiene bytes PCM inválidos.".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn acepta_binario_y_post_message_de_webkit() {
        let muestra = 0.5_f32.to_le_bytes();
        assert_eq!(
            bytes_pcm(&InvokeBody::Raw(muestra.to_vec()))
                .unwrap()
                .as_ref(),
            muestra
        );
        assert_eq!(
            bytes_pcm(&InvokeBody::Json(json!(muestra)))
                .unwrap()
                .as_ref(),
            muestra
        );
        assert!(bytes_pcm(&InvokeBody::Json(json!([0, 0, 0, 256]))).is_err());
        assert!(bytes_pcm(&InvokeBody::Raw(vec![0; 3])).is_err());
        assert!(bytes_pcm(&InvokeBody::Raw(vec![0; MAX_MUESTRAS * 4 + 4])).is_err());
    }
}
