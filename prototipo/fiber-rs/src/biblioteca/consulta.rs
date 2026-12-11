//! Búsqueda, filtrado, ordenación y paginación pura del catálogo de la biblioteca.
use crate::biblioteca::esquema::{
    parsear_repo_github, resolver_archivos_elemento, ArchivoElemento, CatalogoValidado,
    ContenidoPlugin, ElementoCatalogo, RevisionSeguridad, TipoElemento,
    VERSION_CATALOGO,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};
use super::{indice, resumenes, seguridad};

pub const LIMITE_POR_DEFECTO: usize = 48;
pub const LIMITE_MAXIMO: usize = 100;

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FiltroCatalogo {
    pub tipo: Option<String>,
    pub categoria: Option<String>,
    pub grupo: Option<String>,
    pub mostrar_bloqueadas: bool,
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
    pub resumen_es: String,
    pub grupo: String,
    pub description_corta: String,
    pub author: Option<String>,
    pub license: Option<String>,
    pub downloads: u64,
    pub skillspector: Option<RevisionSeguridad>,
    pub politica: String,
    pub archivos_cantidad: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_totales: Option<usize>,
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
    pub conteos_grupo: BTreeMap<String, usize>,
    pub bloqueadas: usize,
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
    pub resumen_es: String,
    pub grupo: String,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_totales: Option<usize>,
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

pub(crate) fn resumen_elemento(el: &ElementoCatalogo) -> ResumenElemento {
    let (resumen, grupo) = resumenes::para_elemento(&el.id, &el.category, &el.description);
    ResumenElemento {
        id: el.id.clone(),
        tipo: el.tipo,
        name: el.name.clone(),
        path: el.path.clone(),
        category: el.category.clone(),
        resumen_es: resumen.into(),
        grupo: grupo.into(),
        description_corta: recortar_descripcion(&el.description, 220),
        author: el.author.clone(),
        license: el.license.clone(),
        downloads: el.downloads,
        skillspector: seguridad::revision_con_hallazgos(el, 0),
        politica: el.tipo.politica().into(),
        archivos_cantidad: resolver_archivos_elemento(el).len(),
        bytes_totales: None,
    }
}

pub fn consultar(
    data: Option<&Path>,
    huella: &str,
    catalogo: &CatalogoValidado,
    filtro: &FiltroCatalogo,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<RespuestaLista, String> {
    let resultado = indice::buscar(data, huella, catalogo, filtro)?;
    let items = resultado.filas.into_iter().map(|rowid| {
        let el = rowid.checked_sub(1).and_then(|i| catalogo.elementos.get(i))
            .ok_or("BIBLIOTECA_INDICE: el índice contiene una fila fuera del catálogo")?;
        let mut resumen = resumen_elemento(el);
        resumen.bytes_totales = data.and_then(|ruta| bytes_cacheados(ruta, &el.id, &resolver_archivos_elemento(el)));
        Ok::<_, String>(resumen)
    }).collect::<Result<_, _>>()?;
    Ok(RespuestaLista {
        version: VERSION_CATALOGO,
        fuente,
        actualizado_en,
        desde_cache,
        aviso,
        total_catalogo: catalogo.elementos.len(),
        total_filtrados: resultado.total,
        pagina: resultado.pagina,
        total_paginas: resultado.total_paginas,
        limite: resultado.limite,
        conteos: catalogo.conteos.clone(),
        categorias: resultado.categorias,
        conteos_grupo: resultado.conteos_grupo,
        bloqueadas: resultado.bloqueadas,
        items,
    })
}

pub fn bytes_cacheados(data: &Path, id: &str, archivos: &[ArchivoElemento]) -> Option<usize> {
    archivos.iter().try_fold(0usize, |total, archivo| {
        let clave = format!("{}:{}", id, archivo.ruta_repo);
        let cache = super::cache::leer_archivo(data, &clave)?;
        total.checked_add(cache.bytes)
    })
}

pub fn detalle(catalogo: &CatalogoValidado, id: &str) -> Result<DetalleElemento, String> {
    let el = catalogo
        .elementos
        .iter()
        .find(|item| item.id == id)
        .ok_or_else(|| "BIBLIOTECA_NO_ENCONTRADO: elemento no encontrado en el catálogo".to_string())?;
    let (resumen, grupo) = resumenes::para_elemento(&el.id, &el.category, &el.description);
    let archivos = resolver_archivos_elemento(el);
    let repo_github = parsear_repo_github(el.repo.as_deref());
    Ok(DetalleElemento {
        version_datos: VERSION_CATALOGO,
        id: el.id.clone(),
        tipo: el.tipo,
        name: el.name.clone(),
        path: el.path.clone(),
        category: el.category.clone(),
        resumen_es: resumen.into(),
        grupo: grupo.into(),
        description: el.description.clone(),
        author: el.author.clone(),
        repo: el.repo.clone(),
        repo_github,
        version: el.version.clone(),
        license: el.license.clone(),
        keywords: el.keywords.clone(),
        downloads: el.downloads,
        references: el.references.clone(),
        skillspector: seguridad::revision(el),
        install_command: el.install_command.clone(),
        contains: el.contains.clone(),
        source: el.source.clone(),
        politica: el.tipo.politica().into(),
        archivos,
        bytes_totales: None,
    })
}
