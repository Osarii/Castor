use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use quimera_browser_core::network::{
    NetworkClient, NetworkError, NetworkLimits, PolicyDecision, RequestContext, RequestPolicy,
    parse_http_url, parse_navigation_input,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{ServerConfig, pki_types::PrivatePkcs8KeyDer},
};
use tokio_util::sync::CancellationToken;

#[derive(Default)]
struct RecordingPolicy {
    seen: Mutex<Vec<String>>,
    block_path: Option<&'static str>,
}

impl RequestPolicy for RecordingPolicy {
    fn decide(&self, context: &RequestContext<'_>) -> PolicyDecision {
        self.seen.lock().unwrap().push(context.url.path().into());
        if Some(context.url.path()) == self.block_path {
            PolicyDecision::Block {
                reason: "regla de prueba".into(),
            }
        } else {
            PolicyDecision::Allow
        }
    }
}

async fn test_server() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_in_task = hits.clone();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut buffer = [0_u8; 2048];
            let Ok(size) = stream.read(&mut buffer).await else {
                continue;
            };
            let request = String::from_utf8_lossy(&buffer[..size]);
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            hits_in_task.fetch_add(1, Ordering::SeqCst);
            let response = match path {
                "/redirect" => {
                    "HTTP/1.1 302 Found\r\nLocation: /ok\r\nContent-Length: 0\r\n\r\n".to_owned()
                }
                "/redirect-credentials" => "HTTP/1.1 302 Found\r\nLocation: http://user:secret@127.0.0.1/ok\r\nContent-Length: 0\r\n\r\n".to_owned(),
                "/loop" => {
                    "HTTP/1.1 302 Found\r\nLocation: /loop\r\nContent-Length: 0\r\n\r\n".to_owned()
                }
                "/large" => "HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\n".to_owned(),
                "/stream-large" => format!(
                    "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n{}",
                    "x".repeat(100)
                ),
                "/slow" => {
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok".to_owned()
                }
                _ => "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 2\r\n\r\nok"
                    .to_owned(),
            };
            let _ = stream.write_all(response.as_bytes()).await;
        }
    });
    (format!("http://{addr}"), hits)
}

fn client() -> NetworkClient {
    NetworkClient::new(NetworkLimits::default()).unwrap()
}

#[test]
fn solo_http_y_https() {
    assert!(matches!(
        parse_http_url("file:///tmp/private"),
        Err(NetworkError::UnsupportedScheme)
    ));
    assert!(matches!(
        parse_http_url("data:text/html,abc"),
        Err(NetworkError::UnsupportedScheme)
    ));
    assert!(parse_http_url("https://example.org/").is_ok());
    for url in [
        "https://user:secret@example.org/",
        "https://user@example.org/",
    ] {
        assert!(matches!(
            parse_http_url(url),
            Err(NetworkError::UrlCredentials)
        ));
    }
}

#[test]
fn barra_de_direcciones_prefiere_https() {
    assert_eq!(
        parse_navigation_input(" example.org/docs ")
            .unwrap()
            .as_str(),
        "https://example.org/docs"
    );
    assert_eq!(
        parse_navigation_input("http://localhost:8080/")
            .unwrap()
            .scheme(),
        "http"
    );
    assert!(matches!(
        parse_navigation_input("file:///tmp/private"),
        Err(NetworkError::UnsupportedScheme)
    ));
}

#[tokio::test]
async fn envia_gpc_sin_referer() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0_u8; 2048];
        let size = socket.read(&mut buffer).await.unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
            .await
            .unwrap();
        String::from_utf8_lossy(&buffer[..size]).to_ascii_lowercase()
    });
    client()
        .get_document(&url, &RecordingPolicy::default(), &CancellationToken::new())
        .await
        .unwrap();
    let request = server.await.unwrap();
    assert!(request.contains("sec-gpc: 1\r\n"), "{request}");
    assert!(!request.contains("referer:"), "{request}");
}

