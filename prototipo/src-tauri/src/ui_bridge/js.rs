use subtle::ConstantTimeEq;
use serde_json::Value;

pub(super) const MAX_TEXT: usize = 8_000;
pub(super) const MAX_WAIT: u64 = 30_000;

pub(super) fn valida_token(token: &str, esperado: &str) -> bool {
    token.len() == esperado.len() && token.as_bytes().ct_eq(esperado.as_bytes()).into()
}

pub(super) fn accion_valida(v: &Value) -> Result<&str, &'static str> {
    let accion = v["accion"].as_str().ok_or("Acción requerida")?;
    match accion {
        "snapshot" | "texto" => Ok(accion),
        "click" if v["ref"].as_str().is_some_and(|s| s.len() <= 16) => Ok(accion),
        "escribir" if v["ref"].as_str().is_some_and(|s| s.len() <= 16)
            && v["texto"].as_str().is_some_and(|s| s.len() <= MAX_TEXT) => Ok(accion),
        "esperar" if v["texto"].as_str().is_some_and(|s| !s.is_empty() && s.len() <= 500)
            && v["timeout_ms"].as_u64().is_some_and(|n| n <= MAX_WAIT) => Ok(accion),
        "tecla" if matches!(v["tecla"].as_str(), Some("Enter" | "Tab" | "Escape" | "ArrowUp" | "ArrowDown" | "ArrowLeft" | "ArrowRight" | "Backspace" | "Delete")) => Ok(accion),
        _ => Err("Acción o parámetros inválidos"),
    }
}

pub(super) fn js_accion(v: &Value) -> Result<String, &'static str> {
    let a = accion_valida(v)?;
    let literal = |key: &str| serde_json::to_string(&v[key]).unwrap_or_else(|_| "null".into());
    let script = match a {
        "snapshot" => r#"(()=>{const vis=e=>{const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'};const es=[...document.querySelectorAll('button,a[href],input,textarea,select,[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="tab"],h1,h2,h3,h4,h5,h6')].filter(vis).slice(0,300);window.__castorRefs=new Map(es.map((e,i)=>['e'+(i+1),e]));return {titulo:document.title,url:location.href,elementos:es.map((e,i)=>({ref:'e'+(i+1),rol:e.getAttribute('role')||({BUTTON:'button',A:'link',INPUT:'textbox',TEXTAREA:'textbox',SELECT:'combobox'}[e.tagName]||e.tagName.toLowerCase()),texto:(e.innerText||e.value||e.getAttribute('aria-label')||'').trim().slice(0,120),habilitado:!e.disabled,visible:true}))}})()"#.to_owned(),
        "click" => format!("(()=>{{const e=window.__castorRefs?.get({});if(!e)throw Error('Referencia caducada');e.click();return {{}}}})()", literal("ref")),
        "escribir" => format!("(()=>{{const e=window.__castorRefs?.get({});if(!e)throw Error('Referencia caducada');e.focus();const s={};if(e.isContentEditable)e.textContent=s;else{{const p=Object.getOwnPropertyDescriptor(Object.getPrototypeOf(e),'value')?.set;p?p.call(e,s):e.value=s}}e.dispatchEvent(new Event('input',{{bubbles:true}}));e.dispatchEvent(new Event('change',{{bubbles:true}}));{}return {{}}}})()", literal("ref"), literal("texto"), if v["enviar"]==true { "e.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));e.form?.requestSubmit();" } else { "" }),
        "tecla" => format!("(()=>{{const e=document.activeElement||document.body,k={};for(const t of ['keydown','keypress','keyup'])e.dispatchEvent(new KeyboardEvent(t,{{key:k,bubbles:true}}));return {{}}}})()", literal("tecla")),
        "texto" => "(()=>({texto:(document.body?.innerText||'').slice(0,20000)}))()".into(),
        "esperar" => js_contiene(&v["texto"]),
        _ => return Err("Acción inválida"),
    };
    Ok(script)
}


/// Comprobación síncrona (sin Promise: `eval_with_callback` no resuelve promesas en WKWebView).
pub(super) fn js_contiene(texto: &Value) -> String {
    let t = serde_json::to_string(texto).unwrap_or_else(|_| "\"\"".into());
    format!("(()=>({{encontrado:(document.body?.innerText||'').includes({t})}}))()")
}
