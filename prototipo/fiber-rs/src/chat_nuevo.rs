//! Cierre cooperativo de sesiones Codex en fases con un plan por pasos.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

const AJUSTE: &str = "chat_nuevo_codex.json";
const SENAL: &str = ".quimera/cerrar-sesion";
const BYTES_POR_TOKEN: usize = 4;
const UMBRAL_TOKENS: usize = 100_000;
const UMBRAL_TOKENS_CON_HERRAMIENTAS: usize = 50_000;
const UMBRAL_LLAMADAS: usize = 60;
// Una corrección debería cerrar antes: si llega aquí, la conversación ya cuesta más que releer lo necesario.
const UMBRAL_TOKENS_CORRECCION: usize = 40_000;
const UMBRAL_LLAMADAS_CORRECCION: usize = 40;
/// Título del evento que precede al inicio de una sesión de continuación.
pub(crate) const TITULO_CONTINUACION: &str = "Siguió en un chat nuevo para gastar menos";
const PENDIENTES: &str = ".quimera/correccion.json";
const MAX_PENDIENTES: usize = 16 * 1024;
pub(crate) const MAX_SESIONES: u32 = 6;
pub(crate) const CONSIGNA: &str = "\nAl terminar cada paso, después de actualizar `.quimera/avance.json` y `.quimera/estado.md`, revisa si existe `.quimera/cerrar-sesion`. Si existe y quedan pasos, termina tu turno ahí: otra sesión continuará. Revisa `avance.json` al empezar para continuar desde los pasos registrados.";
pub(crate) const CONSIGNA_CORRECCION: &str = "\nEn el comando que comprueba cada punto, revisa también si existe `.quimera/cerrar-sesion`. Si existe y todavía quedan puntos por corregir, escribe `.quimera/estado.md` con lo hecho y lo que falta, escribe `.quimera/correccion.json` con {\"pendientes\":[\"punto que falta\"]} y termina tu turno ahí: otra sesión continuará con la lista completa. Si ya no queda ninguno, no escribas `correccion.json`.";

pub fn activo(datos: &Path) -> bool {
    fs::read(datos.join(AJUSTE)).ok().as_deref() != Some(b"false")
}

pub fn guardar(datos: &Path, activo: bool) -> Result<(), String> {
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(
        &datos.join(AJUSTE),
        if activo { b"true" } else { b"false" },
    )
}

