//! Protocolo acotado entre el host del navegador y un worker de contenido.
//!
//! Los frames son independientes de la UI y pueden transportarse a un proceso
//! aislado. No se debe enviar al worker un cliente de red ni acceso a políticas.
use std::{panic::AssertUnwindSafe, time::Duration};

use thiserror::Error;
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

const MAGIC: &[u8; 4] = b"LDCW";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 10;
pub const MAX_MESSAGE_BYTES: usize = 8 * 1024 * 1024;
pub const MAX_WORKER_CONCURRENCY: usize = 2;
pub const DEFAULT_WORKER_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MessageKind {
    Content = 1,
    Result = 2,
    Error = 3,
    Cancel = 4,
}

impl TryFrom<u8> for MessageKind {
    type Error = WorkerError;

    fn try_from(value: u8) -> Result<Self, WorkerError> {
        match value {
            1 => Ok(Self::Content),
            2 => Ok(Self::Result),
            3 => Ok(Self::Error),
            4 => Ok(Self::Cancel),
            _ => Err(WorkerError::Malformed("tipo de mensaje desconocido")),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub kind: MessageKind,
    pub payload: Vec<u8>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum WorkerError {
    #[error("mensaje remoto malformado: {0}")]
    Malformed(&'static str),
    #[error("mensaje supera el límite de {MAX_MESSAGE_BYTES} bytes")]
    TooLarge,
    #[error("worker falló")]
    WorkerFailed,
    #[error("worker agotó el tiempo permitido")]
    TimedOut,
    #[error("worker cancelado")]
    Cancelled,
}

/// Serializa un mensaje con longitud declarada y validada antes de reservar memoria.
pub fn encode_message(message: &Message) -> Result<Vec<u8>, WorkerError> {
    if message.payload.len() > MAX_MESSAGE_BYTES {
        return Err(WorkerError::TooLarge);
    }
    let length = u32::try_from(message.payload.len()).map_err(|_| WorkerError::TooLarge)?;
    let mut frame = Vec::with_capacity(HEADER_LEN + message.payload.len());
    frame.extend_from_slice(MAGIC);
    frame.push(VERSION);
    frame.push(message.kind as u8);
    frame.extend_from_slice(&length.to_be_bytes());
    frame.extend_from_slice(&message.payload);
    Ok(frame)
}

/// Decodifica exactamente un frame; rechaza truncamiento, datos sobrantes y tipos inválidos.
pub fn decode_message(frame: &[u8]) -> Result<Message, WorkerError> {
    if frame.len() < HEADER_LEN {
        return Err(WorkerError::Malformed("cabecera incompleta"));
    }
    if &frame[..4] != MAGIC {
        return Err(WorkerError::Malformed("firma incorrecta"));
    }
    if frame[4] != VERSION {
        return Err(WorkerError::Malformed("versión no admitida"));
    }
    let kind = MessageKind::try_from(frame[5])?;
    let length = u32::from_be_bytes([frame[6], frame[7], frame[8], frame[9]]) as usize;
    if length > MAX_MESSAGE_BYTES {
        return Err(WorkerError::TooLarge);
    }
    if frame.len() != HEADER_LEN + length {
        return Err(WorkerError::Malformed("longitud declarada no coincide"));
    }
    if matches!(kind, MessageKind::Cancel) && length != 0 {
        return Err(WorkerError::Malformed("cancelación con payload"));
    }
    Ok(Message {
        kind,
        payload: frame[HEADER_LEN..].to_vec(),
    })
}

/// Implementación sustituible por transporte a proceso aislado.
/// Solo recibe frames acotados y no tiene acceso implícito a la red del host.
pub trait ContentWorker: Send + Sync + 'static {
    fn process(
        &self,
        request_frame: Vec<u8>,
        cancellation: CancellationToken,
    ) -> Result<Vec<u8>, WorkerError>;
}

/// Ejecuta el worker fuera del hilo async, con concurrencia, duración y cancelación acotadas.
/// Pánicos del worker se convierten en error local y nunca desenrollan hasta el host.
pub async fn run_worker(
    worker: std::sync::Arc<dyn ContentWorker>,
    request: Message,
    cancellation: &CancellationToken,
    timeout: Duration,
) -> Result<Message, WorkerError> {
    use std::sync::OnceLock;
    static SLOTS: OnceLock<Semaphore> = OnceLock::new();
    let slots = SLOTS.get_or_init(|| Semaphore::new(MAX_WORKER_CONCURRENCY));
    let permit = tokio::select! {
        _ = cancellation.cancelled() => return Err(WorkerError::Cancelled),
        result = slots.acquire() => result.map_err(|_| WorkerError::WorkerFailed)?,
    };
    let request_frame = encode_message(&request)?;
    let worker_cancellation = cancellation.clone();
    let (sender, receiver) = tokio::sync::oneshot::channel();
    std::thread::Builder::new()
        .name("quimera-content-worker".into())
        .spawn(move || {
            let _permit = permit;
            let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
                worker.process(request_frame, worker_cancellation)
            }))
            .unwrap_or(Err(WorkerError::WorkerFailed))
            .and_then(|frame| decode_message(&frame))
            .and_then(|message| match message.kind {
                MessageKind::Result => Ok(message),
                MessageKind::Error => Err(WorkerError::WorkerFailed),
                MessageKind::Cancel => Err(WorkerError::Cancelled),
                MessageKind::Content => Err(WorkerError::Malformed("tipo de respuesta inválido")),
            });
            let _ = sender.send(result);
        })
        .map_err(|_| WorkerError::WorkerFailed)?;
    tokio::select! {
        _ = cancellation.cancelled() => Err(WorkerError::Cancelled),
        result = tokio::time::timeout(timeout, receiver) => {
            result.map_err(|_| WorkerError::TimedOut)?.map_err(|_| WorkerError::WorkerFailed)?
        }
    }
}
