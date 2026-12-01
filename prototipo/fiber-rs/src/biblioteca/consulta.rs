//! Búsqueda, filtrado, ordenación y paginación pura del catálogo de la biblioteca.
use crate::biblioteca::esquema::{
    parsear_repo_github, resolver_archivos_elemento, ArchivoElemento, CatalogoValidado,
    ContenidoPlugin, ElementoCatalogo, RecomendacionSeguridad, RevisionSeguridad, TipoElemento,
    VERSION_CATALOGO,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const LIMITE_POR_DEFECTO: usize = 48;
pub const LIMITE_MAXIMO: usize = 100;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltroCatalogo {
    pub tipo: Option<String>,
    pub categoria: Option<String>,
    pub seguridad: Option<String>,
    pub texto: Option<String>,
    pub pagina: Option<usize>,
    pub limite: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenElemento {
    pub id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub path: String,
    pub category: String,
    pub description_corta: String,
    pub author: Option<String>,
    pub license: Option<String>,
    pub downloads: u64,
    pub skillspector: Option<RevisionSeguridad>,
    pub politica: String,
    pub archivos_cantidad: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaLista {
    pub version: u32,
    pub fuente: String,
    pub actualizado_en: u64,
    pub desde_cache: bool,
    pub aviso: String,
    pub total_catalogo: usize,
    pub total_filtrados: usize,
    pub pagina: usize,
    pub total_paginas: usize,
    pub limite: usize,
    pub conteos: BTreeMap<String, usize>,
    pub categorias: Vec<String>,
    pub items: Vec<ResumenElemento>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetalleElemento {
    pub version_datos: u32,
    pub id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub path: String,
    pub category: String,
    pub description: String,
    pub author: Option<String>,
    pub repo: Option<String>,
    pub repo_github: Option<(String, String)>,
    pub version: Option<String>,
    pub license: Option<String>,
    pub keywords: Vec<String>,
    pub downloads: u64,
    pub references: Vec<String>,
    pub skillspector: Option<RevisionSeguridad>,
    pub install_command: Option<String>,
    pub contains: Option<ContenidoPlugin>,
    pub source: Option<String>,
    pub politica: String,
    pub archivos: Vec<ArchivoElemento>,
}

fn recortar_descripcion(texto: &str, max_chars: usize) -> String {
    let normalizado: String = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = normalizado.chars();
    let prefijo: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", prefijo.trim_end())
    } else {
        prefijo
    }
}

fn coincide_seguridad(elemento: &ElementoCatalogo, filtro: Option<&str>) -> bool {
    let Some(valor) = filtro.map(str::trim).filter(|s| !s.is_empty() && *s != "todos") else {
        return true;
    };
    match valor {
        "SAFE" => elemento.skillspector.as_ref().is_some_and(|r| r.recommendation == RecomendacionSeguridad::Safe),
        "CAUTION" => elemento.skillspector.as_ref().is_some_and(|r| r.recommendation == RecomendacionSeguridad::Caution),
        "DO_NOT_INSTALL" => elemento.skillspector.as_ref().is_some_and(|r| r.recommendation == RecomendacionSeguridad::DoNotInstall),
        "sin_revision" => elemento.skillspector.is_none(),
        _ => true,
    }
}

fn puntuar_coincidencia(elemento: &ElementoCatalogo, palabras: &[String]) -> Option<u8> {
    if palabras.is_empty() {
        return Some(0);
    }
    let nombre = elemento.name.to_lowercase();
    let descripcion = elemento.description.to_lowercase();
    let categoria = elemento.category.to_lowercase();
    let ruta = elemento.path.to_lowercase();
    let autor = elemento.author.as_deref().unwrap_or("").to_lowercase();
    let palabras_clave: Vec<String> = elemento.keywords.iter().map(|k| k.to_lowercase()).collect();

    for palabra in palabras {
        let ok = nombre.contains(palabra)
            || descripcion.contains(palabra)
            || categoria.contains(palabra)
            || ruta.contains(palabra)
            || autor.contains(palabra)
            || palabras_clave.iter().any(|k| k.contains(palabra));
        if !ok {
            return None;
        }
    }

    let consulta = palabras.join(" ");
    if nombre == consulta {
        Some(3)
    } else if nombre.starts_with(&consulta) || palabras.iter().all(|p| nombre.contains(p)) {
        Some(2)
    } else {
        Some(1)
    }
}

pub(crate) fn resumen_elemento(el: &ElementoCatalogo) -> ResumenElemento {
    ResumenElemento {
        id: el.id.clone(),
        tipo: el.tipo,
        name: el.name.clone(),
        path: el.path.clone(),
        category: el.category.clone(),
        description_corta: recortar_descripcion(&el.description, 220),
        author: el.author.clone(),
        license: el.license.clone(),
        downloads: el.downloads,
        skillspector: el.skillspector.clone(),
        politica: el.tipo.politica().into(),
        archivos_cantidad: 1 + el.references.len(),
    }
}

pub fn consultar(
    catalogo: &CatalogoValidado,
    filtro: &FiltroCatalogo,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> RespuestaLista {
    let tipo_filtro = filtro
        .tipo
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "todos")
        .and_then(TipoElemento::desde_clave);

    let mut subcategorias = BTreeSet::new();
    for el in &catalogo.elementos {
        if tipo_filtro.is_none_or(|t| el.tipo == t) && !el.category.is_empty() {
            subcategorias.insert(el.category.clone());
        }
    }

    let categoria_filtro = filtro
        .categoria
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "todas");

    let palabras: Vec<String> = filtro
        .texto
        .as_deref()
        .unwrap_or("")
        .split_whitespace()
        .take(12)
        .map(|p| p.to_lowercase())
        .collect();

    let mut candidatos: Vec<(u8, &ElementoCatalogo)> = catalogo
        .elementos
        .iter()
        .filter(|el| tipo_filtro.is_none_or(|t| el.tipo == t))
        .filter(|el| categoria_filtro.is_none_or(|c| el.category.eq_ignore_ascii_case(c)))
        .filter(|el| coincide_seguridad(el, filtro.seguridad.as_deref()))
        .filter_map(|el| puntuar_coincidencia(el, &palabras).map(|score| (score, el)))
        .collect();

    candidatos.sort_by(|(sa, a), (sb, b)| {
        sb.cmp(sa)
            .then_with(|| b.downloads.cmp(&a.downloads))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    let limite = filtro.limite.unwrap_or(LIMITE_POR_DEFECTO).clamp(1, LIMITE_MAXIMO);
    let total_filtrados = candidatos.len();
    let total_paginas = total_filtrados.div_ceil(limite).max(1);
    let pagina = filtro.pagina.unwrap_or(1).clamp(1, total_paginas);
    let inicio = (pagina - 1) * limite;

    let items = candidatos
        .into_iter()
        .skip(inicio)
        .take(limite)
        .map(|(_, el)| resumen_elemento(el))
        .collect();

    RespuestaLista {
        version: VERSION_CATALOGO,
        fuente,
        actualizado_en,
        desde_cache,
        aviso,
        total_catalogo: catalogo.elementos.len(),
        total_filtrados,
        pagina,
        total_paginas,
        limite,
        conteos: catalogo.conteos.clone(),
        categorias: subcategorias.into_iter().collect(),
        items,
    }
}

pub fn detalle(catalogo: &CatalogoValidado, id: &str) -> Result<DetalleElemento, String> {
    let el = catalogo
        .elementos
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| "BIBLIOTECA_NO_ENCONTRADO: elemento no encontrado en el catálogo".to_string())?;
    let archivos = resolver_archivos_elemento(el);
    let repo_github = parsear_repo_github(el.repo.as_deref());
    Ok(DetalleElemento {
        version_datos: VERSION_CATALOGO,
        id: el.id.clone(),
        tipo: el.tipo,
        name: el.name.clone(),
        path: el.path.clone(),
        category: el.category.clone(),
        description: el.description.clone(),
        author: el.author.clone(),
        repo: el.repo.clone(),
        repo_github,
        version: el.version.clone(),
        license: el.license.clone(),
        keywords: el.keywords.clone(),
        downloads: el.downloads,
        references: el.references.clone(),
        skillspector: el.skillspector.clone(),
        install_command: el.install_command.clone(),
        contains: el.contains.clone(),
        source: el.source.clone(),
        politica: el.tipo.politica().into(),
        archivos,
    })
}
