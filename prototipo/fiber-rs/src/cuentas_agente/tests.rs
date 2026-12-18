use super::*;
use std::{fs, path::PathBuf};
use crate::agents::{construir_solicitud_codex, ConfigAgentes};
use std::collections::HashMap;

struct Temporal(PathBuf);
impl Temporal {
    fn nuevo() -> Self {
        let dir = std::env::temp_dir().join(format!("cuentas-codex-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn almacen(&self) -> AlmacenCuentas {
        AlmacenCuentas::nuevo(&self.0.join("data"), &self.0.join("usuario"))
    }
    fn entorno(&self) -> HashMap<String, String> {
        HashMap::from([
            (
                "HOME".into(),
                self.0.join("usuario").to_string_lossy().into_owned(),
            ),
            (
                "ORCHESTOR_DATA_DIR".into(),
                self.0.join("data").to_string_lossy().into_owned(),
            ),
            ("ORCHESTOR_CODEX_BIN".into(), "codex-falso".into()),
            ("ORCHESTOR_CLAUDE_BIN".into(), "claude-falso".into()),
            ("ORCHESTOR_AGY_BIN".into(), "agy-falso".into()),
        ])
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn listar_marca_la_misma_identidad_sin_guardar_datos_de_auth() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    for cuenta in ["cuenta-2", "otra", "sin-auth", "antigua", "rota"] {
        store.crear(cuenta).unwrap();
    }
    let predeterminada = store.ruta(PREDETERMINADA).unwrap();
    fs::create_dir_all(&predeterminada).unwrap();
    let repetida = r#"{"tokens":{"account_id":"id-falso-uno","access_token":"secreto-falso"}}"#;
    fs::write(predeterminada.join("auth.json"), repetida).unwrap();
    for (cuenta, auth) in [
        ("cuenta-2", repetida),
        ("otra", r#"{"tokens":{"account_id":"id-falso-otro","access_token":"secreto-falso"}}"#),
        ("antigua", r#"{"OPENAI_API_KEY":"clave-falsa"}"#),
        ("rota", "{"),
    ] {
        fs::write(store.ruta(cuenta).unwrap().join("auth.json"), auth).unwrap();
    }

    let (lista, huellas) = store.listar_con_huellas().unwrap();
    assert_eq!(store.listar().unwrap(), lista);
    assert_eq!(lista.iter().filter_map(|c| c.duplicada_de.as_deref()).collect::<Vec<_>>(), [PREDETERMINADA]);
    assert_eq!(lista[0].id, "cuenta-2");
    assert_eq!(lista[0].duplicada_de.as_deref(), Some(PREDETERMINADA));
    assert_eq!(huellas[PREDETERMINADA], huellas["cuenta-2"]);
    assert_ne!(huellas[PREDETERMINADA], huellas["otra"]);
    assert_eq!(huellas.len(), 3);
    assert!(huellas.values().all(|hash| hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())));
    let salida = serde_json::to_string(&lista).unwrap();
    assert!(!salida.contains("id-falso"));
    assert!(!salida.contains("secreto-falso"));
    store.crear("nueva").unwrap();
    let disco = fs::read_to_string(tmp.0.join("data/cuentas_codex.json")).unwrap();
    assert!(!disco.contains("duplicada_de"));
}

#[test]
fn listar_compara_los_datos_del_id_token_entre_perfiles_aislados() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    store.crear("primera").unwrap();
    store.crear("segunda").unwrap();
    let escribir_token = |cuenta, datos, firma| {
        let carga = URL_SAFE_NO_PAD.encode(datos);
        let auth = serde_json::json!({"tokens": {"id_token": format!("e30.{carga}.{firma}")}});
        fs::write(store.ruta(cuenta).unwrap().join("auth.json"), auth.to_string()).unwrap();
    };
    escribir_token("primera", r#"{"sub":"usuario-falso","email":"viejo@example.test"}"#, "firma-falsa-1");
    escribir_token("segunda", r#"{"sub":"usuario-falso","email":"nuevo@example.test"}"#, "firma-falsa-2");
    assert_eq!(store.listar().unwrap()[1].duplicada_de.as_deref(), Some("primera"));

    escribir_token("primera", r#"{"email":"FALSO@example.test"}"#, "firma-falsa-3");
    escribir_token("segunda", r#"{"email":"falso@example.test"}"#, "firma-falsa-4");
    assert_eq!(store.listar().unwrap()[1].duplicada_de.as_deref(), Some("primera"));

    escribir_token("segunda", r#"{"email":"distinto@example.test"}"#, "firma-falsa-5");
    assert!(store.listar().unwrap().iter().all(|c| c.duplicada_de.is_none()));
}

#[test]
fn crea_slug_y_metadatos_sin_tocar_la_predeterminada() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    let cuenta = store.crear(" Trabajo  2 ").unwrap();
    assert_eq!(cuenta.id, "trabajo-2");
    assert_eq!(cuenta.nombre, "Trabajo  2");
    assert!(!cuenta.creada.is_empty());
    assert_eq!(store.listar().unwrap(), vec![cuenta]);
    assert!(store.ruta("trabajo-2").unwrap().is_dir());
    assert_eq!(
        store.ruta(PREDETERMINADA).unwrap(),
        tmp.0.join("usuario/.codex")
    );
    assert!(!tmp.0.join("usuario").exists());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(store.ruta("trabajo-2").unwrap())
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
    }
}

#[test]
fn agy_predeterminada_usa_home_y_la_cuenta_aislada_conserva_su_raiz() {
    use crate::cuentas_agente::{AlmacenCuentas, Proveedor};
    let tmp = Temporal::nuevo();
    let home = tmp.0.join("usuario");
    let store = AlmacenCuentas::para(&tmp.0.join("data"), &home, Proveedor::Agy);
    assert_eq!(store.ruta(PREDETERMINADA).unwrap(), home);
    assert_eq!(AlmacenCuentas::para(&tmp.0.join("data"), &home, Proveedor::Claude).ruta(PREDETERMINADA).unwrap(), home.join(".claude"));
    let aislada = store.crear("trabajo").unwrap();
    let mut env = tmp.entorno();
    env.insert("CASTOR_CUENTA_AGY".into(), PREDETERMINADA.into());
    let explicita = ConfigAgentes::desde_env(&env, tmp.0.join("repo")).unwrap();
    assert_eq!(explicita.agy_home, home);
    env.remove("CASTOR_CUENTA_AGY");
    store.elegir(PREDETERMINADA).unwrap();
    assert_eq!(ConfigAgentes::desde_env(&env, tmp.0.join("repo")).unwrap().agy_home, home);
    store.elegir(&aislada.id).unwrap();
    assert_eq!(ConfigAgentes::desde_env(&env, tmp.0.join("repo")).unwrap().agy_home, store.ruta(&aislada.id).unwrap());
    assert!(!home.exists());
}

#[test]
fn almacen_parametrizado_conserva_nombres_de_cuenta_y_permisos() {
    let tmp = Temporal::nuevo();
    for (proveedor, directorio) in [(crate::cuentas_agente::Proveedor::Claude, "cuentas-claude"), (crate::cuentas_agente::Proveedor::Agy, "cuentas-agy")] {
        let store = crate::cuentas_agente::AlmacenCuentas::para(&tmp.0.join("data"), &tmp.0.join("usuario"), proveedor);
        let creada = store.crear("Trabajo B").unwrap();
        assert_eq!(creada.id, "trabajo-b");
        let ruta = store.ruta(&creada.id).unwrap();
        assert_eq!(ruta.file_name().unwrap(), "trabajo-b");
        assert!(ruta.ends_with(PathBuf::from(directorio).join("trabajo-b")));
        assert_eq!(store.elegida().unwrap(), None);
        store.elegir(&creada.id).unwrap();
        assert_eq!(store.elegida().unwrap().as_deref(), Some("trabajo-b"));
    }
}

#[test]
fn rechaza_id_invalido_duplicados_y_traversal_en_todas_las_operaciones() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    for id in [
        "",
        "../fuera",
        "..",
        "/tmp/fuera",
        "a/b",
        "a\\b",
        "a_b",
        "a;echo",
        "-a",
        "a-",
        "á",
        "AAAAAAAA",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        assert!(validar_id(id).is_err(), "{id}");
        assert!(store.ruta(id).is_err());
        assert!(store.eliminar(id).is_err());
        assert!(store.elegir(id).is_err());
    }
    for nombre in [
        "",
        "../fuera",
        "cuenta!",
        "á",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    ] {
        assert!(store.crear(nombre).is_err());
    }
    store.crear("Trabajo").unwrap();
    assert!(store.crear("TRABAJO").unwrap_err().contains("Ya existe"));
    assert!(store.crear(PREDETERMINADA).is_err());
    assert!(store.ruta("desconocida").is_err());
}

#[test]
fn seleccion_persiste_y_eliminar_borra_solo_su_cuenta_y_limpia_seleccion() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    store.crear("uno").unwrap();
    store.crear("dos").unwrap();
    assert_eq!(store.elegida().unwrap(), None);
    store.elegir("uno").unwrap();
    assert_eq!(tmp.almacen().elegida().unwrap().as_deref(), Some("uno"));
    fs::write(
        store.ruta("uno").unwrap().join("auth.json"),
        "contenido falso",
    )
    .unwrap();
    store.eliminar("uno").unwrap();
    assert_eq!(store.elegida().unwrap(), None);
    assert_eq!(store.listar().unwrap().len(), 1);
    assert!(store.ruta("dos").unwrap().is_dir());
    assert!(!tmp.0.join("data/cuentas-codex/uno").exists());
    store.elegir(PREDETERMINADA).unwrap();
    assert!(store
        .eliminar(PREDETERMINADA)
        .unwrap_err()
        .contains("no se puede eliminar"));
    assert_eq!(store.elegida().unwrap().as_deref(), Some(PREDETERMINADA));
}

#[cfg(unix)]
#[test]
fn rechaza_enlaces_de_cuenta_y_de_raiz_hacia_fuera_del_almacen() {
    use std::os::unix::fs::symlink;
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    store.crear("uno").unwrap();
    let fuera = tmp.0.join("fuera");
    fs::create_dir(&fuera).unwrap();
    fs::write(fuera.join("intacto"), "sí").unwrap();
    let entrada = tmp.0.join("data/cuentas-codex/uno");
    fs::remove_dir(&entrada).unwrap();
    symlink(&fuera, &entrada).unwrap();
    assert!(store.eliminar("uno").is_err());
    assert!(store.elegir("uno").is_err());
    fs::remove_file(&entrada).unwrap();
    fs::remove_dir(tmp.0.join("data/cuentas-codex")).unwrap();
    symlink(&fuera, tmp.0.join("data/cuentas-codex")).unwrap();
    assert!(store.crear("dos").is_err());
    assert!(fuera.join("intacto").is_file());
    assert!(!fuera.join("dos").exists());
}

#[test]
fn solicitud_codex_usa_elegida_explicita_y_fallback_con_permisos_correctos() {
    let tmp = Temporal::nuevo();
    let store = tmp.almacen();
    store.crear("uno").unwrap();
    store.crear("dos").unwrap();
    let mut env = tmp.entorno();
    let alternativa = tmp.0.join("fallback");
    env.insert(
        "ORCHESTOR_MISSION_CODEX_HOME".into(),
        alternativa.to_string_lossy().into_owned(),
    );
    let cfg = || ConfigAgentes::desde_env(&env, tmp.0.join("repo")).unwrap();
    assert_eq!(cfg().codex_home, alternativa);
    store.elegir("uno").unwrap();
    let config = cfg();
    let solicitud = construir_solicitud_codex(&config, "prueba sin ejecutar").unwrap();
    let ruta = store.ruta("uno").unwrap();
    assert!(solicitud
        .env
        .contains(&("CODEX_HOME".into(), ruta.to_string_lossy().into_owned())));
    assert!(solicitud.escritura_rw.contains(&ruta));
    assert!(solicitud.escritura_rw.contains(&ruta.join("auth.json")));
    assert!(!solicitud.escritura_rw.contains(&store.ruta("dos").unwrap()));
    assert!(!solicitud
        .escritura_rw
        .contains(&store.ruta(PREDETERMINADA).unwrap()));
    env.insert("CASTOR_CUENTA_CODEX".into(), "dos".into());
    assert_eq!(
        ConfigAgentes::desde_env(&env, tmp.0.join("repo"))
            .unwrap()
            .codex_home,
        store.ruta("dos").unwrap()
    );
    env.insert("CASTOR_CUENTA_CODEX".into(), "../fuera".into());
    assert!(ConfigAgentes::desde_env(&env, tmp.0.join("repo")).is_err());
    env.insert("CASTOR_CUENTA_CODEX".into(), PREDETERMINADA.into());
    assert_eq!(
        ConfigAgentes::desde_env(&env, tmp.0.join("repo"))
            .unwrap()
            .codex_home,
        tmp.0.join("usuario/.codex")
    );
}

#[cfg(unix)]
#[test]
fn estado_invoca_solo_login_status_en_su_home_y_no_devuelve_salida_sensible() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = Temporal::nuevo();
    let script = tmp.0.join("codex-falso");
    fs::write(&script, "#!/bin/sh\n[ \"$1 $2\" = 'login status' ] || exit 9\n[ -d \"$CODEX_HOME\" ] || exit 8\nprintf 'Logged in token-falso-que-no-debe-salir\\n' >&2\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    let categoria = crate::objetivo_proveedores::sesion_codex_en(Some(&script), &tmp.0);
    assert_eq!(categoria, crate::objetivo_proveedores::SESION_ACTIVA);
    assert!(!categoria.contains("token-falso"));
    assert_eq!(
        crate::objetivo_proveedores::sesion_codex_en(None, &tmp.0),
        crate::objetivo_proveedores::NO_INSTALADO
    );
}
