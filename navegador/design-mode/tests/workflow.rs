use quimera_browser_core::{
    basic_page::{BasicPage, StaticPage},
    dom::{DomLimits, parse_html},
    layout::{LayoutLimits, layout_document},
    style::{StyleSheet, compute_styles},
};
use quimera_design_mode::{
    inspection::{Snapshot, snapshot},
    source,
    store::Store,
};
use url::Url;
fn fixture() -> Snapshot {
    let url = Url::parse("http://127.0.0.1:5199/").unwrap();
    let html=br#"<html><body><button id="save">Save project</button><input type="password" value="SECRET"><textarea>PRIVATE</textarea><div contenteditable>HIDDEN</div><script>TOKEN</script></body></html>"#;
    let document = parse_html(html, None, url.clone(), &DomLimits::default()).unwrap();
    let styles = compute_styles(
        &document,
        &StyleSheet::from_document_and_external(&document, &[], 64000, 1000),
    );
    let layout = layout_document(&document, &styles, 1000., &LayoutLimits::default()).unwrap();
    snapshot(
        &StaticPage {
            basic: BasicPage {
                url,
                title: "Fixture".into(),
                text: String::new(),
                links: vec![],
                had_decoding_errors: false,
            },
            document,
            styles,
            layout,
        },
        1000.,
        "session-1".into(),
    )
}
#[test]
fn inspect_actual_lodge_dom_and_redact_private_fields() {
    let page = fixture();
    let button = page.elements.iter().find(|e| e.tag == "button").unwrap();
    assert_eq!(button.selector, "[id=\"save\"]");
    assert!(button.text.contains("Save project"));
    assert!(button.rect.width > 0.);
    let json = serde_json::to_string(&page).unwrap();
    for secret in ["SECRET", "PRIVATE", "HIDDEN", "TOKEN"] {
        assert!(!json.contains(secret), "leaked {secret}");
    }
    let restored: Snapshot = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.session_id, "session-1");
}
#[test]
fn annotations_survive_restart_and_are_project_scoped() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("annotations.db");
    let page = fixture();
    let element = page
        .elements
        .iter()
        .find(|e| e.tag == "button")
        .unwrap()
        .clone();
    let store = Store::open(&path).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for ruta in [path.clone(), path.with_extension("db-wal"), path.with_extension("db-shm")] {
            assert_eq!(std::fs::metadata(ruta).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }
    assert!(
        store
            .create("p", "s", "local", element.clone(), "")
            .is_err()
    );
    let a = store
        .create("p", "s", "local", element, "Make larger")
        .unwrap();
    drop(store);
    let store = Store::open(&path).unwrap();
    assert_eq!(store.list("p").unwrap().len(), 1);
    assert!(store.list("other").unwrap().is_empty());
    assert!(store.update("other", &a.id, "attack").is_err());
    store.delete("other", &a.id).unwrap();
    assert_eq!(store.list("p").unwrap().len(), 1);
    store.update("p", &a.id, "Keep accessible").unwrap();
    assert_eq!(store.list("p").unwrap()[0].comment, "Keep accessible");
    store.delete("p", &a.id).unwrap();
    assert!(store.list("p").unwrap().is_empty());
}
#[test]
fn source_candidates_are_real_files_and_skip_secrets_and_dependencies() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("src/Card.svelte"),
        "<button id=\"save\">Save project</button>",
    )
    .unwrap();
    std::fs::write(dir.path().join(".env"), "Save project=SECRET").unwrap();
    let e = fixture()
        .elements
        .into_iter()
        .find(|e| e.tag == "button")
        .unwrap();
    let found = source::locate(dir.path(), &e).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].file, "src/Card.svelte");
    assert_eq!(found[0].line, 1);
    assert!(source::project_root(&dir.path().join("src")).is_err());
}
#[cfg(unix)]
#[test]
fn source_locator_never_follows_symlinks_outside_project() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::write(outside.path().join("Secret.svelte"), "Save project").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("escape")).unwrap();
    let e = fixture()
        .elements
        .into_iter()
        .find(|e| e.tag == "button")
        .unwrap();
    assert!(source::locate(dir.path(), &e).unwrap().is_empty());
}

#[tokio::test]
async fn real_local_navigation_to_persistent_annotation_and_source() {
    use quimera_browser_core::{
        basic_page::load_static_page,
        network::{NetworkClient, NetworkLimits},
    };
    use quimera_design_mode::policy::LocalProject;
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut request = Vec::new();
        let mut chunk = [0u8; 1024];
        loop {
            let received = socket.read(&mut chunk).unwrap();
            assert!(received > 0, "Connection closed before HTTP headers");
            request.extend_from_slice(&chunk[..received]);
            assert!(request.len() <= 8192, "HTTP headers exceed fixture limit");
            if request.windows(4).any(|window| window == b"\r\n\r\n") {
                break;
            }
        }
        assert!(request.starts_with(b"GET / HTTP/1."));
        let html = "<html><body><button id='save'>Save project</button></body></html>";
        write!(socket,"HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",html.len(),html).unwrap();
    });
    let client = NetworkClient::new(NetworkLimits::default()).unwrap();
    let cancel = tokio_util::sync::CancellationToken::new();
    let page = load_static_page(&client, &url, &LocalProject, &cancel, 1000.)
        .await
        .unwrap();
    server.join().unwrap();
    let snap = snapshot(&page, 1000., "real-navigation".into());
    let element = snap
        .elements
        .into_iter()
        .find(|e| e.tag == "button")
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("src/Save.svelte"),
        "<button id='save'>Save project</button>",
    )
    .unwrap();
    assert_eq!(
        source::locate(dir.path(), &element).unwrap()[0].file,
        "src/Save.svelte"
    );
    let db = dir.path().join("annotations.sqlite");
    let store = Store::open(&db).unwrap();
    store
        .create(
            "project",
            "real-navigation",
            &url,
            element,
            "Increase padding",
        )
        .unwrap();
    drop(store);
    assert_eq!(
        Store::open(&db).unwrap().list("project").unwrap()[0].comment,
        "Increase padding"
    );
}

#[test]
fn source_maps_point_only_to_existing_authorized_sources() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    std::fs::create_dir(dir.path().join("src")).unwrap();
    std::fs::write(
        dir.path().join("src/Card.svelte"),
        "<button id='save'>Save project</button>",
    )
    .unwrap();
    std::fs::write(
        dir.path().join("src/App.js.map"),
        r#"{"version":3,"sources":["Card.svelte","../../outside.svelte"]}"#,
    )
    .unwrap();
    let element = fixture()
        .elements
        .into_iter()
        .find(|e| e.tag == "button")
        .unwrap();
    let candidates = source::locate(dir.path(), &element).unwrap();
    assert_eq!(candidates.len(), 1);
    assert_eq!(candidates[0].file, "src/Card.svelte");
    assert_eq!(candidates[0].confidence, "source-map-candidate");
    let files = source::explore(dir.path()).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(
        source::read_source(dir.path(), "src/Card.svelte").unwrap(),
        "<button id='save'>Save project</button>"
    );
    assert!(source::read_source(dir.path(), "../outside.svelte").is_err());
}
