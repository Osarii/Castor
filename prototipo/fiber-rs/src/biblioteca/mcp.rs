//! Despacho seguro de herramientas `biblioteca_*` (solo lectura desde MCP; toda instalación o
//! aprobación se hace únicamente por la persona desde la interfaz de Quimera).
use serde_json::{json, Value};
use std::path::Path;

const ACCIONES_LECTURA_MCP: &[&str] = &[
    "estado_cache",
    "buscar_cache",
    "detalle_cache",
    "ranking_cache",
    "rankings_resumen_cache",
    "empresas_cache",
    "empresa_detalle_cache",
    "listar_instalados",
    "detalle_instalado",
    "listar_reforzados",
    "detalle_reforzado",
    "estado_agentes",
];

const ACCIONES_SOLO_HUMANO: &[&str] = &[
    "preparar_instalacion",
    "aprobar_instalacion",
    "descartar_propuesta",
    "quitar_instalado",
    "preparar_reforzado",
    "aprobar_reforzado",
    "descartar_propuesta_reforzada",
    "activar_reforzado",
    "desactivar_reforzado",
    "quitar_reforzado",
    "seleccionar_skills_locales",
    "limpiar_cache",
];

fn herramienta(nombre: &str, descripcion: &str, props: Value, required: &[&str]) -> Value {
    json!({
        "name": nombre,
        "description": descripcion,
        "inputSchema": {
            "type": "object",
            "properties": props,
            "required": required,
            "additionalProperties": false
        }
    })
}

/// Anuncia únicamente las herramientas de solo lectura de la biblioteca en `tools/list`.
/// Las acciones que instalan, aprueban, activan, quitan o limpian nunca se exponen por MCP.
pub fn herramientas() -> Vec<Value> {
    vec![
        herramienta(
            "biblioteca_estado_cache",
            "Consulta el estado y vigencia de la caché local del catálogo, rankings y empresas.",
            json!({}),
            &[],
        ),
        herramienta(
            "biblioteca_buscar_cache",
            "Busca y filtra elementos en la caché local del catálogo de la biblioteca.",
            json!({
                "tipo": { "type": "string", "description": "Tipo de elemento (todos, skills, agents, commands, mcps, plugins, settings, hooks, mods)." },
                "categoria": { "type": "string", "description": "Subcategoría o 'todas'." },
                "seguridad": { "type": "string", "description": "Filtro de revisión (todos, SAFE, CAUTION, DO_NOT_INSTALL, sin_revision)." },
                "texto": { "type": "string", "description": "Texto libre para buscar por nombre, descripción, ruta o autor." },
                "pagina": { "type": "integer", "minimum": 1 },
                "limite": { "type": "integer", "minimum": 1, "maximum": 100 }
            }),
            &[],
        ),
        herramienta(
            "biblioteca_detalle_cache",
            "Obtiene el detalle completo de un elemento guardado en la caché local del catálogo.",
            json!({
                "id": { "type": "string", "minLength": 1, "description": "Identificador del elemento en el catálogo." }
            }),
            &["id"],
        ),
        herramienta(
            "biblioteca_ranking_cache",
            "Consulta un ranking en caché (día, semana, en subida o más instalados).",
            json!({
                "lista": { "type": "string", "description": "Ranking a consultar: dia, semana, subida o instalados." },
                "tipo": { "type": "string", "description": "Filtro opcional por tipo de elemento." },
                "limite": { "type": "integer", "minimum": 1, "maximum": 100 }
            }),
            &[],
        ),
        herramienta(
            "biblioteca_rankings_resumen_cache",
            "Consulta el resumen combinado de rankings en caché (día, semana, subida e instalados).",
            json!({
                "tipo": { "type": "string", "description": "Filtro opcional por tipo de elemento." },
                "limite": { "type": "integer", "minimum": 1, "maximum": 100 }
            }),
            &[],
        ),
        herramienta(
            "biblioteca_empresas_cache",
            "Lista empresas (oficiales y comunidad) guardadas en la caché local.",
            json!({
                "origen": { "type": "string", "description": "Filtro de origen: todas, oficiales o comunidad." },
                "texto": { "type": "string", "description": "Texto libre para filtrar empresas." },
                "orden": { "type": "string", "description": "Criterio de ordenación." },
                "limite": { "type": "integer", "minimum": 1, "maximum": 200 }
            }),
            &[],
        ),
        herramienta(
            "biblioteca_empresa_detalle_cache",
            "Obtiene el detalle y componentes declarados de una empresa en caché.",
            json!({
                "slug": { "type": "string", "minLength": 1, "description": "Identificador (slug) de la empresa." }
            }),
            &["slug"],
        ),
        herramienta(
            "biblioteca_listar_instalados",
            "Lista skills, agentes y comandos instalados localmente en un proyecto.",
            json!({
                "proyectoId": { "type": "string", "minLength": 1, "description": "Identificador del proyecto." },
                "tipo": { "type": "string", "description": "Filtro opcional por tipo (skills, agents, commands)." },
                "texto": { "type": "string", "description": "Filtro opcional de texto." }
            }),
            &["proyectoId"],
        ),
        herramienta(
            "biblioteca_detalle_instalado",
            "Lee el detalle, hashes y archivos locales de un elemento instalado en un proyecto.",
            json!({
                "proyectoId": { "type": "string", "minLength": 1, "description": "Identificador del proyecto." },
                "id": { "type": "string", "minLength": 1, "description": "Identificador del elemento instalado." }
            }),
            &["proyectoId", "id"],
        ),
        herramienta(
            "biblioteca_listar_reforzados",
            "Lista MCPs y plugins instalados con aprobación reforzada en un proyecto.",
            json!({
                "proyectoId": { "type": "string", "minLength": 1, "description": "Identificador del proyecto." },
                "tipo": { "type": "string", "description": "Filtro opcional por tipo (mcps, plugins)." },
                "texto": { "type": "string", "description": "Filtro opcional de texto." }
            }),
            &["proyectoId"],
        ),
        herramienta(
            "biblioteca_detalle_reforzado",
            "Lee el detalle y análisis de seguridad de un MCP o plugin instalado en un proyecto.",
            json!({
                "proyectoId": { "type": "string", "minLength": 1, "description": "Identificador del proyecto." },
                "id": { "type": "string", "minLength": 1, "description": "Identificador del MCP o plugin." }
            }),
            &["proyectoId", "id"],
        ),
        herramienta(
            "biblioteca_estado_agentes",
            "Consulta el estado de entrega de instalados a agentes y reglas activas para un proyecto.",
            json!({
                "proyectoId": { "type": "string", "minLength": 1, "description": "Identificador del proyecto." }
            }),
            &["proyectoId"],
        ),
    ]
}

pub fn llamar(data: &Path, nombre: &str, datos: Value) -> Result<Value, String> {
    let Some(accion) = nombre.strip_prefix("biblioteca_") else {
        return Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into());
    };
    if ACCIONES_SOLO_HUMANO.contains(&accion) {
        return Err(
            "BIBLIOTECA_APROBACION: solo la persona desde Quimera puede aprobar, instalar, activar o modificar la biblioteca."
                .into(),
        );
    }
    if !ACCIONES_LECTURA_MCP.contains(&accion) {
        return Err("BIBLIOTECA_ACCION: acción desconocida de biblioteca".into());
    }
    let carpeta = super::aportes::resolver_carpeta_biblioteca(data)
        .unwrap_or_else(|| data.to_path_buf());
    super::comando(&carpeta, accion, datos)
}
