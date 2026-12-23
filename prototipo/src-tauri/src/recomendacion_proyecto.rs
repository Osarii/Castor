//! Validación de recomendaciones de tipo de proyecto, stack y palabras clave para skills.
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

mod coherencia;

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
const MAX_DATOS_FALTANTES: usize = 5;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CapaStack {
    pub capa: String,
    pub tecnologia: String,
    #[serde(default)]
    pub motivo: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DatoFaltante {
    pub clave: String,
    pub pregunta: String,
    pub obligatorio: bool,
    /// Fase que usa el dato, cuando la pregunta llega junto con el plan.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fase: Option<String>,
}

pub const PEDIR_DATOS_FALTANTES: &str = "En datos_faltantes, lista hasta 5 datos del negocio que necesite el pedido y que la persona no dio, sin escribir «por confirmar» en el prompt. Cada objeto tiene {clave, pregunta, obligatorio}: clave en minúsculas con guiones bajos (usa nombre_negocio para la marca, negocio o proyecto), pregunta en español de una línea sin rutas ni URLs y obligatorio booleano. El nombre es obligatorio si el proyecto tiene una marca visible. Si el nombre ya aparece en el pedido, copia el nombre literal en nombre_negocio_en_pedido. Si es un cambio puntual a un proyecto existente, omite datos_faltantes.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RevisionPedido {
    pub prompt: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tipo_proyecto: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stack: Vec<CapaStack>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub palabras_skills: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub datos_faltantes: Vec<DatoFaltante>,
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

pub fn validar_revision_pedido(texto: &str, pedido: &str, proyecto_existente: bool) -> Result<RevisionPedido, String> {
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

    let mut claves = HashSet::new();
    let datos_faltantes = valor["datos_faltantes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|item| serde_json::from_value::<DatoFaltante>(item.clone()).ok())
        .filter(|dato| {
            let clave = dato.clave.as_bytes();
            clave.first().is_some_and(u8::is_ascii_lowercase)
                && clave.iter().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'_')
                && es_linea_segura(&dato.clave, MAX_PALABRA_CHARS)
                && es_linea_segura(&dato.pregunta, MAX_MOTIVO_CHARS)
                && !dato.pregunta.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}'))
                && claves.insert(dato.clave.clone())
        })
        .map(|mut dato| {
            dato.pregunta = dato.pregunta.trim().to_owned();
            dato
        })
        .take(MAX_DATOS_FALTANTES)
        .collect();

    let mut revision = RevisionPedido {
        prompt: prompt.to_owned(),
        tipo_proyecto,
        stack,
        palabras_skills,
        datos_faltantes,
    };
    coherencia::ajustar_recomendaciones(
        &mut revision,
        pedido,
        valor["nombre_negocio_en_pedido"].as_str(),
        proyecto_existente,
    );
    Ok(revision)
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

        let rev = validar_revision_pedido(&crudo, "", false).unwrap();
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
        let rev = validar_revision_pedido(solo_prompt, "", false).unwrap();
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
        let rev = validar_revision_pedido(&con_invalidos, "", false).unwrap();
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

    #[test]
    fn lee_datos_faltantes_y_descarta_entradas_invalidas() {
        let respuesta = serde_json::json!({
            "prompt": "Plan de implementación.",
            "datos_faltantes": [
                {"clave": "Nombre", "pregunta": "¿Cuál?", "obligatorio": true},
                {"clave": "telefono", "pregunta": "https://ejemplo.test", "obligatorio": false},
                {"clave": "telefono", "pregunta": "¿Cuál es el teléfono?\nSegunda línea", "obligatorio": false},
                {"clave": "telefono", "pregunta": "  ¿Cuál es el teléfono?  ", "obligatorio": false},
                {"clave": "telefono", "pregunta": "¿Qué número?", "obligatorio": true},
                {"clave": "direccion", "pregunta": "/tmp/direccion", "obligatorio": false},
                {"clave": "direccion", "pregunta": "¿Cuál es la dirección?", "obligatorio": "no"},
                {"clave": "precio_base", "pregunta": "¿Cuál es el precio?", "obligatorio": true},
                {"clave": "correo", "pregunta": "¿Cuál es el correo?", "obligatorio": false},
                {"clave": "horario", "pregunta": "¿Cuál es el horario?", "obligatorio": false},
                {"clave": "contacto", "pregunta": "¿Quién es el contacto?", "obligatorio": false},
                {"clave": "ciudad", "pregunta": "¿Cuál es la ciudad?", "obligatorio": false}
            ]
        });
        let rev = validar_revision_pedido(&respuesta.to_string(), "", false).unwrap();
        assert_eq!(rev.datos_faltantes.iter().map(|d| d.clave.as_str()).collect::<Vec<_>>(),
            ["telefono", "precio_base", "correo", "horario", "contacto"]);
        assert_eq!(rev.datos_faltantes[0].pregunta, "¿Cuál es el teléfono?");
        assert!(!rev.datos_faltantes[0].obligatorio);
        assert!(rev.datos_faltantes[1].obligatorio);
    }

    #[test]
    fn json_viejo_serializa_sin_datos_faltantes() {
        let rev = validar_revision_pedido(r#"{"prompt":"Corrige el botón."}"#, "", false).unwrap();
        assert!(rev.datos_faltantes.is_empty());
        assert_eq!(serde_json::to_value(rev).unwrap(), serde_json::json!({"prompt": "Corrige el botón."}));
        let directa: RevisionPedido = serde_json::from_str(r#"{"prompt":"Corrige el botón."}"#).unwrap();
        assert!(directa.datos_faltantes.is_empty());
    }
}
