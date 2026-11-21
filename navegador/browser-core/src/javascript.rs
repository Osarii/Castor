//! Optional, isolated JavaScript execution with a deliberately tiny DOM surface.
//!
//! Scripts never receive a network client, filesystem, timers, or host callbacks.
//! The runtime enforces source, heap, wall-clock, and DOM value limits.
use std::{
    sync::Arc,
    time::{Duration, Instant},
};

use rquickjs::{Context, Object, Runtime};
use thiserror::Error;
use tokio_util::sync::CancellationToken;

#[derive(Clone, Debug)]
pub struct JavaScriptLimits {
    pub max_script_bytes: usize,
    pub max_heap_bytes: usize,
    pub max_dom_value_bytes: usize,
    pub timeout: Duration,
    pub max_stack_bytes: usize,
}

impl Default for JavaScriptLimits {
    fn default() -> Self {
        Self {
            max_script_bytes: 256 * 1024,
            max_heap_bytes: 16 * 1024 * 1024,
            max_dom_value_bytes: 64 * 1024,
            timeout: Duration::from_millis(250),
            max_stack_bytes: 256 * 1024,
        }
    }
}

/// The only DOM state exposed to a script. Values are copied into an isolated JS context.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DomSnapshot {
    pub title: String,
    pub body_text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DomChanges {
    pub title: String,
    pub body_text: String,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum JavaScriptError {
    #[error("script supera el límite de {limit} bytes")]
    ScriptTooLarge { limit: usize },
    #[error("valor DOM supera el límite de {limit} bytes")]
    DomValueTooLarge { limit: usize },
    #[error("ejecución JavaScript cancelada")]
    Cancelled,
    #[error("tiempo JavaScript agotado")]
    TimedOut,
    #[error("límite de memoria JavaScript alcanzado o error de ejecución: {0}")]
    Runtime(String),
}

/// Executes one inline script. A fresh runtime per call prevents state leaking between pages.
pub fn execute_script(
    source: &str,
    dom: &DomSnapshot,
    cancellation: &CancellationToken,
    limits: &JavaScriptLimits,
) -> Result<DomChanges, JavaScriptError> {
    if source.len() > limits.max_script_bytes {
        return Err(JavaScriptError::ScriptTooLarge {
            limit: limits.max_script_bytes,
        });
    }
    if dom.title.len() > limits.max_dom_value_bytes
        || dom.body_text.len() > limits.max_dom_value_bytes
    {
        return Err(JavaScriptError::DomValueTooLarge {
            limit: limits.max_dom_value_bytes,
        });
    }
    if cancellation.is_cancelled() {
        return Err(JavaScriptError::Cancelled);
    }

    let runtime = Runtime::new().map_err(runtime_error)?;
    runtime.set_memory_limit(limits.max_heap_bytes.max(1));
    runtime.set_max_stack_size(limits.max_stack_bytes.max(1));
    let deadline = Instant::now() + limits.timeout;
    let cancelled = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let timed_out = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let cancel_flag = cancelled.clone();
    let timeout_flag = timed_out.clone();
    let token = cancellation.clone();
    runtime.set_interrupt_handler(Some(Box::new(move || {
        if token.is_cancelled() {
            cancel_flag.store(true, std::sync::atomic::Ordering::Relaxed);
            true
        } else if Instant::now() >= deadline {
            timeout_flag.store(true, std::sync::atomic::Ordering::Relaxed);
            true
        } else {
            false
        }
    })));

    let context = Context::full(&runtime).map_err(runtime_error)?;
    let evaluation = context.with(|ctx| {
        let document = Object::new(ctx.clone())?;
        document.set("title", dom.title.as_str())?;
        let body = Object::new(ctx.clone())?;
        body.set("textContent", dom.body_text.as_str())?;
        document.set("body", body)?;
        ctx.globals().set("document", document.clone())?;
        ctx.eval::<(), _>(source)?;
        let title = document.get::<_, String>("title")?;
        let body = document.get::<_, Object>("body")?;
        let body_text = body.get::<_, String>("textContent")?;
        Ok::<_, rquickjs::Error>((title, body_text))
    });

    if cancelled.load(std::sync::atomic::Ordering::Relaxed) || cancellation.is_cancelled() {
        return Err(JavaScriptError::Cancelled);
    }
    if timed_out.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(JavaScriptError::TimedOut);
    }
    let (title, body_text) = evaluation.map_err(runtime_error)?;
    if title.len() > limits.max_dom_value_bytes || body_text.len() > limits.max_dom_value_bytes {
        return Err(JavaScriptError::DomValueTooLarge {
            limit: limits.max_dom_value_bytes,
        });
    }
    Ok(DomChanges { title, body_text })
}

fn runtime_error(error: impl std::fmt::Display) -> JavaScriptError {
    JavaScriptError::Runtime(error.to_string())
}
