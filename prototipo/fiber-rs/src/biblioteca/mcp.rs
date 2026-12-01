//! Despacho seguro de herramientas `biblioteca_*` (solo lectura desde MCP; toda instalación o
//! aprobación se hace únicamente por la persona desde la interfaz de Quimera).
use serde_json::Value;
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
    "limpiar_cache",
];

pub fn herramientas() -> Vec<Value> {
    vec![]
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
