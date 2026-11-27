use quimera_browser_core::site_storage::SiteStorage;
use url::Url;

#[test]
fn almacenamiento_aislado_por_sitio() {
    let storage = SiteStorage::new();
    let alpha = Url::parse("https://alpha.example/dir/page").unwrap();
    let beta = Url::parse("https://beta.example/").unwrap();
    let endpoint = Url::parse("https://cdn.example/dir/data").unwrap();

    assert!(storage.set_item(&alpha, "preferencia", "alpha"));
    assert!(storage.set_item(&beta, "preferencia", "beta"));
    storage.store_set_cookie(&alpha, &endpoint, "sid=alpha; Path=/; Secure; Max-Age=60");
    storage.store_set_cookie(&beta, &endpoint, "sid=beta; Path=/; Secure; Max-Age=60");

    assert_eq!(
        storage.get_item(&alpha, "preferencia").as_deref(),
        Some("alpha")
    );
    assert_eq!(
        storage.get_item(&beta, "preferencia").as_deref(),
        Some("beta")
    );
    assert_eq!(
        storage.cookies_for_request(&alpha, &endpoint).as_deref(),
        Some("sid=alpha")
    );
    assert_eq!(
        storage.cookies_for_request(&beta, &endpoint).as_deref(),
        Some("sid=beta")
    );

    storage.clear_all();
    assert_eq!(storage.partition_count(), 0);
    assert_eq!(storage.get_item(&alpha, "preferencia"), None);
    assert_eq!(storage.cookies_for_request(&alpha, &endpoint), None);
    assert_eq!(storage.get_item(&beta, "preferencia"), None);
    assert_eq!(storage.cookies_for_request(&beta, &endpoint), None);
}

#[test]
fn cookies_caducan_y_se_pueden_borrar() {
    let storage = SiteStorage::new();
    let site = Url::parse("https://example.test/").unwrap();
    storage.store_set_cookie(&site, &site, "sid=one; Path=/; Max-Age=60");
    assert_eq!(
        storage.cookies_for_request(&site, &site).as_deref(),
        Some("sid=one")
    );
    storage.store_set_cookie(&site, &site, "sid=; Path=/; Max-Age=0");
    assert_eq!(storage.cookies_for_request(&site, &site), None);
    storage.store_set_cookie(&site, &site, "temp=one; Path=/; Max-Age=9999999999");
    assert_eq!(
        storage.cookies_for_request(&site, &site).as_deref(),
        Some("temp=one")
    );
}
