use std::time::Duration;

use quimera_browser_core::{
    network::{NetworkClient, NetworkError, NetworkLimits},
    privacy::{HostBlocklist, ListError},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_util::sync::CancellationToken;
use url::Url;

#[test]
fn lista_embebida_real_es_acotada() {
    let list = HostBlocklist::embedded().unwrap();
    assert!((2_500..=5_000).contains(&list.rule_count()));
}

#[test]
fn lista_danada_o_excesiva_se_rechaza() {
    assert!(matches!(HostBlocklist::parse(""), Err(ListError::Empty)));
    assert!(matches!(
        HostBlocklist::parse("0.0.0.0 good.example\nmalformed"),
        Err(ListError::InvalidLine(2))
    ));
    assert!(matches!(
        HostBlocklist::parse(&"x".repeat(205_000)),
        Err(ListError::TooLarge)
    ));
}

#[tokio::test]
async fn bloqueo_ocurre_antes_de_red_y_excepcion_es_reversible() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = Url::parse(&format!(
        "http://localhost:{}/",
        listener.local_addr().unwrap().port()
    ))
    .unwrap();
    let list = HostBlocklist::parse("0.0.0.0 localhost").unwrap();
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let result = client
        .get_document(url.as_str(), &list, &CancellationToken::new())
        .await;
    assert!(matches!(result, Err(NetworkError::Blocked(_))));
    assert_eq!(list.blocked_count(), 1);
    assert!(
        tokio::time::timeout(Duration::from_millis(50), listener.accept())
            .await
            .is_err()
    );

    list.set_exception(&url, true);
    assert!(list.has_exception(&url));
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0_u8; 1024];
        let _ = socket.read(&mut buffer).await;
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
            .await
            .unwrap();
    });
    let result = client
        .get_document(url.as_str(), &list, &CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(result.body, b"ok");
    server.await.unwrap();
    assert_eq!(list.blocked_count(), 1);
    list.set_exception(&url, false);
    assert!(!list.has_exception(&url));
}
