use super::*;
#[test]
#[ignore = "Requires local Chromium. Uses a controlled fixture inside an isolated test container."]
fn real_dynamic_dom_css_screenshot_and_input() {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", server.local_addr().unwrap());
    server.set_nonblocking(true).unwrap();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let thread_stop = stop.clone();
    let worker = std::thread::spawn(move || {
        while !thread_stop.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok((mut stream, _)) = server.accept() else {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_millis(500)))
                .unwrap();
            let mut buf = [0; 4096];
            let _ = stream.read(&mut buf);
            let html = "<html><style>button{padding:20px;color:rgb(255,0,0)}</style><body><button id='save' onclick=\"this.textContent='Saved'\">Save</button><input value='PRIVATE'><div id='decoration' aria-label='Decoración dorada'><span>Decorativo</span></div><section id='form'><input type='password' value='PASSWORD_SECRET'><input type='text' value='TEXT_SECRET'></section><div style='display:none'><span>HIDDEN_PRIVATE</span></div><script>document.querySelector('button').dataset.testid='dynamic-button'</script></body></html>";
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
        }
    });
    let dir = tempfile::tempdir().unwrap();
    // The production launcher always retains Chromium's sandbox. This fixture-only
    // switch is compiled exclusively into unit tests for containerized CI.
    let mut b = Browser::launch_inner(dir.path(), true).unwrap();
    let page = b.navigate(&url).unwrap();
    let mut internet = Browser::launch_scoped(dir.path(), true, true).unwrap();
    assert!(internet.navigate(&url).unwrap().screenshot.is_some());
    drop(internet);
    assert!(page.screenshot.as_ref().unwrap().len() > 100);
    let data = b.inspect(json!({"selector":"#save"})).unwrap();
    assert_eq!(data["element"]["computed"]["padding"], "20px");
    assert_eq!(
        data["element"]["attributes"]["data-testid"],
        "dynamic-button"
    );
    assert!(!data.to_string().contains("PRIVATE"));
    let body = b.inspect(json!({"selector":"body"})).unwrap().to_string();
    assert!(!body.contains("PRIVATE"));
    let decoration = b.inspect(json!({"selector":"#decoration"})).unwrap();
    assert_eq!(decoration["element"]["text"], "Decorativo");
    assert!(
        decoration["element"]["html"]
            .as_str()
            .unwrap()
            .contains("aria-label")
    );
    let form = b.inspect(json!({"selector":"#form"})).unwrap().to_string();
    assert!(!form.contains("PASSWORD_SECRET"));
    assert!(!form.contains("TEXT_SECRET"));
    assert!(!form.contains("<input"));
    assert_eq!(
        b.inspect(json!({"selector":"input[type=password]"}))
            .unwrap_err(),
        "No se puede inspeccionar este elemento o contiene campos privados"
    );
    assert_eq!(
        b.inspect(json!({"selector":"input[type=text]"}))
            .unwrap_err(),
        "No se puede inspeccionar este elemento o contiene campos privados"
    );
    let e: Element = serde_json::from_value(data["element"].clone()).unwrap();
    b.input("click", json!({"x":e.rect.x+5.,"y":e.rect.y+5.}))
        .unwrap();
    assert_eq!(
        b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
        "Saved"
    );
    assert!(b.poll().unwrap().is_none());
    let cropped = b.capture_element("#save").unwrap();
    assert!(cropped.region.is_some());
    assert!(cropped.width < page.width);
    assert!(cropped.height < page.height);
    let mobile = b.resize(390, 844).unwrap();
    assert_eq!(mobile.width, 390.);
    assert_eq!(mobile.height, 844.);
    let original = b.target.clone();
    let next_tab = b.new_tab(&format!("{url}second")).unwrap();
    assert_eq!(next_tab.width, 390.);
    assert_eq!(next_tab.height, 844.);
    assert_eq!(b.tabs().unwrap().as_array().unwrap().len(), 2);
    assert_eq!(
        b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
        "Save"
    );
    let restored = b.switch_tab(&original).unwrap();
    assert_eq!(restored.width, 390.);
    assert_eq!(
        b.inspect(json!({"selector":"#save"})).unwrap()["element"]["text"],
        "Saved"
    );
    b.navigate(&url).unwrap();
    let revision = b
        .evaluate("window.__quimeraRevision".into())
        .unwrap()
        .as_u64()
        .unwrap();
    b.evaluate("document.querySelector('#save').textContent='Updated';true".into())
        .unwrap();
    assert!(b.poll().unwrap().is_some());
    assert_eq!(
        b.evaluate("window.__quimeraRevision".into())
            .unwrap()
            .as_u64()
            .unwrap(),
        revision + 1
    );
    let other = b
        .tabs()
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] != original)
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    b.close_tab(&other).unwrap();
    assert_eq!(b.tabs().unwrap().as_array().unwrap().len(), 1);
    assert!(b.navigate("https://example.org/").is_err());
    drop(b);
    stop.store(true, std::sync::atomic::Ordering::SeqCst);
    worker.join().unwrap();
}
#[cfg(unix)]
#[test]
#[ignore = "Requires Bun, installed frontend dependencies and local Chromium"]
fn real_svelte_source_edit_updates_dom_css_and_pixels_via_hmr() {
    use crate::development::DevServer;
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    std::fs::create_dir(root.join(".git")).unwrap();
    std::fs::create_dir(root.join("src")).unwrap();
    let dependencies = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../prototipo/node_modules")
        .canonicalize()
        .unwrap();
    std::os::unix::fs::symlink(dependencies, root.join("node_modules")).unwrap();
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    std::fs::write(root.join("package.json"),json!({"type":"module","scripts":{"dev":format!("bun --bun vite --host 127.0.0.1 --port {port} --strictPort")}}).to_string()).unwrap();
    std::fs::write(root.join("vite.config.ts"),"import {defineConfig} from 'vite';import {svelte} from '@sveltejs/vite-plugin-svelte';export default defineConfig({plugins:[svelte()]});").unwrap();
    std::fs::write(root.join("index.html"),"<html><body><div id='app'></div><script type='module' src='/src/main.ts'></script></body></html>").unwrap();
    std::fs::write(root.join("src/main.ts"),"import {mount} from 'svelte';import App from './App.svelte';mount(App,{target:document.querySelector('#app')!});").unwrap();
    let source = root.join("src/App.svelte");
    std::fs::write(
        &source,
        "<button id='target' style='padding:12px'>Before</button>",
    )
    .unwrap();
    let mut server = DevServer::start(root, &root.join("vite.log")).unwrap();
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(Duration::from_millis(500))
        .build()
        .unwrap();
    let url = format!("http://127.0.0.1:{port}/");
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        if client.get(&url).send().is_ok() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Vite failed: {}",
            std::fs::read_to_string(root.join("vite.log")).unwrap_or_default()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let mut browser = Browser::launch_inner(root, true).unwrap();
    let before = browser.navigate(&url).unwrap();
    assert_eq!(
        browser.inspect(json!({"selector":"#target"})).unwrap()["element"]["text"],
        "Before"
    );
    std::fs::write(
        &source,
        "<button id='target' style='padding:24px'>After real source edit</button>",
    )
    .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let element = browser.inspect(json!({"selector":"#target"})).unwrap();
        if element["element"]["text"] == "After real source edit" {
            assert_eq!(element["element"]["computed"]["padding"], "24px");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Svelte HMR did not update the document"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let after = browser
        .poll()
        .unwrap()
        .expect("Source edit should invalidate preview");
    assert_ne!(before.screenshot, after.screenshot);
    assert_eq!(
        std::fs::read_to_string(source).unwrap(),
        "<button id='target' style='padding:24px'>After real source edit</button>"
    );
    drop(browser);
    server.stop().unwrap();
}

#[test]
#[ignore = "Requires local Chromium. Uses only a controlled loopback fixture."]
fn slow_navigation_can_be_cancelled_and_history_waits_for_the_document() {
    use std::io::{Read, Write};
    use std::sync::mpsc;
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", server.local_addr().unwrap());
    server.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let server_thread = std::thread::spawn(move || {
        while !stopped.load(Ordering::SeqCst) {
            let Ok((mut stream, _)) = server.accept() else {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_secs(1)))
                .unwrap();
            let mut request = [0; 4096];
            let count = stream.read(&mut request).unwrap_or(0);
            let request = String::from_utf8_lossy(&request[..count]);
            let path = request.split_whitespace().nth(1).unwrap_or("/");
            if path == "/slow" {
                started_tx.send(()).unwrap();
                release_rx.recv_timeout(Duration::from_secs(10)).unwrap();
            }
            let html =
                format!("<html><head><title>{path}</title></head><body>{path}</body></html>");
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let mut browser = Browser::launch_inner(dir.path(), true).unwrap();
    browser.navigate(&format!("{base}/one")).unwrap();
    let control = browser.navigation.clone();
    let slow_url = format!("{base}/slow");
    let worker = std::thread::spawn(move || {
        let result = browser.navigate(&slow_url);
        (browser, result)
    });
    started_rx.recv_timeout(Duration::from_secs(5)).unwrap();
    let cancelled_at = Instant::now();
    control.cancel();
    let (mut browser, result) = worker.join().unwrap();
    assert!(cancelled_at.elapsed() < Duration::from_secs(2));
    assert_eq!(result.unwrap_err(), "Navegación cancelada");
    release_tx.send(()).unwrap();
    // A late response to the interrupted CDP request must not corrupt the next command.
    assert_eq!(
        browser.navigate(&format!("{base}/two")).unwrap().title,
        "/two"
    );
    assert_eq!(browser.go(-1).unwrap().title, "/one");
    assert_eq!(browser.go(1).unwrap().title, "/two");
    let hash = format!("{base}/two#section");
    assert_eq!(browser.navigate(&hash).unwrap().url, hash);
    assert_eq!(browser.go(-1).unwrap().url, format!("{base}/two"));
    assert_eq!(browser.go(1).unwrap().url, hash);
    // Cancelling while idle must not poison subsequent operations.
    control.cancel();
    assert!(browser.capture().is_ok());
    drop(browser);
    stop.store(true, Ordering::SeqCst);
    server_thread.join().unwrap();
}

#[test]
#[ignore = "Requires local Chromium; real CDP filtering on an isolated loopback fixture"]
fn brave_engine_blocks_http_requests_and_toggle_changes_real_network() {
    use std::io::{Read, Write};
    use std::sync::atomic::AtomicUsize;
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", server.local_addr().unwrap());
    server.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let hits = Arc::new(AtomicUsize::new(0));
    let (worker_stop, worker_hits) = (stop.clone(), hits.clone());
    let worker = std::thread::spawn(move || {
        while !worker_stop.load(Ordering::SeqCst) {
            let Ok((mut stream, _)) = server.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            stream
                .set_read_timeout(Some(Duration::from_millis(500)))
                .unwrap();
            let mut input = [0; 4096];
            let n = stream.read(&mut input).unwrap_or(0);
            let request = String::from_utf8_lossy(&input[..n]);
            let path = request.split_whitespace().nth(1).unwrap_or("");
            let (kind, body) = if path == "/quimera-blocked.js" {
                worker_hits.fetch_add(1, Ordering::SeqCst);
                ("application/javascript", "window.adScriptRan=true;")
            } else if path == "/allowed.js" {
                ("application/javascript", "window.allowedScriptRan=true;")
            } else {
                (
                    "text/html",
                    "<html><body><h1>Proyecto</h1><script src='/quimera-blocked.js'></script><script src='/allowed.js'></script></body></html>",
                )
            };
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let mut browser = Browser::launch_inner(dir.path(), true).unwrap();
    browser
        .protections
        .set_rules("/quimera-blocked.js$script".into())
        .unwrap();
    browser.navigate(&url).unwrap();
    assert_eq!(
        browser
            .evaluate("!!window.allowedScriptRan".into())
            .unwrap(),
        json!(true)
    );
    assert_eq!(
        browser.evaluate("!!window.adScriptRan".into()).unwrap(),
        json!(false)
    );
    assert_eq!(hits.load(Ordering::SeqCst), 0);
    assert!(browser.protections.status().adblock_blocked >= 1);
    browser.protections.set_enabled(false);
    browser.navigate(&url).unwrap();
    assert_eq!(
        browser.evaluate("!!window.adScriptRan".into()).unwrap(),
        json!(true)
    );
    assert!(hits.load(Ordering::SeqCst) > 0);
    assert!(browser.navigate("https://example.org/").is_err());
    drop(browser);
    stop.store(true, Ordering::SeqCst);
    worker.join().unwrap();
}

#[test]
#[ignore = "Requires local Chromium. Uses only a controlled loopback fixture."]
fn scrolling_streams_light_frames_and_settles_on_a_sharp_page() {
    use std::io::{Read, Write};
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/", server.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in server.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0; 4096];
            let _ = stream.read(&mut buf);
            let html = "<html><body style='margin:0'><input id='secret' style='color:red' value='PRIVATE'><div style='height:6000px;background:linear-gradient(red,blue)'></div></body></html>";
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                html.len(),
                html
            );
        }
    });
    let dir = tempfile::tempdir().unwrap();
    let mut b = Browser::launch_inner(dir.path(), true).unwrap();
    b.navigate(&url).unwrap();
    let mut frames = 0;
    for _ in 0..20 {
        if let Some(image) = b.scroll(&json!({"delta":40.,"x":200.,"y":200.})).unwrap() {
            // JPEG en base64.
            assert!(image.starts_with("/9j/"));
            frames += 1;
        }
    }
    assert!(frames >= 10, "solo llegaron {frames} imágenes");
    // Los campos privados siguen ocultos mientras se desplaza.
    let style = "document.querySelector('#secret').getAttribute('style')";
    assert!(b.evaluate(style.into()).unwrap().as_str().unwrap().contains("hidden"));
    let page = b.capture().unwrap();
    assert!(page.scroll_y > 0.);
    assert!(page.screenshot.unwrap().starts_with("iVBOR"));
    assert_eq!(b.evaluate(style.into()).unwrap(), "color:red");
    // Otra acción a medio desplazamiento también lo termina bien.
    b.scroll(&json!({"delta":40.})).unwrap();
    b.inspect(json!({"selector":"div"})).unwrap();
    assert!(!b.moving);
    assert_eq!(b.evaluate(style.into()).unwrap(), "color:red");
}
#[test]
fn internet_scope_accepts_https_without_relaxing_project_policy() {
    for url in [
        "https://www.google.com/search?q=quimera",
        "https://example.com/",
        "http://example.org/",
    ] {
        assert!(validate_internet_url(url).is_ok());
        assert!(validate_url(url).is_err());
    }
    for url in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "https://user:secret@example.com/",
        "data:text/html,hello",
    ] {
        assert!(validate_internet_url(url).is_err());
    }
}

#[test]
#[ignore = "Requires Chromium and public Internet connectivity"]
fn real_internet_browser_https() {
    let root = tempfile::tempdir().unwrap();
    let mut browser = Browser::launch_scoped(root.path(), true, true).unwrap();
    let page = browser.navigate("https://example.com/").unwrap();
    assert!(page.title.contains("Example Domain"));
    assert!(page.screenshot.is_some());
}
