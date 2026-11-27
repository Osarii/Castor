use std::fs;

use quimera_browser_core::privacy_store::{BlocklistStore, ExceptionProfile};
use tokio_util::sync::CancellationToken;
use url::Url;

#[test]
fn actualizacion_validada_y_recuperacion_de_version_anterior() {
    let directory = tempfile::tempdir().unwrap();
    let store = BlocklistStore::new(directory.path());
    let (embedded, source) = store.load().unwrap();
    assert!(source.is_none());
    assert!(embedded.rule_count() > 2_500);

    let first = store.install(b"0.0.0.0 first.example\n").unwrap();
    let (loaded, source) = store.load().unwrap();
    assert_eq!(loaded.rule_count(), 1);
    assert_eq!(source.as_deref(), Some(first.as_str()));

    let second = store.install(b"0.0.0.0 second.example\n").unwrap();
    let (latest, source) = store.load().unwrap();
    assert_eq!(latest.rule_count(), 1);
    assert_eq!(source.as_deref(), Some(second.as_str()));
    fs::write(directory.path().join(format!("{second}.list")), b"corrupto").unwrap();
    let (recovered, source) = store.load().unwrap();
    assert_eq!(recovered.rule_count(), 1);
    assert_eq!(source.as_deref(), Some(first.as_str()));

    assert_eq!(store.install(b"0.0.0.0 second.example\n").unwrap(), second);
    let (_, source) = store.load().unwrap();
    assert_eq!(source.as_deref(), Some(second.as_str()));

    assert!(store.install(b"lista incorrecta\n").is_err());
    let (still_valid, source) = store.load().unwrap();
    assert_eq!(still_valid.rule_count(), 1);
    assert_eq!(source.as_deref(), Some(second.as_str()));
}

#[test]
fn empate_de_timestamps_respeta_version_vigente_persistida() {
    let directory = tempfile::tempdir().unwrap();
    let store = BlocklistStore::new(directory.path());
    let first = store.install(b"0.0.0.0 first.example\n").unwrap();
    let second = store.install(b"0.0.0.0 second.example\n").unwrap();

    // Simula sistemas de archivos donde ambas instalaciones tienen la misma
    // resolución de timestamp. El marcador versionado debe ganar al orden del scan.
    let first_path = directory.path().join(format!("{first}.list"));
    let second_path = directory.path().join(format!("{second}.list"));
    let timestamp = fs::metadata(&first_path).unwrap().modified().unwrap();
    fs::File::options().write(true).open(&second_path).unwrap();
    set_file_modified(&second_path, timestamp);

    let (_, source) = store.load().unwrap();
    assert_eq!(source.as_deref(), Some(second.as_str()));
}

fn set_file_modified(path: &std::path::Path, time: std::time::SystemTime) {
    let file = fs::File::options().write(true).open(path).unwrap();
    file.set_times(std::fs::FileTimes::new().set_modified(time))
        .unwrap();
}

#[tokio::test]
#[ignore = "requiere Internet; actualiza solo una carpeta temporal desde la fuente oficial"]
async fn actualizacion_oficial_real() {
    let directory = tempfile::tempdir().unwrap();
    let store = BlocklistStore::new(directory.path());
    let hash = store
        .refresh_official(&CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(hash.len(), 64);
    let (list, source) = store.load().unwrap();
    assert!(list.rule_count() > 2_500);
    assert_eq!(source.as_deref(), Some(hash.as_str()));
}

#[test]
fn perfil_excepciones_reinicio_revocacion_corrupcion() {
    let directory = tempfile::tempdir().unwrap();
    let store = BlocklistStore::new(directory.path().join("lists"));
    store.install(b"0.0.0.0 blocked.example\n").unwrap();
    let profile_path = directory.path().join("exceptions.profile");
    let profile = ExceptionProfile::new(&profile_path);
    let site = Url::parse("https://blocked.example/").unwrap();

    let (list, _) = store.load_with_profile(&profile).unwrap();
    profile.set(&list, &site, true).unwrap();
    assert!(list.has_exception(&site));

    // Recrear el motor carga la excepción explícita, pero la revocación se guarda.
    let (restarted, _) = store.load_with_profile(&profile).unwrap();
    assert!(restarted.has_exception(&site));
    profile.set(&restarted, &site, false).unwrap();
    let (revoked, _) = store.load_with_profile(&profile).unwrap();
    assert!(!revoked.has_exception(&site));

    profile.set(&revoked, &site, true).unwrap();
    fs::write(
        &profile_path,
        b"CASTOR-EXCEPTIONS/1\nblocked.example\n../../evil\n",
    )
    .unwrap();
    let (corrupt, _) = store.load_with_profile(&profile).unwrap();
    assert!(!corrupt.has_exception(&site));
}
