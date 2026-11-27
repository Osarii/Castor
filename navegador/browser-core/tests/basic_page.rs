use quimera_browser_core::{
    basic_page::{BasicPageError, load_basic_page},
    extraction::ExtractionLimits,
    network::{AllowAll, NetworkClient, NetworkLimits},
};
use flate2::{Compression, write::GzEncoder};
use std::io::Write;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_util::sync::CancellationToken;

async fn serve_once(response: &'static str) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/docs/page", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 1024];
        let _ = socket.read(&mut request).await;
        socket.write_all(response.as_bytes()).await.unwrap();
    });
    url
}

async fn load(
    response: &'static str,
) -> Result<quimera_browser_core::basic_page::BasicPage, BasicPageError> {
    let url = serve_once(response).await;
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    load_basic_page(
        &client,
        &url,
        &AllowAll,
        &CancellationToken::new(),
        &ExtractionLimits::default(),
    )
    .await
}

#[tokio::test]
async fn red_a_extraccion_con_enlace_relativo() {
    let page = load("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<title>Prueba</title><main>Hola &amp; mundo<a href='../otra'>Siguiente</a></main>").await.unwrap();
    assert_eq!(page.title, "Prueba");
    assert!(page.text.contains("Hola & mundo"));
    assert!(page.links[0].url.as_str().ends_with("/otra"));
    assert_eq!(page.links[0].label, "Siguiente");
}

#[tokio::test]
async fn tipo_no_html_no_se_interpreta() {
    let result = load(
        "HTTP/1.1 200 OK\r\nContent-Type: application/octet-stream\r\nContent-Length: 2\r\n\r\n{}",
    )
    .await;
    assert!(matches!(
        result,
        Err(BasicPageError::UnsupportedContentType(_))
    ));
}

#[tokio::test]
async fn estado_de_error_no_se_interpreta() {
    let result =
        load("HTTP/1.1 404 Not Found\r\nContent-Type: text/html\r\nContent-Length: 3\r\n\r\nno!")
            .await;
    assert!(matches!(result, Err(BasicPageError::HttpStatus(status)) if status.as_u16() == 404));
}

#[tokio::test]
async fn html_comprimido_se_descomprime_con_limite() {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder
        .write_all(b"<title>Gzip</title><p>Contenido comprimido</p>")
        .unwrap();
    let body = encoder.finish().unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 1024];
        let _ = socket.read(&mut request).await;
        socket.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Encoding: gzip\r\nContent-Length: {}\r\n\r\n", body.len()).as_bytes()).await.unwrap();
        socket.write_all(&body).await.unwrap();
    });
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let page = load_basic_page(
        &client,
        &url,
        &AllowAll,
        &CancellationToken::new(),
        &ExtractionLimits::default(),
    )
    .await
    .unwrap();
    assert_eq!(page.title, "Gzip");
    assert!(page.text.contains("Contenido comprimido"));
}

#[tokio::test]
#[ignore = "requiere Internet; ejecutar expresamente para prueba real del flujo completo"]
async fn https_real_hasta_titulo_y_texto() {
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let page = load_basic_page(
        &client,
        "https://example.org/",
        &AllowAll,
        &CancellationToken::new(),
        &ExtractionLimits::default(),
    )
    .await
    .unwrap();
    assert_eq!(page.url.scheme(), "https");
    assert!(page.title.contains("Example"), "{}", page.title);
    assert!(!page.text.is_empty());
}
