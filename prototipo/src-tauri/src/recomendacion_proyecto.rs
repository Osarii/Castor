//! Validación de recomendaciones de tipo de proyecto, stack y palabras clave para skills.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const TIPOS_PROYECTO: &[&str] = &[
    "landing",
    "sitio_web",
    "tienda",
    "erp",
    "crm",
    "panel_admin",
    "api",
    "app_movil",
    "app_escritorio",
    "automatizacion",
    "datos",
    "juego",
    "otro",
];

pub const CAPAS_STACK: &[&str] = &[
    "frontend",
    "backend",
    "base_de_datos",
    "pruebas",
    "despliegue",
];

const MAX_TECNOLOGIA_CHARS: usize = 80;
const MAX_MOTIVO_CHARS: usize = 160;
const MAX_PALABRA_CHARS: usize = 40;
const MAX_PALABRAS_SKILLS: usize = 8;
const MAX_CAPAS_STACK: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapaStack {
    pub capa: String,
    pub tecnologia: String,
    #[serde(default)]
    pub motivo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionPedido {
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo_proyecto: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stack: Vec<CapaStack>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palabras_skills: Vec<String>,
}

fn es_linea_segura(texto: &str, max_chars: usize) -> bool {
    let limpio = texto.trim();
    if limpio.is_empty() || limpio.chars().count() > max_chars {
        return false;
    }
    if limpio.contains('\n') || limpio.contains('\r') || limpio.as_bytes().contains(&0) {
        return false;
    }
    !contiene_ruta_o_url(limpio) && !fiber_rs::secretos::contiene(limpio)
}

fn contiene_ruta_o_url(texto: &str) -> bool {
    let lower = texto.to_ascii_lowercase();
    if lower.starts_with('/')
        || lower.starts_with("./")
        || lower.starts_with("../")
        || lower.contains("..")
        || lower.contains('\\')
        || lower.contains("~/")
        || lower.contains("://")
        || lower.contains("http:")
        || lower.contains("https:")
        || lower.contains("file:")
        || lower.contains("javascript:")
        || lower.contains("www.")
        || lower.contains(".env")
    {
        return true;
    }
    for prefijo in ["/etc/", "/usr/", "/var/", "/tmp/", "/home/", "/users/", "/root/", "c:", "d:"] {
        if lower.contains(prefijo) {
            return true;
        }
    }
    false
}

pub fn validar_tipo_proyecto(valor: Option<&str>) -> Option<String> {
    let limpio = valor?.trim().to_ascii_lowercase();
    TIPOS_PROYECTO.contains(&limpio.as_str()).then_some(limpio)
}

fn validar_capa(valor: &str) -> Option<String> {
    let limpio = valor.trim().to_ascii_lowercase();
    CAPAS_STACK.contains(&limpio.as_str()).then_some(limpio)
}

pub fn validar_revision_pedido(texto: &str) -> Result<RevisionPedido, String> {
    let texto = texto.trim();
    let json = texto
        .strip_prefix("```json")
        .and_then(|s| s.trim_end().strip_suffix("```"))
        .or_else(|| texto.strip_prefix("```").and_then(|s| s.trim_end().strip_suffix("```")))
        .unwrap_or(texto);
    let valor: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("Especificación inválida: {e}"))?;
    let prompt = valor["prompt"]
        .as_str()
        .ok_or("Falta la especificación propuesta.")?
        .trim();
    if prompt.is_empty() || prompt.len() > 16000 {
        return Err("La especificación está vacía o supera 16 KB.".into());
    }

    let tipo_proyecto = validar_tipo_proyecto(valor.get("tipo_proyecto").and_then(serde_json::Value::as_str));

    let mut stack = Vec::new();
    let mut capas_vistas = HashSet::new();
    if let Some(lista) = valor.get("stack").and_then(serde_json::Value::as_array) {
        for item in lista {
            if stack.len() >= MAX_CAPAS_STACK {
                break;
            }
            let Some(capa) = item.get("capa").and_then(serde_json::Value::as_str).and_then(validar_capa) else {
                continue;
            };
            let Some(tecnologia) = item.get("tecnologia").and_then(serde_json::Value::as_str).map(str::trim) else {
                continue;
            };
            let Some(motivo) = item.get("motivo").and_then(serde_json::Value::as_str).map(str::trim) else {
                continue;
            };
            if !es_linea_segura(tecnologia, MAX_TECNOLOGIA_CHARS) || !es_linea_segura(motivo, MAX_MOTIVO_CHARS) {
                continue;
            }
            if capas_vistas.insert(capa.clone()) {
                stack.push(CapaStack {
                    capa,
                    tecnologia: tecnologia.to_string(),
                    motivo: motivo.to_string(),
                });
            }
        }
    }

    let mut palabras_skills = Vec::new();
    let mut palabras_vistas = HashSet::new();
    if let Some(lista) = valor.get("palabras_skills").and_then(serde_json::Value::as_array) {
        for item in lista {
            if palabras_skills.len() >= MAX_PALABRAS_SKILLS {
                break;
            }
            let Some(palabra) = item.as_str().map(str::trim) else {
                continue;
            };
            if !es_linea_segura(palabra, MAX_PALABRA_CHARS) {
                continue;
            }
            let clave = palabra.to_ascii_lowercase();
            if palabras_vistas.insert(clave.clone()) {
                palabras_skills.push(clave);
            }
        }
    }

    Ok(RevisionPedido {
        prompt: prompt.to_owned(),
        tipo_proyecto,
        stack,
        palabras_skills,
    })
}