#[tokio::test]
async fn cada_redirect_pasa_la_politica() {
    let (base, hits) = test_server().await;
    let policy = RecordingPolicy::default();
    let document = client()
        .get_document(
            &format!("{base}/redirect"),
            &policy,
            &CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(document.body, b"ok");
    assert_eq!(document.redirects, 1);
    assert_eq!(policy.seen.lock().unwrap().as_slice(), ["/redirect", "/ok"]);
    assert_eq!(hits.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn bloqueo_tras_redirect_no_toca_la_red() {
    let (base, hits) = test_server().await;
    let policy = RecordingPolicy {
        block_path: Some("/ok"),
        ..Default::default()
    };
    let result = client()
        .get_document(
            &format!("{base}/redirect"),
            &policy,
            &CancellationToken::new(),
        )
        .await;
    assert!(matches!(result, Err(NetworkError::Blocked(_))));
    assert_eq!(policy.seen.lock().unwrap().as_slice(), ["/redirect", "/ok"]);
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn credenciales_en_redirect_se_rechazan_antes_del_destino() {
    let (base, hits) = test_server().await;
    let result = client()
        .get_document(
            &format!("{base}/redirect-credentials"),
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await;
    assert!(matches!(result, Err(NetworkError::UrlCredentials)));
    assert_eq!(hits.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn credenciales_en_url_inicial_no_tocan_la_red() {
    let (base, hits) = test_server().await;
    let url = base.replacen("http://", "http://user:secret@", 1);
    let result = client()
        .get_document(&url, &RecordingPolicy::default(), &CancellationToken::new())
        .await;
    assert!(matches!(result, Err(NetworkError::UrlCredentials)));
    assert_eq!(hits.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn limita_cabecera_y_cuerpo_en_streaming() {
    let (base, _) = test_server().await;
    let limits = NetworkLimits {
        max_body_bytes: 8,
        ..Default::default()
    };
    let client = NetworkClient::new(limits).unwrap();
    for path in ["/large", "/stream-large"] {
        let result = client
            .get_document(
                &format!("{base}{path}"),
                &RecordingPolicy::default(),
                &CancellationToken::new(),
            )
            .await;
        assert!(
            matches!(result, Err(NetworkError::BodyTooLarge { limit: 8 })),
            "{path}: {result:?}"
        );
    }
}

#[tokio::test]
async fn corta_redirects_en_bucle() {
    let (base, hits) = test_server().await;
    let limits = NetworkLimits {
        max_redirects: 2,
        ..Default::default()
    };
    let client = NetworkClient::new(limits).unwrap();
    let result = client
        .get_document(
            &format!("{base}/loop"),
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await;
    assert!(matches!(result, Err(NetworkError::TooManyRedirects)));
    assert_eq!(hits.load(Ordering::SeqCst), 3);
}

#[tokio::test]
async fn cancelacion_interrumpe_espera() {
    let (base, _) = test_server().await;
    let cancel = CancellationToken::new();
    let to_cancel = cancel.clone();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(20)).await;
        to_cancel.cancel();
    });
    let result = client()
        .get_document(
            &format!("{base}/slow"),
            &RecordingPolicy::default(),
            &cancel,
        )
        .await;
    assert!(matches!(result, Err(NetworkError::Cancelled)));
}

#[tokio::test]
async fn formulario_envio_local_cancelable() {
    use quimera_browser_core::{
        dom::{DomLimits, parse_html},
        forms::prepare_submission,
    };
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/form", listener.local_addr().unwrap());
    let server_url = url.clone();
    let server = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buf = [0_u8; 4096];
        let n = socket.read(&mut buf).await.unwrap();
        let request = String::from_utf8_lossy(&buf[..n]).to_string();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nok")
            .await
            .unwrap();
        request
    });
    use quimera_browser_core::dom::NodeKind;
    let doc = parse_html(
        format!("<form method=post action='{url}'><input name=q value=hola></form>").as_bytes(),
        None,
        parse_http_url(&server_url).unwrap(),
        &DomLimits::default(),
    )
    .unwrap();
    let mut stack = vec![doc.root()];
    let mut form = None;
    while let Some(id) = stack.pop() {
        if matches!(&doc.node(id).unwrap().kind, NodeKind::Element{name,..} if name == "form") {
            form = Some(id);
            break;
        }
        stack.extend(doc.children(id));
    }
    let submission = prepare_submission(&doc, form.unwrap(), None).unwrap();
    client()
        .submit_form(
            submission,
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
    let request = server.await.unwrap().to_ascii_lowercase();
    assert!(request.starts_with("post /form "), "{request}");
    assert!(request.contains("q=hola"), "{request}");

    let cancel = CancellationToken::new();
    cancel.cancel();
    let submission = prepare_submission(&doc, form.unwrap(), None).unwrap();
    assert!(matches!(
        client()
            .submit_form(submission, &RecordingPolicy::default(), &cancel)
            .await,
        Err(NetworkError::Cancelled)
    ));
}

#[tokio::test]
async fn timeout_total_corta_respuesta_lenta() {
    let (base, _) = test_server().await;
    let limits = NetworkLimits {
        total_timeout: Duration::from_millis(40),
        ..Default::default()
    };
    let client = NetworkClient::new(limits).unwrap();
    let result = client
        .get_document(
            &format!("{base}/slow"),
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await;
    assert!(matches!(result, Err(NetworkError::TimedOut)));
}

#[tokio::test]
async fn certificado_tls_no_confiable_se_rechaza() {
    let key = rcgen::generate_simple_self_signed(vec!["localhost".into()]).unwrap();
    let config = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(
            vec![key.cert.der().clone()],
            PrivatePkcs8KeyDer::from(key.signing_key.serialize_der()).into(),
        )
        .unwrap();
    let acceptor = TlsAcceptor::from(Arc::new(config));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = tokio::spawn(async move {
        let (stream, _) = listener.accept().await.unwrap();
        let _ = acceptor.accept(stream).await;
    });
    let result = client()
        .get_document(
            &format!("https://localhost:{port}/"),
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await;
    assert!(matches!(result, Err(NetworkError::Http(_))), "{result:?}");
    tokio::time::timeout(Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap();
}

#[tokio::test]
#[ignore = "requiere acceso a Internet; ejecutar expresamente para verificación HTTPS real"]
async fn https_real_etiquetado() {
    let result = client()
        .get_document(
            "https://example.org/",
            &RecordingPolicy::default(),
            &CancellationToken::new(),
        )
        .await
        .unwrap();
    assert_eq!(result.final_url.scheme(), "https");
    assert!(result.status.is_success());
    assert!(!result.body.is_empty());
}