pub(crate) fn limpiar_senal(repo: &Path) {
    if crate::scope_audit::ruta_segura(repo, ".quimera").is_ok() {
        let _ = fs::remove_file(repo.join(SENAL));
        let _ = fs::remove_file(repo.join(PENDIENTES));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Medicion {
    pub tokens_estimados: usize,
    pub llamadas_herramientas: usize,
    pub tokens_reales: Option<u64>,
}

#[derive(Default)]
struct Contexto {
    bytes: usize,
    llamadas: usize,
    cierre_pedido: bool,
}

impl Contexto {
    // Los eventos de actualización vuelven a incluirse en el evento final de cada ítem.
    fn sumar(&mut self, linea: &str) {
        let Ok(evento) = serde_json::from_str::<Value>(linea) else {
            return;
        };
        if evento["type"] != "item.completed" {
            return;
        }
        let Some(item) = evento["item"].as_object() else {
            return;
        };
        let herramienta = matches!(
            item.get("type").and_then(Value::as_str),
            Some(
                "command_execution"
                    | "file_change"
                    | "mcp_tool_call"
                    | "web_search"
                    | "dynamic_tool_call"
                    | "collab_tool_call"
                    | "image_view"
            )
        );
        self.llamadas = self.llamadas.saturating_add(usize::from(herramienta));
        let mut salida = 0usize;
        for (campo, valor) in item {
            let bytes = tamano(valor);
            if matches!(
                campo.as_str(),
                "aggregated_output" | "output" | "result" | "error"
            ) || (herramienta && campo == "content")
            {
                salida = salida.saturating_add(bytes);
            } else {
                self.bytes = self.bytes.saturating_add(campo.len()).saturating_add(bytes);
            }
        }
        let tope = crate::agents::LIMITE_TOKENS_SALIDA_CODEX * BYTES_POR_TOKEN;
        self.bytes = self.bytes.saturating_add(salida.min(tope));
    }

    fn tokens(&self) -> usize {
        self.bytes.div_ceil(BYTES_POR_TOKEN)
    }

    fn conviene_cerrar(&self) -> bool {
        self.tokens() >= UMBRAL_TOKENS
            || (self.tokens() >= UMBRAL_TOKENS_CON_HERRAMIENTAS && self.llamadas >= UMBRAL_LLAMADAS)
    }

    fn conviene_cerrar_correccion(&self) -> bool {
        self.conviene_cerrar()
            || (self.tokens() >= UMBRAL_TOKENS_CORRECCION && self.llamadas >= UMBRAL_LLAMADAS_CORRECCION)
    }
}

fn tamano(valor: &Value) -> usize {
    match valor {
        Value::String(texto) => texto.len(),
        Value::Array(elementos) => elementos.iter().map(tamano).sum(),
        Value::Object(campos) => campos.iter().map(|(k, v)| k.len() + tamano(v)).sum(),
        _ => valor.to_string().len(),
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Reanudacion {
    pub tokens: usize,
    pub por_api: bool,
}

#[doc(hidden)]
pub struct Sesion {
    repo: PathBuf,
    contexto: Mutex<Contexto>,
    por_api: AtomicBool,
    pub(crate) anterior: Option<Reanudacion>,
    pub(crate) puede_pedir_cierre: bool,
    correccion: bool,
}

impl Sesion {
    pub(crate) fn nueva(
        repo: &Path,
        anterior: Option<Reanudacion>,
        puede_pedir_cierre: bool,
    ) -> Self {
        Self {
            repo: repo.into(),
            contexto: Mutex::default(),
            por_api: AtomicBool::new(false),
            anterior,
            puede_pedir_cierre,
            correccion: false,
        }
    }

    pub(crate) fn para_correccion(mut self, correccion: bool) -> Self {
        self.correccion = correccion;
        self
    }

    pub(crate) fn comenzar(&self, prompt: &str) {
        *self.contexto.lock().unwrap() = Contexto {
            bytes: prompt.len(),
            ..Default::default()
        };
    }

    pub(crate) fn registrar_autenticacion(&self, por_api: bool) {
        self.por_api.store(por_api, Ordering::Relaxed);
    }

    pub(crate) fn reanudacion(&self) -> Reanudacion {
        Reanudacion {
            tokens: self.contexto.lock().unwrap().tokens(),
            por_api: self.por_api.load(Ordering::Relaxed),
        }
    }

    pub(crate) fn observar(&self, linea: &str) {
        let mut contexto = self.contexto.lock().unwrap();
        contexto.sumar(linea);
        let conviene = if self.correccion { contexto.conviene_cerrar_correccion() } else { contexto.conviene_cerrar() };
        if self.puede_pedir_cierre && !contexto.cierre_pedido && conviene {
            contexto.cierre_pedido = self.crear_senal().is_ok();
        }
    }

    fn crear_senal(&self) -> std::io::Result<()> {
        let ruta =
            crate::scope_audit::ruta_segura(&self.repo, SENAL).map_err(std::io::Error::other)?;
        fs::create_dir_all(self.repo.join(".quimera"))?;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(ruta)?;
        Ok(())
    }

    pub(crate) fn cierre_pedido(&self) -> bool {
        self.contexto.lock().unwrap().cierre_pedido
            && crate::scope_audit::ruta_segura(&self.repo, SENAL)
                .ok()
                .is_some_and(|p| p.is_file())
    }

    pub(crate) fn medir(&self, uso: Option<&crate::provider_usage::UsoProveedor>) -> Medicion {
        let contexto = self.contexto.lock().unwrap();
        Medicion {
            tokens_estimados: contexto.tokens(),
            llamadas_herramientas: contexto.llamadas,
            tokens_reales: uso.and_then(|uso| {
                uso.entrada.zip(uso.salida).map(|(entrada, salida)| {
                    entrada
                        .saturating_add(salida)
                        .saturating_add(uso.cache_lectura.unwrap_or(0))
                        .saturating_add(uso.cache_escritura.unwrap_or(0))
                })
            }),
        }
    }
}

pub(crate) fn terminados(repo: &Path, total: usize) -> BTreeSet<usize> {
    crate::avance_fase::leer_reporte(repo)
        .into_iter()
        .flat_map(|r| r.terminados)
        .filter(|&indice| indice < total)
        .collect()
}

/// La corrección declaró puntos sin resolver al cerrar su sesión.
pub(crate) fn correccion_pendiente(repo: &Path) -> bool {
    crate::scope_audit::ruta_segura(repo, PENDIENTES).ok()
        .and_then(|ruta| crate::relevo_fase::leer_regular(&ruta, MAX_PENDIENTES))
        .and_then(|(texto, _)| serde_json::from_str::<Value>(&texto).ok())
        .is_some_and(|v| v["pendientes"].as_array().is_some_and(|p| !p.is_empty()))
}

pub(crate) fn objetivo_permite(datos: &Path, objetivo_id: Option<&str>) -> bool {
    let Some(id) = objetivo_id else {
        return true;
    };
    let ahora = crate::cuota_espera::ahora_secs();
    crate::objetivos_store::JsonObjetivosStore::obtener_solo_lectura(datos, id)
        .is_ok_and(|o| !o.pausado && !o.cancelado && !o.vencido && o.en_horario(ahora))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn estima_una_sola_vez_y_limita_la_salida_por_herramienta() {
        let mut contexto = Contexto {
            bytes: "áZ".len(),
            ..Default::default()
        };
        let salida = "á".repeat(100_000);
        let comando = |tipo, salida: &str| {
            json!({
            "type": tipo,
            "item": {"type": "command_execution", "command": "probar", "aggregated_output": salida}
        }).to_string()
        };
        contexto.sumar(&comando("item.updated", &salida));
        assert_eq!((contexto.bytes, contexto.llamadas), (3, 0));
        contexto.sumar(&comando("item.completed", &salida));
        let bytes_tope = crate::agents::LIMITE_TOKENS_SALIDA_CODEX * BYTES_POR_TOKEN;
        assert_eq!(
            contexto.bytes,
            3 + "typecommand_executioncommandprobar".len() + bytes_tope
        );
        assert_eq!(contexto.llamadas, 1);

        let antes = contexto.bytes;
        contexto.sumar(&json!({
            "type": "item.completed", "item": {"type": "mcp_tool_call", "arguments": {"texto": "ña"},
                "result": {"content": [salida]}, "error": {"message": "fallo"}}
        }).to_string());
        assert_eq!(
            contexto.bytes - antes,
            "typemcp_tool_callargumentstextoña".len() + bytes_tope
        );
        assert_eq!(contexto.llamadas, 2);
        contexto.sumar(&json!({"type": "item.completed", "item": {"type": "agent_message", "text": "mensaje"}}).to_string());
        assert_eq!(contexto.llamadas, 2);
        assert!(contexto.bytes > antes + bytes_tope);
    }

    #[test]
    fn requiere_ambas_senales_para_cerrar_con_el_umbral_menor() {
        let mut contexto = Contexto {
            bytes: UMBRAL_TOKENS_CON_HERRAMIENTAS * BYTES_POR_TOKEN,
            ..Default::default()
        };
        contexto.llamadas = UMBRAL_LLAMADAS - 1;
        assert!(!contexto.conviene_cerrar());
        contexto.llamadas += 1;
        assert!(contexto.conviene_cerrar());
        contexto.bytes -= BYTES_POR_TOKEN;
        assert!(!contexto.conviene_cerrar());
        contexto.llamadas = 0;
        contexto.bytes = UMBRAL_TOKENS * BYTES_POR_TOKEN;
        assert!(contexto.conviene_cerrar());
    }

    #[test]
    fn la_correccion_cierra_antes_y_tambien_exige_ambas_senales() {
        let mut contexto = Contexto {
            bytes: UMBRAL_TOKENS_CORRECCION * BYTES_POR_TOKEN,
            llamadas: UMBRAL_LLAMADAS_CORRECCION,
            ..Default::default()
        };
        assert!(contexto.conviene_cerrar_correccion());
        assert!(!contexto.conviene_cerrar());
        contexto.llamadas -= 1;
        assert!(!contexto.conviene_cerrar_correccion());
        contexto.llamadas += 1;
        contexto.bytes -= BYTES_POR_TOKEN;
        assert!(!contexto.conviene_cerrar_correccion());
    }
}
