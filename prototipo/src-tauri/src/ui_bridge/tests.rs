use super::js::*;
use serde_json::json;


#[test] fn token_constante_y_valido() { assert!(valida_token("0123456789abcdef0123456789abcdef","0123456789abcdef0123456789abcdef")); assert!(!valida_token("x","0123456789abcdef0123456789abcdef")); }
#[test] fn limita_parametros() { assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"ok"})).is_ok()); assert!(accion_valida(&json!({"accion":"escribir","ref":"e1","texto":"x".repeat(MAX_TEXT+1)})).is_err()); }
#[test] fn js_fijo_y_escapado() { let input=json!({"accion":"escribir","ref":"e1","texto":"'); alert(1)//"}); let js=js_accion(&input).unwrap(); assert!(js.contains("e.textContent=s") || js.contains("e.value=s")); assert!(!js.contains("eval(")); assert!(js_accion(&json!({"accion":"arbitrario","js":"alert(1)"})).is_err()); }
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
    ] {
        let js = js_accion(&json!({"accion":"tecla","tecla":input})).unwrap();
        assert!(js.contains(&format!("k={:?}", key)), "{input}: {js}");
        assert!(js.contains(flags), "{input}: {js}");
        assert!(js.contains("keydown") && js.contains("keypress") && js.contains("keyup") && js.contains("bubbles:true"));
    }
    for input in ["", "Control+", "Control+Control+n", "Ctrl+Meta+Shift+Alt+Control+F1", "alert(1)", "F13", "Control+Control"] {
        assert!(accion_valida(&json!({"accion":"tecla","tecla":input})).is_err(), "{input}");
    }
}
