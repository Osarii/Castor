use fiber_rs::mcp::analizar_tecla;
use serde_json::Value;

pub(super) const MAX_TEXT: usize = 8_000;
pub(super) const MAX_WAIT: u64 = 30_000;

pub(super) fn valida_token(token: &str, esperado: &str) -> bool {
    let (a, b) = (token.as_bytes(), esperado.as_bytes());
    if a.len() != b.len() { return false; }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= std::hint::black_box(x ^ y);
    }
    std::hint::black_box(diff) == 0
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
        "tecla" if v["tecla"].as_str().is_some_and(|s| analizar_tecla(s).is_some()) => Ok(accion),
        "tecla" => Err("Combinación no admitida: use una tecla permitida con hasta cuatro modificadores distintos (Control, Meta, Shift, Alt)"),
        _ => Err("Acción o parámetros inválidos"),
    }
}

pub(super) fn js_accion(v: &Value) -> Result<String, &'static str> {
    let a = accion_valida(v)?;
    let literal = |key: &str| serde_json::to_string(&v[key]).unwrap_or_else(|_| "null".into());
    let script = match a {
        "snapshot" => r#"(()=>{document.querySelectorAll('[data-castor-ref]').forEach(e=>e.removeAttribute('data-castor-ref'));const vis=e=>{if(e.closest('[hidden], [inert], [aria-hidden="true"]'))return false;const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'};const es=[...document.querySelectorAll('button,summary,a[href],input,textarea,select,[role="button"],[role="link"],[role="checkbox"],[role="radio"],[role="tab"],h1,h2,h3,h4,h5,h6')].filter(vis).slice(0,300);const refs=es.map((e,i)=>{const ref='e'+(i+1);e.setAttribute('data-castor-ref',ref);return ref});return {titulo:document.title,url:location.href,elementos:es.map((e,i)=>({ref:refs[i],rol:e.getAttribute('role')||({BUTTON:'button',A:'link',INPUT:'textbox',TEXTAREA:'textbox',SELECT:'combobox'}[e.tagName]||e.tagName.toLowerCase()),texto:(e.innerText||(e.type==='password'?'':e.value)||e.getAttribute('aria-label')||'').trim().slice(0,120),habilitado:!e.disabled,visible:true}))}})()"#.to_owned(),
        "click" => format!("(()=>{{try{{const ref={},e=[...document.querySelectorAll('[data-castor-ref]')].find(e=>e.getAttribute('data-castor-ref')===ref),visible=e=>{{if(!e?.isConnected||e.closest('[hidden], [inert], [aria-hidden=true]'))return false;const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'}};if(!visible(e))throw Error('No se encontró la referencia '+ref+' o ya no está visible; ejecute ui_snapshot de nuevo');e.scrollIntoView({{block:'center',inline:'center'}});e.click();return {{ok:true}}}}catch(e){{return {{ok:false,error:String(e?.message||e)}}}}}})()", literal("ref")),
        "escribir" => format!("(()=>{{try{{const ref={},e=[...document.querySelectorAll('[data-castor-ref]')].find(e=>e.getAttribute('data-castor-ref')===ref),visible=e=>{{if(!e?.isConnected||e.closest('[hidden], [inert], [aria-hidden=true]'))return false;const r=e.getBoundingClientRect(),s=getComputedStyle(e);return r.width>0&&r.height>0&&s.visibility!=='hidden'&&s.display!=='none'}};if(!visible(e))throw Error('No se encontró la referencia '+ref+' o ya no está visible; ejecute ui_snapshot de nuevo');if(!(e instanceof HTMLInputElement||e instanceof HTMLTextAreaElement||e.isContentEditable))throw Error('La referencia '+ref+' no es un campo editable; ejecute ui_snapshot de nuevo');e.focus();const s={};if(e.isContentEditable)e.textContent=s;else{{const p=Object.getOwnPropertyDescriptor(Object.getPrototypeOf(e),'value')?.set;p?p.call(e,s):e.value=s}}e.dispatchEvent(new Event('input',{{bubbles:true}}));e.dispatchEvent(new Event('change',{{bubbles:true}}));{}return {{ok:true}}}}catch(e){{return {{ok:false,error:String(e?.message||e)}}}}}})()", literal("ref"), literal("texto"), if v["enviar"]==true { "e.dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true}));e.form?.requestSubmit();" } else { "" }),
        "tecla" => {
            let (key, mods) = analizar_tecla(v["tecla"].as_str().unwrap_or("")).ok_or("Tecla inválida")?;
            let flags = format!("ctrlKey:{},metaKey:{},shiftKey:{},altKey:{}", mods[0], mods[1], mods[2], mods[3]);
            let code = if key.len() == 1 && key.as_bytes()[0].is_ascii_alphabetic() { format!("Key{}", key.to_ascii_uppercase()) }
                else if key.len() == 1 && key.as_bytes()[0].is_ascii_digit() { format!("Digit{key}") }
                else if key == " " { "Space".into() } else { key.clone() };
            let key_code = match key.as_str() {
                " " => 32, "Enter" => 13, "Tab" => 9, "Escape" => 27, "Backspace" => 8, "Delete" => 46,
                "ArrowLeft" => 37, "ArrowUp" => 38, "ArrowRight" => 39, "ArrowDown" => 40,
                k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphabetic() => k.to_ascii_uppercase().as_bytes()[0] as u32,
                k if k.len() == 1 => k.as_bytes()[0] as u32,
                k if k.strip_prefix('F').is_some_and(|n| n.parse::<u8>().is_ok()) => 111 + k[1..].parse::<u32>().unwrap(),
                _ => 0,
            };
            format!("(()=>{{try{{const k={},c={};for(const t of ['keydown','keypress','keyup'])(document.activeElement||document.body).dispatchEvent(new KeyboardEvent(t,{{key:k,code:c,keyCode:{key_code},which:{key_code},location:0,cancelable:true,composed:true,{flags},bubbles:true}}));return {{ok:true}}}}catch(e){{return {{ok:false,error:String(e?.message||e)}}}}}})()", serde_json::to_string(&key).unwrap(), serde_json::to_string(&code).unwrap())
        },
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
