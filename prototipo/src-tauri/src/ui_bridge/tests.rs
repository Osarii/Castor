use super::js::*;
use serde_json::json;


#[test] fn token_constante_y_valido() {
    let esperado = "0123456789abcdef0123456789abcdef";
    assert!(valida_token(esperado, esperado));
    assert!(!valida_token("x", esperado));
    assert!(!valida_token("1123456789abcdef0123456789abcdef", esperado));
    assert!(!valida_token("0123456789abcdef0123456789abcde0", esperado));
}
#[test] fn limita_parametros() { assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"ok"})).is_ok()); assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"x".repeat(MAX_TEXT+1)})).is_err()); }
#[test]
fn escribir_mide_16000_bytes_utf8() {
    let mut texto = "á\"\n".repeat(4_000);
    assert_eq!(texto.len(), 16_000);
    let input = json!({"accion": "escribir", "ref": "e1", "texto": texto});
    assert!(js_accion(&input).unwrap().contains(&serde_json::to_string(&texto).unwrap()));

    texto.push('x');
    assert_eq!(texto.len(), 16_001);
    assert!(js_accion(&json!({"accion": "escribir", "ref": "e1", "texto": texto})).is_err());
}

#[test]
fn click_y_esperar_conservan_sus_limites() {
    assert!(accion_valida(&json!({"accion": "click", "ref": "x".repeat(16)})).is_ok());
    assert!(accion_valida(&json!({"accion": "click", "ref": "x".repeat(17)})).is_err());
    assert!(accion_valida(&json!({"accion": "esperar", "texto": "á".repeat(250), "timeout_ms": 30_000})).is_ok());
    assert!(accion_valida(&json!({"accion": "esperar", "texto": "á".repeat(250) + "x", "timeout_ms": 30_000})).is_err());
    assert!(accion_valida(&json!({"accion": "esperar", "texto": "x", "timeout_ms": 30_001})).is_err());
}

#[test] fn js_fijo_y_escapado() { let input=json!({"accion":"escribir","ref":"e1","texto":"'); alert(1)//"}); let js=js_accion(&input).unwrap(); assert!(js.contains("e.textContent=s") || js.contains("e.value=s")); assert!(!js.contains("eval(")); assert!(js_accion(&json!({"accion":"arbitrario","js":"alert(1)"})).is_err()); }
#[test] fn referencias_dom_persisten_por_atributo_y_validan_elementos() {
    let snapshot=js_accion(&json!({"accion":"snapshot"})).unwrap();
    assert!(snapshot.contains("data-castor-ref") && !snapshot.contains("__castorRefs"));
    let click=js_accion(&json!({"accion":"click","ref":"e31"})).unwrap();
    assert!(click.contains("document.querySelector") && click.contains("isConnected") && click.contains("scrollIntoView"));
    assert!(click.contains("ejecute ui_snapshot de nuevo"));
    let write=js_accion(&json!({"accion":"escribir","ref":"e27","texto":"buscar"})).unwrap();
    assert!(write.contains("HTMLInputElement") && write.contains("HTMLTextAreaElement") && write.contains("input") && write.contains("change"));
}
#[test] fn limite_cuerpo() { assert_eq!(MAX_WAIT,30_000); }


#[test]
fn espera_usa_comprobacion_sincrona() {
    let js = js_accion(&json!({"accion":"esperar","texto":"hola","timeout_ms":100})).unwrap();
    assert!(js.contains("includes(\"hola\")") && !js.contains("Promise"));
}

#[test]
fn tecla_normaliza_alias_y_modificadores_y_rechaza_entrada_fuera_de_lista() {
    for (input, key, flags) in [
        ("Control+n", "n", "ctrlKey:true,metaKey:false,shiftKey:false,altKey:false"),
        ("Ctrl+N", "N", "ctrlKey:true,metaKey:false,shiftKey:false,altKey:false"),
        ("Meta+k", "k", "ctrlKey:false,metaKey:true,shiftKey:false,altKey:false"),
        ("⌘K", "K", "ctrlKey:false,metaKey:true,shiftKey:false,altKey:false"),
        ("Shift+Tab", "Tab", "ctrlKey:false,metaKey:false,shiftKey:true,altKey:false"),
        ("Alt+ArrowLeft", "ArrowLeft", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:true"),
        ("ESC", "Escape", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:false"),
        ("Return", "Enter", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:false"),
        ("Del", "Delete", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:false"),
        ("Space", " ", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:false"),
        (" ", " ", "ctrlKey:false,metaKey:false,shiftKey:false,altKey:false"),
        ("Meta+ ", " ", "ctrlKey:false,metaKey:true,shiftKey:false,altKey:false"),
    ] {
        let js = js_accion(&json!({"accion":"tecla","tecla":input})).unwrap();
        assert!(js.contains(&format!("k={:?}", key)), "{input}: {js}");
        assert!(js.contains(flags), "{input}: {js}");
        assert!(js.contains("keydown") && js.contains("keypress") && js.contains("keyup") && js.contains("bubbles:true") && js.contains("catch(e)") && js.contains("ok:true"));
    }
    for input in ["", "Control+", "Control+Control+n", "Ctrl+Meta+Shift+Alt+Control+F1", "alert(1)", "F13", "Control+Control"] {
        assert!(accion_valida(&json!({"accion":"tecla","tecla":input})).is_err(), "{input}");
    }
}

#[test]
fn tecla_emite_eventos_dom_completos_y_despacha_desde_el_elemento_activo_y_burbujea_a_window() {
    for (input, key, code, key_code) in [("Meta+k", "k", "KeyK", 75), ("Control+n", "n", "KeyN", 78), ("Meta+Shift+j", "j", "KeyJ", 74)] {
        let js = js_accion(&json!({"accion":"tecla","tecla":input})).unwrap();
        assert!(js.contains(&format!("k={key:?},c={code:?}")) && js.contains(&format!("keyCode:{key_code},which:{key_code}")), "{js}");
        assert!(js.contains("location:0,cancelable:true,composed:true"));
        assert!(js.contains("(document.activeElement||document.body).dispatchEvent") && js.contains("bubbles:true") && js.contains("catch(e)"));
    }
}

#[test]
fn acciones_de_referencia_devuelven_error_controlado() {
    for accion in [json!({"accion":"click","ref":"e8"}), json!({"accion":"escribir","ref":"e8","texto":"hola"})] {
        let js = js_accion(&accion).unwrap();
        assert!(js.contains("catch(e)") && js.contains("ok:false") && js.contains("ui_snapshot de nuevo"));
    }
    assert!(accion_valida(&json!({"accion":"tecla","tecla":"Meta+z"})).is_ok());
    assert!(js_accion(&json!({"accion":"tecla","tecla":"Meta+Control+Shift+Alt+Meta+z"})).unwrap_err().contains("Combinación no admitida"));
}
