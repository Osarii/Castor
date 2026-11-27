#![cfg(feature = "javascript")]

use quimera_browser_core::javascript::{
    DomSnapshot, JavaScriptError, JavaScriptLimits, execute_script,
};
use std::time::Duration;
use tokio_util::sync::CancellationToken;

#[test]
fn script_sencillo_actualiza_dom_minimo() {
    let changes = execute_script(
        "document.title = 'actualizado'; document.body.textContent = 'hola';",
        &DomSnapshot {
            title: "inicial".into(),
            body_text: "texto".into(),
        },
        &CancellationToken::new(),
        &JavaScriptLimits::default(),
    )
    .unwrap();
    assert_eq!(changes.title, "actualizado");
    assert_eq!(changes.body_text, "hola");
}

#[test]
fn script_bucle_se_detiene_por_limite() {
    let limits = JavaScriptLimits {
        timeout: Duration::from_millis(100),
        ..JavaScriptLimits::default()
    };
    let result = execute_script(
        "while (true) {}",
        &DomSnapshot::default(),
        &CancellationToken::new(),
        &limits,
    );
    assert!(matches!(result, Err(JavaScriptError::TimedOut)));
}
