use super::{ContractError, Template, cargar_plantilla_local};

/// Hueco de una plantilla tal como lo ve la interfaz: qué es, de dónde sale su valor y qué dato del proyecto necesita.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct HuecoInfo {
    pub nombre: String,
    pub descripcion: String,
    /// `"proyecto"` (se rellena directo con un dato) o `"redactar"` (lo escribe el agente).
    pub origen: String,
    /// Ruta del dato del proyecto (p. ej. `empresa.nombre`) cuando el origen es `proyecto`.
    pub dato: Option<String>,
    pub opcional: bool,
}

/// Resumen de una plantilla para listarla sin renderizarla.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct PlantillaInfo {
    pub nombre: String,
    pub descripcion: String,
    pub huecos: Vec<HuecoInfo>,
    /// Archivos que escribirá la plantilla en el repositorio (con el prefijo `salida`).
    pub archivos: Vec<String>,
    pub licencia: bool,
}

/// Describe los huecos de una plantilla (todos, directos y creativos) y los archivos que generará.
pub fn describir_plantilla(nombre: &str, template: &Template) -> PlantillaInfo {
    let huecos = template
        .fields
        .iter()
        .map(|(n, f)| {
            let dato = f
                .fuente
                .as_deref()
                .and_then(|s| s.strip_prefix("proyecto."))
                .map(str::to_string);
            HuecoInfo {
                nombre: n.clone(),
                descripcion: f.description.clone(),
                origen: if dato.is_some() { "proyecto" } else { "redactar" }.into(),
                dato,
                opcional: f.opcional,
            }
        })
        .collect();
    PlantillaInfo {
        nombre: nombre.into(),
        descripcion: template.descripcion.clone(),
        huecos,
        archivos: archivos_destino(template),
        licencia: template.license.is_some(),
    }
}

/// Rutas que la misión escribirá en el repositorio (prefijo `salida` incluido, sin `plantilla.json`).
pub fn archivos_destino(template: &Template) -> Vec<String> {
    template
        .files
        .keys()
        .filter(|p| p.as_str() != "plantilla.json")
        .map(|p| match &template.salida {
            Some(prefix) => format!("{prefix}/{p}"),
            None => p.clone(),
        })
        .collect()
}

/// Lista las plantillas `.zip` de una carpeta con sus huecos. Las que no cargan se omiten con su motivo en `errores`.
pub fn listar_plantillas_locales(
    dir: &std::path::Path,
) -> (Vec<PlantillaInfo>, Vec<(String, ContractError)>) {
    let mut ok = Vec::new();
    let mut errores = Vec::new();
    let Ok(entradas) = std::fs::read_dir(dir) else {
        return (ok, errores);
    };
    let mut nombres: Vec<String> = entradas
        .flatten()
        .filter_map(|e| {
            let ruta = e.path();
            if ruta.extension()? != "zip" {
                return None;
            }
            Some(ruta.file_stem()?.to_str()?.to_string())
        })
        .collect();
    nombres.sort();
    for nombre in nombres {
        match cargar_plantilla_local(dir, &nombre) {
            Ok(t) => ok.push(describir_plantilla(&nombre, &t)),
            Err(e) => errores.push((nombre, e)),
        }
    }
    (ok, errores)
}
