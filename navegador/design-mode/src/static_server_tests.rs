use super::*;

fn project() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(".git")).unwrap();
    fs::create_dir(dir.path().join("css")).unwrap();
    fs::write(dir.path().join("index.html"), "<h1>Tienda</h1>").unwrap();
    fs::write(dir.path().join("css/styles.css"), "h1 { color: red }").unwrap();
    dir
}

fn request(server: &StaticServer, path: &str, method: &str, host: Option<&str>) -> String {
    let address = server.url.strip_prefix("http://").unwrap();
    let mut stream = TcpStream::connect(address).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
    write!(stream, "{method} {path} HTTP/1.1\r\nHost: {}\r\n\r\n", host.unwrap_or(address)).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn pagina_estatica_se_abre_sin_proceso_externo_y_se_detiene() {
    let dir = project();
    assert_eq!(dev_command(dir.path()).unwrap(), None);
    let server = StaticServer::start(dir.path()).unwrap();
    assert!(server.url.starts_with("http://127.0.0.1:"));
    let page = request(&server, "/", "GET", None);
    assert!(page.starts_with("HTTP/1.1 200"));
    assert!(page.ends_with("<h1>Tienda</h1>"));
    assert!(request(&server, "/css/styles.css?v=1", "GET", None).contains("text/css"));
    let head = request(&server, "/index.html", "HEAD", None);
    assert!(!head.contains("<h1>"));
    let address = server.url.trim_start_matches("http://").to_owned();
    drop(server);
    assert!(TcpStream::connect(address).is_err());
}

#[test]
fn rechaza_rutas_reservadas_y_escape() {
    let dir = project();
    fs::write(dir.path().join(".env"), "secreto").unwrap();
    fs::create_dir(dir.path().join(".quimera")).unwrap();
    fs::write(dir.path().join(".quimera/notas"), "privado").unwrap();
    let root = dir.path().canonicalize().unwrap();
    for path in ["/../index.html", "/%2e%2e/index.html", "/.env", "/%2Eenv", "/.git/config", "/.quimera/notas", "/css/../../index.html", "/css%5c..%5c.env", "/%00", "/%FF", "/%", "http://otro/index.html"] {
        assert!(safe_file(&root, path).is_err(), "{path}");
    }
    assert_eq!(safe_file(&root, "/").unwrap(), root.join("index.html"));
    assert_eq!(safe_file(&root, "/css/styles.css?v=1").unwrap(), root.join("css/styles.css"));
}

#[test]
fn rechaza_solicitudes_de_escritura_escape_y_hosts_ajenos() {
    let dir = project();
    let root = dir.path().canonicalize().unwrap();
    let server = StaticServer::start(&root).unwrap();
    for path in ["/.env", "/../index.html", "/%2e%2e/index.html"] {
        assert!(request(&server, path, "GET", None).starts_with("HTTP/1.1 404"));
    }
    assert!(request(&server, "/", "POST", None).starts_with("HTTP/1.1 404"));
    assert!(request(&server, "/", "GET", Some("otro.test")).starts_with("HTTP/1.1 404"));
}

#[cfg(unix)]
#[test]
fn rechaza_enlaces_a_archivos_y_carpetas_fuera_del_proyecto() {
    let dir = project();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("secreto"), "privado").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("escape")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("secreto"), dir.path().join("archivo")).unwrap();
    let root = dir.path().canonicalize().unwrap();
    assert!(safe_file(&root, "/escape/secreto").is_err());
    assert!(safe_file(&root, "/archivo").is_err());
}

#[test]
fn detecta_dev_sin_ejecutar_el_script_y_permite_package_sin_dev() {
    let dir = project();
    fs::write(dir.path().join("package.json"), r#"{"scripts":{"dev":"touch ejecutado"}}"#).unwrap();
    assert_eq!(dev_command(dir.path()).unwrap().as_deref(), Some("bun run dev"));
    assert!(!dir.path().join("ejecutado").exists());
    fs::write(dir.path().join("package.json"), r#"{"scripts":{"build":"vite build"}}"#).unwrap();
    assert_eq!(dev_command(dir.path()).unwrap(), None);
}
