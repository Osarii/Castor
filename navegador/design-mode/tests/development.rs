#[test]
#[ignore = "Requires Bun in PATH; launches a real local development fixture"]
fn starts_and_stops_only_the_owned_development_process() {
    use quimera_design_mode::development::DevServer;
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join(".git")).unwrap();
    let probe = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = probe.local_addr().unwrap().port();
    drop(probe);
    std::fs::write(
        dir.path().join("package.json"),
        r#"{"scripts":{"dev":"bun server.ts"}}"#,
    )
    .unwrap();
    std::fs::write(dir.path().join("server.ts"),format!("Bun.serve({{hostname:'127.0.0.1',port:{port},fetch:()=>new Response('Quimera server ready')}});" )).unwrap();
    let mut process = DevServer::start(dir.path(), &dir.path().join("server.log")).unwrap();
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .timeout(std::time::Duration::from_millis(200))
        .build()
        .unwrap();
    let url = format!("http://127.0.0.1:{port}/");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        if let Ok(response) = client.get(&url).send() {
            assert_eq!(response.text().unwrap(), "Quimera server ready");
            break;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "Server did not become ready"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(process.running().unwrap());
    process.stop().unwrap();
    assert!(!process.running().unwrap());
    assert!(client.get(&url).send().is_err());
}
