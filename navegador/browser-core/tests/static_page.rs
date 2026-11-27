use quimera_browser_core::{
    basic_page::load_static_page,
    layout::PaintKind,
    network::{
        AllowAll, NetworkClient, NetworkLimits, PolicyDecision, RequestContext, RequestPolicy,
    },
};
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_util::sync::CancellationToken;

struct BlockImage;
impl RequestPolicy for BlockImage {
    fn decide(&self, context: &RequestContext<'_>) -> PolicyDecision {
        if context.url.path() == "/blocked.png" {
            PolicyDecision::Block {
                reason: "bloqueado para prueba".into(),
            }
        } else {
            PolicyDecision::Allow
        }
    }
}

#[tokio::test]
async fn subrecurso_bloqueado_no_llega_a_red() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = hits.clone();
    let server = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request = [0; 2048];
            let size = socket.read(&mut request).await.unwrap_or(0);
            let path = String::from_utf8_lossy(&request[..size])
                .split_whitespace()
                .nth(1)
                .unwrap_or("/")
                .to_owned();
            counter.fetch_add(1, Ordering::SeqCst);
            let body = if path == "/page" {
                "<img src='/blocked.png'>"
            } else {
                "png"
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let result = load_static_page(
        &client,
        &format!("{base}/page"),
        &BlockImage,
        &CancellationToken::new(),
        600.0,
    )
    .await;
    assert!(result.is_err());
    assert_eq!(hits.load(Ordering::SeqCst), 1);
    server.abort();
}

#[tokio::test]
async fn documento_http_se_convierte_en_cajas_visuales() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/pagina", listener.local_addr().unwrap());
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut request = [0_u8; 1024];
        let _ = socket.read(&mut request).await;
        socket.write_all(b"HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nConnection: close\r\n\r\n<title>Pagina</title><style>p { color: #123456; background-color: #abcdef }</style><p>Hola desde Lodge</p><script>secreto</script>").await.unwrap();
    });
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let page = load_static_page(&client, &url, &AllowAll, &CancellationToken::new(), 600.0)
        .await
        .unwrap();
    assert_eq!(page.basic.title, "Pagina");
    assert!(page.layout.height > 0.0);
    assert!(page.layout.boxes.iter().any(|item| matches!(&item.kind, PaintKind::Text { content, color, .. } if content == "Hola desde Lodge" && *color == quimera_browser_core::style::Color(0x12, 0x34, 0x56))));
    assert!(
        page.layout
            .boxes
            .iter()
            .any(|item| matches!(item.kind, PaintKind::Background(_)))
    );
    assert!(!page.layout.boxes.iter().any(
        |item| matches!(&item.kind, PaintKind::Text { content, .. } if content.contains("secreto"))
    ));
}
