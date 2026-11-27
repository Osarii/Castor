use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};

use quimera_browser_core::{
    basic_page::load_static_page,
    dom::{DomLimits, NodeKind, parse_html},
    forms::{EventState, FocusEvent, prepare_submission},
    layout::PaintKind,
    navigation::NavigationState,
    network::{
        NetworkClient, NetworkError, NetworkLimits, PolicyDecision, RequestContext, RequestPolicy,
    },
    site_storage::SiteStorage,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};
use tokio_util::sync::CancellationToken;
use url::Url;

#[derive(Default)]
struct Policy {
    seen: Mutex<Vec<String>>,
    blocked_path: Option<&'static str>,
}

impl RequestPolicy for Policy {
    fn decide(&self, request: &RequestContext<'_>) -> PolicyDecision {
        self.seen
            .lock()
            .unwrap()
            .push(request.url.path().to_owned());
        if Some(request.url.path()) == self.blocked_path {
            PolicyDecision::Block {
                reason: "offline test block".into(),
            }
        } else {
            PolicyDecision::Allow
        }
    }
}

async fn server() -> (String, Arc<AtomicUsize>, tokio::task::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let hits = Arc::new(AtomicUsize::new(0));
    let count = hits.clone();
    let task = tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request_bytes = Vec::new();
            let mut buf = [0; 1024];
            while !request_bytes.windows(4).any(|window| window == b"\r\n\r\n")
                && request_bytes.len() < 8192
            {
                let n = socket.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    break;
                }
                request_bytes.extend_from_slice(&buf[..n]);
            }
            let request = String::from_utf8_lossy(&request_bytes);
            let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();
            count.fetch_add(1, Ordering::SeqCst);
            let (status, content_type, body, extra) = match path.as_str() {
                "/start" => (
                    "302 Found",
                    "text/plain",
                    "",
                    "Location: /page\r\n".to_owned(),
                ),
                "/blocked" => (
                    "200 OK",
                    "text/plain",
                    "should not be fetched",
                    String::new(),
                ),
                "/page" => (
                    "200 OK",
                    "text/html; charset=utf-8",
                    "<title>F12</title><link rel='stylesheet' href='/site.css'><img src='/pixel'><form method=post action='/submit'><input name=q value=hola></form><p class=remote>Hola</p><a href='/next'>Next</a><script>window.fullBrowser = true</script>",
                    "Set-Cookie: sid=offline; Path=/\r\n".to_owned(),
                ),
                "/site.css" => (
                    "200 OK",
                    "text/css",
                    ".remote { color: #123456; background-color: #abcdef }",
                    String::new(),
                ),
                "/pixel" => ("200 OK", "image/png", "not-a-real-image", String::new()),
                "/submit" => ("200 OK", "text/plain", "ok", String::new()),
                _ => ("200 OK", "text/plain", "ok", String::new()),
            };
            let response = format!(
                "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    (base, hits, task)
}

#[tokio::test]
async fn flujo_motor_completo_offline() {
    let (base, hits, server) = server().await;
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let policy = Policy::default();
    let page = load_static_page(
        &client,
        &format!("{base}/start"),
        &policy,
        &CancellationToken::new(),
        600.0,
    )
    .await
    .unwrap();

    assert_eq!(page.basic.title, "F12");
    assert_eq!(page.basic.url.path(), "/page");
    assert!(page.layout.height > 0.0);
    assert!(
        page.layout.boxes.iter().any(|item| matches!(
            &item.kind,
            PaintKind::Text { color, .. }
                if *color == quimera_browser_core::style::Color(0x12, 0x34, 0x56)
        )),
        "external CSS is applied to layout"
    );

    let form_id = {
        let mut stack = vec![page.document.root()];
        let mut found = None;
        while let Some(id) = stack.pop() {
            if matches!(&page.document.node(id).unwrap().kind, NodeKind::Element { name, .. } if name == "form")
            {
                found = Some(id);
                break;
            }
            stack.extend(page.document.children(id));
        }
        found.expect("form node id")
    };
    let submission = prepare_submission(&page.document, form_id, None).unwrap();
    assert!(String::from_utf8_lossy(&submission.body).contains("q=hola"));
    client
        .submit_form(submission, &policy, &CancellationToken::new())
        .await
        .unwrap();

    let links: Vec<_> = page
        .document
        .nodes()
        .iter()
        .filter_map(|node| match &node.kind {
            NodeKind::Element { name, attributes } if name == "a" => attributes
                .iter()
                .find(|(key, _)| key == "href")
                .and_then(|(_, value)| page.document.resolve_link(value)),
            _ => None,
        })
        .collect();
    assert_eq!(links[0].path(), "/next");
    let mut events = EventState::default();
    assert_eq!(events.focus(form_id), None);
    assert_eq!(events.focus(form_id), None);
    // EventState currently models focus/blur state only; it does not dispatch DOM events.
    assert_eq!(events.blur(form_id), Some((form_id, FocusEvent::Blur)));

    let site = Url::parse(&format!("{base}/page")).unwrap();
    assert_eq!(client.site_storage().get_item(&site, "missing"), None);
    assert!(client.site_storage().set_item(&site, "theme", "night"));
    assert_eq!(
        client.site_storage().get_item(&site, "theme").as_deref(),
        Some("night")
    );
    let resource = Url::parse(&format!("{base}/site.css")).unwrap();
    assert_eq!(
        client
            .site_storage()
            .cookies_for_request(&site, &resource)
            .as_deref(),
        Some("sid=offline")
    );
    let isolated = Url::parse("http://other.test/").unwrap();
    assert_eq!(client.site_storage().get_item(&isolated, "theme"), None);

    assert!(
        policy
            .seen
            .lock()
            .unwrap()
            .iter()
            .any(|path| path == "/start")
    );
    assert_eq!(
        hits.load(Ordering::SeqCst),
        5,
        "redirect, document, CSS, image and form request are expected"
    );

    let blocked = Policy {
        blocked_path: Some("/blocked"),
        ..Default::default()
    };
    assert!(matches!(
        client
            .get_document(
                &format!("{base}/blocked"),
                &blocked,
                &CancellationToken::new()
            )
            .await,
        Err(NetworkError::Blocked(_))
    ));
    assert_eq!(
        hits.load(Ordering::SeqCst),
        5,
        "blocked request must be rejected before network"
    );

    let mut navigation = NavigationState::default();
    let (old, old_cancel) = navigation.begin();
    let (new, _) = navigation.begin();
    assert!(old_cancel.is_cancelled());
    assert!(!navigation.finish(old));
    assert!(navigation.finish(new));
    server.abort();
}

#[test]
fn limites_y_compatibilidad_observada() {
    let url = Url::parse("https://example.test/").unwrap();
    let doc = parse_html(
        b"<script>document.body.innerHTML = '<b>no se ejecuta</b>'</script><div>texto</div>",
        Some("text/html"),
        url.clone(),
        &DomLimits::default(),
    )
    .unwrap();
    assert!(doc.len() > 1);
    // Compatibility recorded by the implementation: scripts are inert in the
    // static pipeline; feature `javascript` only offers a separately bounded,
    // reduced title/body-text snapshot runtime. No layout, fetch, cookie API,
    // arbitrary event dispatch, or full browser DOM is exposed to scripts.
    assert!(
        doc.nodes()
            .iter()
            .any(|node| matches!(&node.kind, NodeKind::Element { name, .. } if name == "script"))
    );

    let storage = SiteStorage::new();
    assert!(!storage.set_item(&url, "x".repeat(1025).as_str(), "v"));
    assert!(!storage.set_item(&url, "k", &"x".repeat(4097)));
}
