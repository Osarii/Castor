use super::*;
use crate::objetivos::{EsperaCuota, NuevoObjetivo, Politica, TareaInput, Variante};

fn objetivo() -> Objetivo {
    NuevoObjetivo {
        cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
        solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "x".into(), politica: Politica::default(),
        tareas: vec![TareaInput {
            id: "f".into(), criterio: "f".into(), depende_de: vec![], revision_manual: false,
            archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto: serde_json::json!({}) }],
        }],
    }.construir()
}

fn agotar(o: &mut Objetivo, data: &Path, ahora: u64) {
    registrar(o, 0);
    o.tareas[0].espera_cuota = Some(EsperaCuota { agente: "codex".into(), hasta_unix: ahora + 900, hora_conocida: false });
    rotar_en(o, 0, data, data, ahora);
}

#[test]
fn pasa_a_la_otra_cuenta_y_espera_solo_cuando_todas_se_agotan() {
    let data = std::env::temp_dir().join(format!("rotar-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(data.join("cuentas-codex/cuenta-2")).unwrap();
    std::fs::write(data.join("cuentas-codex/cuenta-2/auth.json"), "{}").unwrap();
    std::fs::create_dir_all(data.join(".codex")).unwrap();
    std::fs::write(data.join("cuentas_codex.json"),
        r#"[{"id":"cuenta-2","nombre":"cuenta 2","creada":"2026-12-14T00:00:00Z"}]"#).unwrap();

    let mut o = objetivo();
    agotar(&mut o, &data, 1000);
    assert_eq!(o.cuenta_codex.as_deref(), Some("cuenta-2"));
    assert!(o.tareas[0].espera_cuota.is_none());
    assert_eq!(o.avisos.len(), 1);

    agotar(&mut o, &data, 1001);
    assert!(o.tareas[0].espera_cuota.is_some(), "sin cuentas libres debe seguir esperando");

    agotar(&mut o, &data, 5000);
    assert_eq!(o.cuenta_codex.as_deref(), Some("predeterminada"), "pasado el plazo vuelve a probar");
    registrar(&mut o, 0);
    o.tareas[0].espera_cuota = Some(EsperaCuota { agente: "codex".into(), hasta_unix: 100_000, hora_conocida: true });
    rotar_en(&mut o, 0, &data, &data, 5001);
    let espera = o.tareas[0].espera_cuota.as_ref().expect("todas agotadas");
    assert_eq!((espera.hasta_unix, espera.hora_conocida), (5901, false), "no espera una hora lejana");
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn comparte_la_espera_entre_perfiles_codex_y_rota_a_una_identidad_distinta() {
    let data = std::env::temp_dir().join(format!("rotar-{}", uuid::Uuid::new_v4()));
    let almacen = AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("cuenta-2").unwrap();
    almacen.crear("otra").unwrap();
    let predeterminada = almacen.ruta(PREDETERMINADA).unwrap();
    let duplicada = almacen.ruta("cuenta-2").unwrap().join("auth.json");
    std::fs::create_dir_all(&predeterminada).unwrap();
    let repetida = r#"{"tokens":{"account_id":"id-falso-compartido","access_token":"token-falso"}}"#;
    std::fs::write(predeterminada.join("auth.json"), repetida).unwrap();
    std::fs::write(&duplicada, repetida).unwrap();
    std::fs::write(almacen.ruta("otra").unwrap().join("auth.json"),
        r#"{"tokens":{"account_id":"id-falso-distinto"}}"#).unwrap();

    let mut o = objetivo();
    o.cuenta_codex = Some("cuenta-2".into());
    agotar(&mut o, &data, 1000);
    assert_eq!(o.cuenta_codex.as_deref(), Some("otra"));
    assert!(o.tareas[0].espera_cuota.is_none());
    agotar(&mut o, &data, 1001);
    assert!(o.tareas[0].espera_cuota.is_some());
    let registro = std::fs::read_to_string(data.join(ARCHIVO)).unwrap();
    assert!(!registro.contains("id-falso"));
    assert!(!registro.contains("token-falso"));

    std::fs::write(data.join(ARCHIVO), r#"{"codex/cuenta-2":1900}"#).unwrap();
    agotar(&mut o, &data, 1002);
    assert!(o.tareas[0].espera_cuota.is_some(), "la espera anterior por perfil alcanza a la predeterminada");

    std::fs::write(duplicada, r#"{"tokens":{"account_id":"id-falso-nuevo"}}"#).unwrap();
    agotar(&mut o, &data, 1003);
    assert_eq!(o.cuenta_codex.as_deref(), Some("cuenta-2"), "la sesión nueva tiene cuota propia");
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);
}

#[cfg(target_os = "macos")]
#[test]
fn claude_no_rota_a_una_cuenta_sin_sesion() {
    let data = std::env::temp_dir().join(format!("rotar-{}", uuid::Uuid::new_v4()));
    let cuenta = data.join("cuentas-claude/propia");
    std::fs::create_dir_all(&cuenta).unwrap();
    std::fs::create_dir_all(data.join(".claude")).unwrap();
    std::fs::write(data.join("cuentas_claude.json"),
        r#"[{"id":"propia","nombre":"propia","creada":"2026-12-14T00:00:00Z"}]"#).unwrap();
    assert!(!puede_trabajar(Proveedor::Claude, &data.join(".claude"))
        || std::env::var_os("ANTHROPIC_API_KEY").is_some() || std::env::var_os("CLAUDE_CODE_OAUTH_TOKEN").is_some());
    std::fs::write(cuenta.join("oauth-token"), "x").unwrap();
    assert!(puede_trabajar(Proveedor::Claude, &cuenta));
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn codex_sin_auth_json_no_se_elige() {
    let data = std::env::temp_dir().join(format!("rotar-{}", uuid::Uuid::new_v4()));
    let almacen = AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("sin-auth").unwrap();
    almacen.crear("con-auth").unwrap();
    let con_auth = almacen.ruta("con-auth").unwrap();
    std::fs::create_dir_all(almacen.ruta(PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(con_auth.join("auth.json"), "{}").unwrap();

    assert!(!perfil_disponible(Proveedor::Codex, "sin-auth", &almacen.ruta("sin-auth").unwrap()));
    assert!(perfil_disponible(Proveedor::Codex, "con-auth", &con_auth));
    assert!(perfil_disponible(Proveedor::Codex, PREDETERMINADA, &almacen.ruta(PREDETERMINADA).unwrap()));

    let mut o = objetivo();
    agotar(&mut o, &data, 1000);
    assert_eq!(o.cuenta_codex.as_deref(), Some("con-auth"));
    assert!(o.tareas[0].espera_cuota.is_none());
    let _ = std::fs::remove_dir_all(&data);
}

#[test]
fn cuenta_fijada_no_rota() {
    let data = std::env::temp_dir().join(format!("rotar-{}", uuid::Uuid::new_v4()));
    let almacen = AlmacenCuentas::nuevo(&data, &data);
    almacen.crear("cuenta-2").unwrap();
    std::fs::create_dir_all(almacen.ruta(PREDETERMINADA).unwrap()).unwrap();
    std::fs::write(almacen.ruta("cuenta-2").unwrap().join("auth.json"), "{}").unwrap();

    let mut o = objetivo();
    o.tareas[0].cuenta = Some(PREDETERMINADA.into());
    agotar(&mut o, &data, 1000);
    assert_eq!(o.cuenta_codex, None);
    assert!(o.tareas[0].espera_cuota.is_some());
    assert!(o.avisos.is_empty());
    let _ = std::fs::remove_dir_all(&data);
}