pub fn validar_stack_elegido(stack: Option<Vec<CapaStack>>) -> Result<Vec<CapaStack>, String> {
    let Some(items) = stack else {
        return Ok(Vec::new());
    };
    if items.len() > MAX_CAPAS_STACK {
        return Err("El stack elegido supera el máximo de capas permitidas.".into());
    }
    let mut salida = Vec::new();
    let mut capas = HashSet::new();
    for item in items {
        let capa = validar_capa(&item.capa).ok_or("Capa de stack inválida.")?;
        let tecnologia = item.tecnologia.trim();
        if tecnologia.is_empty() {
            continue;
        }
        if !es_linea_segura(tecnologia, MAX_TECNOLOGIA_CHARS) {
            return Err("Una tecnología del stack elegido no es válida o contiene rutas/URLs.".into());
        }
        let motivo = item.motivo.trim();
        if !motivo.is_empty() && !es_linea_segura(motivo, MAX_MOTIVO_CHARS) {
            return Err("Un motivo del stack elegido no es válido.".into());
        }
        if !capas.insert(capa.clone()) {
            return Err("No repitas capas en el stack elegido.".into());
        }
        salida.push(CapaStack {
            capa,
            tecnologia: tecnologia.to_string(),
            motivo: motivo.to_string(),
        });
    }
    Ok(salida)
}

pub fn formatear_restriccion_stack(stack: &[CapaStack]) -> Option<String> {
    if stack.is_empty() {
        return None;
    }
    let partes: Vec<String> = stack
        .iter()
        .map(|s| format!("{}: {}", s.capa, s.tecnologia))
        .collect();
    Some(format!("Usa este stack: {}.", partes.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valida_json_ampliado_completo() {
        let crudo = serde_json::json!({
            "prompt": "Sistema CRM para gestión de clientes y pipeline comercial.",
            "tipo_proyecto": "crm",
            "stack": [
                {"capa": "frontend", "tecnologia": "Svelte 5 + TypeScript", "motivo": "Tablas rápidas y estado reactivo"},
                {"capa": "backend", "tecnologia": "Rust + Axum", "motivo": "API segura con tipado estricto"},
                {"capa": "base_de_datos", "tecnologia": "PostgreSQL", "motivo": "Relaciones de clientes y reportes"}
            ],
            "palabras_skills": ["crm", "clientes", "pipeline", "tablas", "permisos", "reportes"]
        })
        .to_string();

        let rev = validar_revision_pedido(&crudo).unwrap();
        assert_eq!(rev.tipo_proyecto.as_deref(), Some("crm"));
        assert_eq!(rev.stack.len(), 3);
        assert_eq!(rev.stack[0].tecnologia, "Svelte 5 + TypeScript");
        assert_eq!(rev.palabras_skills.len(), 6);
        assert_eq!(
            formatear_restriccion_stack(&rev.stack).as_deref(),
            Some("Usa este stack: frontend: Svelte 5 + TypeScript; backend: Rust + Axum; base_de_datos: PostgreSQL.")
        );
    }

    #[test]
    fn tolera_falta_de_recomendaciones_y_descarta_datos_invalidos() {
        let solo_prompt = r#"{"prompt":"Corrige el texto del botón."}"#;
        let rev = validar_revision_pedido(solo_prompt).unwrap();
        assert_eq!(rev.prompt, "Corrige el texto del botón.");
        assert_eq!(rev.tipo_proyecto, None);
        assert!(rev.stack.is_empty());
        assert!(rev.palabras_skills.is_empty());

        let con_invalidos = serde_json::json!({
            "prompt": "Tienda en línea.",
            "tipo_proyecto": "inventado",
            "stack": [
                {"capa": "frontend", "tecnologia": "https://malicioso.test", "motivo": "No válido"},
                {"capa": "backend", "tecnologia": "/etc/passwd", "motivo": "Ruta prohibida"},
                {"capa": "invalida", "tecnologia": "Go", "motivo": "Capa cerrada"},
                {"capa": "pruebas", "tecnologia": "Bun test", "motivo": "Pruebas rápidas"}
            ],
            "palabras_skills": ["tienda", "https://url.com", "../secretos", "pagos", "catalogo", "tienda"]
        })
        .to_string();
        let rev = validar_revision_pedido(&con_invalidos).unwrap();
        assert_eq!(rev.tipo_proyecto, None);
        assert_eq!(rev.stack.len(), 1);
        assert_eq!(rev.stack[0].capa, "pruebas");
        assert_eq!(rev.palabras_skills, vec!["tienda", "pagos", "catalogo"]);
    }

    #[test]
    fn rechaza_stack_editado_con_rutas_o_urls() {
        let malo = vec![CapaStack {
            capa: "backend".into(),
            tecnologia: "https://evil.example/bin".into(),
            motivo: "".into(),
        }];
        assert!(validar_stack_elegido(Some(malo)).is_err());
    }
}
