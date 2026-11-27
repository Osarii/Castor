use std::{sync::Arc, time::Duration};

use quimera_browser_core::content_worker::{
    ContentWorker, MAX_MESSAGE_BYTES, Message, MessageKind, WorkerError, decode_message,
    encode_message, run_worker,
};
use tokio_util::sync::CancellationToken;

struct Echo;

impl ContentWorker for Echo {
    fn process(
        &self,
        frame: Vec<u8>,
        cancellation: CancellationToken,
    ) -> Result<Vec<u8>, WorkerError> {
        if cancellation.is_cancelled() {
            return Err(WorkerError::Cancelled);
        }
        let mut message = decode_message(&frame)?;
        message.kind = MessageKind::Result;
        encode_message(&message)
    }
}

struct PanicWorker;

impl ContentWorker for PanicWorker {
    fn process(
        &self,
        _frame: Vec<u8>,
        _cancellation: CancellationToken,
    ) -> Result<Vec<u8>, WorkerError> {
        panic!("worker aislado falló")
    }
}

#[test]
fn worker_mensaje_malformado_no_afecta_host() {
    let malformed = [b'B', b'A', b'D', b'!', 1, 1, 0, 0, 0, 0];
    assert!(matches!(
        decode_message(&malformed),
        Err(WorkerError::Malformed(_))
    ));
    // El host continúa procesando solicitudes válidas después del rechazo.
    let valid = Message {
        kind: MessageKind::Content,
        payload: b"<p>ok</p>".to_vec(),
    };
    assert_eq!(
        decode_message(&encode_message(&valid).unwrap()).unwrap(),
        valid
    );
}

#[test]
fn limita_payload_y_rechaza_tipos_desconocidos() {
    let too_large = Message {
        kind: MessageKind::Content,
        payload: vec![0; MAX_MESSAGE_BYTES + 1],
    };
    assert_eq!(encode_message(&too_large), Err(WorkerError::TooLarge));
    let mut unknown = encode_message(&Message {
        kind: MessageKind::Content,
        payload: vec![],
    })
    .unwrap();
    unknown[5] = 99;
    assert_eq!(
        decode_message(&unknown),
        Err(WorkerError::Malformed("tipo de mensaje desconocido"))
    );
}

#[tokio::test]
async fn cierre_por_cancelacion_y_error_de_worker_no_tumban_host() {
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    let request = Message {
        kind: MessageKind::Content,
        payload: vec![],
    };
    assert_eq!(
        run_worker(Arc::new(Echo), request, &cancelled, Duration::from_secs(1)).await,
        Err(WorkerError::Cancelled)
    );

    let result = run_worker(
        Arc::new(PanicWorker),
        Message {
            kind: MessageKind::Content,
            payload: vec![],
        },
        &CancellationToken::new(),
        Duration::from_secs(1),
    )
    .await;
    assert_eq!(result, Err(WorkerError::WorkerFailed));
    assert_eq!(2 + 2, 4);
}

#[tokio::test]
async fn worker_responde_con_frame_validado() {
    let result = run_worker(
        Arc::new(Echo),
        Message {
            kind: MessageKind::Content,
            payload: b"texto".to_vec(),
        },
        &CancellationToken::new(),
        Duration::from_secs(1),
    )
    .await
    .unwrap();
    assert_eq!(result.kind, MessageKind::Result);
    assert_eq!(result.payload, b"texto");
}
