//! Consultas puras de empresas (oficiales y comunidad) sin inventar componentes no declarados.
use crate::biblioteca::{
    consulta::{resumen_elemento, ResumenElemento},
    esquema::{
        github_url_empresa, validar_slug_empresa, CatalogoValidado, DatosEmpresas,
        ElementoCatalogo, EmpresaCatalogo, TipoElemento, VERSION_CATALOGO,
    },
    rankings::NOTA_ALCANCE_CIFRAS,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const LIMITE_EMPRESAS_DEFECTO: usize = 50;
pub const LIMITE_EMPRESAS_MAXIMO: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoComponentesEmpresa {
    Completos,
    Parciales,
    SinCatalogo,
    NoDisponibles,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FiltroEmpresas {
    pub origen: Option<String>,
    pub texto: Option<String>,
    pub orden: Option<String>,
    pub limite: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenEmpresa {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub website: Option<String>,
    pub github: Option<String>,
    pub github_url: Option<String>,
    pub official: bool,
    pub componentes_oficiales: Option<u64>,
    pub componentes_comunidad: Option<u64>,
    pub origen: String,
    pub installs: u64,
    pub counts: BTreeMap<String, u64>,
    pub total_componentes: Option<u64>,
    pub componentes_declarados: usize,
    pub componentes_resueltos: usize,
    pub estado_componentes: EstadoComponentesEmpresa,
    pub last_added: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaEmpresas {
    pub version: u32,
    pub origen: String,
    pub orden: String,
    pub fuente: String,
    pub fecha_dato: Option<String>,
    pub actualizado_en: u64,
    pub desde_cache: bool,
    pub aviso: String,
    pub alcance_cifras: String,
    pub total_empresas: usize,
    pub total_oficiales: usize,
    pub total_comunidad: usize,
    pub total_filtradas: usize,
    pub items: Vec<ResumenEmpresa>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetalleEmpresa {
    pub version: u32,
    pub fuente: String,
    pub fecha_dato: Option<String>,
    pub actualizado_en: u64,
    pub desde_cache: bool,
    pub aviso: String,
    pub alcance_cifras: String,
    pub empresa: ResumenEmpresa,
    pub componentes_declarados: Vec<String>,
    pub componentes: Vec<ResumenElemento>,
    pub componentes_no_resueltos: Vec<String>,
    pub bloqueadas: usize,
}

struct IndiceEmpresaCatalogo<'a> {
    por_id: BTreeMap<&'a str, &'a ElementoCatalogo>,
    por_ruta_unica: BTreeMap<&'a str, Option<&'a ElementoCatalogo>>,
}

impl<'a> IndiceEmpresaCatalogo<'a> {
    fn construir(catalogo: &'a CatalogoValidado) -> Self {
        let mut por_id = BTreeMap::new();
        let mut por_ruta_unica: BTreeMap<&'a str, Option<&'a ElementoCatalogo>> = BTreeMap::new();
        for el in &catalogo.elementos {
            por_id.insert(el.id.as_str(), el);
            por_ruta_unica
                .entry(el.path.as_str())
                .and_modify(|prev| *prev = None)
                .or_insert(Some(el));
        }
        Self { por_id, por_ruta_unica }
    }

    fn resolver(&self, referencia: &str) -> Option<&'a ElementoCatalogo> {
        if let Some(el) = self.por_id.get(referencia).copied() {
            return Some(el);
        }
        if let Some((prefijo, resto)) = referencia.split_once('/') {
            if let Some(tipo) = TipoElemento::desde_clave(prefijo) {
                let normalizado = format!("{}/{resto}", tipo.clave());
                return self.por_id.get(normalizado.as_str()).copied();
            }
        }
        self.por_ruta_unica.get(referencia).copied().flatten()
    }
}

fn total_componentes_empresa(empresa: &EmpresaCatalogo) -> Option<u64> {
    if let Some(total) = empresa.total_componentes {
        return Some(total);
    }
    if !empresa.counts.is_empty() {
        return Some(empresa.counts.values().copied().fold(0u64, u64::saturating_add));
    }
    if !empresa.components.is_empty() {
        return Some(empresa.components.len() as u64);
    }
    None
}

fn resolver_componentes(
    empresa: &EmpresaCatalogo,
    indice: Option<&IndiceEmpresaCatalogo<'_>>,
) -> (EstadoComponentesEmpresa, Vec<ResumenElemento>, Vec<String>) {
    // Nunca inventar componentes por autor, nombre o descripción si la fuente no los declara.
    if empresa.components.is_empty() {
        return (EstadoComponentesEmpresa::NoDisponibles, vec![], vec![]);
    }
    let Some(idx) = indice else {
        return (EstadoComponentesEmpresa::SinCatalogo, vec![], empresa.components.clone());
    };
    let mut resueltos = Vec::new();
    let mut no_resueltos = Vec::new();
    let mut ids_vistos = BTreeSet::new();
    for referencia in &empresa.components {
        match idx.resolver(referencia) {
            Some(el) => {
                if ids_vistos.insert(el.id.clone()) {
                    resueltos.push(resumen_elemento(el));
                }
            }
            None => no_resueltos.push(referencia.clone()),
        }
    }
    let estado = if resueltos.is_empty() {
        EstadoComponentesEmpresa::NoDisponibles
    } else if no_resueltos.is_empty() {
        EstadoComponentesEmpresa::Completos
    } else {
        EstadoComponentesEmpresa::Parciales
    };
    (estado, resueltos, no_resueltos)
}

fn construir_resumen(
    empresa: &EmpresaCatalogo,
    estado: EstadoComponentesEmpresa,
    resueltos_cantidad: usize,
) -> ResumenEmpresa {
    ResumenEmpresa {
        slug: empresa.slug.clone(),
        name: empresa.name.clone(),
        description: empresa.description.clone(),
        website: empresa.website.clone(),
        github: empresa.github.clone(),
        github_url: github_url_empresa(empresa.github.as_deref()),
        official: empresa.official,
        componentes_oficiales: empresa.componentes_oficiales,
        componentes_comunidad: empresa.componentes_comunidad,
        origen: if empresa.official { "oficial" } else { "comunidad" }.into(),
        installs: empresa.installs,
        counts: empresa.counts.clone(),
        total_componentes: total_componentes_empresa(empresa),
        componentes_declarados: empresa.components.len(),
        componentes_resueltos: resueltos_cantidad,
        estado_componentes: estado,
        last_added: empresa.last_added.clone(),
    }
}

fn coincide_texto_empresa(empresa: &EmpresaCatalogo, palabras: &[String]) -> bool {
    if palabras.is_empty() {
        return true;
    }
    let nombre = empresa.name.to_lowercase();
    let slug = empresa.slug.to_lowercase();
    let desc = empresa.description.to_lowercase();
    palabras
        .iter()
        .all(|p| nombre.contains(p) || slug.contains(p) || desc.contains(p))
}

fn ultima_fecha_empresas(datos: &DatosEmpresas) -> Option<String> {
    datos
        .companies
        .iter()
        .filter_map(|e| e.last_added.as_deref().map(str::trim).filter(|s| !s.is_empty()))
        .max()
        .map(str::to_owned)
}

pub fn consultar_empresas(
    datos: &DatosEmpresas,
    catalogo: Option<&CatalogoValidado>,
    filtro: &FiltroEmpresas,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<RespuestaEmpresas, String> {
    let origen = match filtro.origen.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None | Some("todas") | Some("todos") => "todas",
        Some("oficial") | Some("oficiales") => "oficial",
        Some("comunidad") => "comunidad",
        Some(otro) => return Err(format!("BIBLIOTECA_FILTRO: origen de empresa no válido '{otro}'")),
    };
    let orden = match filtro.orden.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None | Some("instalaciones") => "instalaciones",
        Some("componentes") => "componentes",
        Some("recientes") => "recientes",
        Some("nombre") => "nombre",
        Some(otro) => return Err(format!("BIBLIOTECA_FILTRO: orden de empresas no válido '{otro}'")),
    };
    let limite = filtro
        .limite
        .unwrap_or(LIMITE_EMPRESAS_DEFECTO)
        .clamp(1, LIMITE_EMPRESAS_MAXIMO);
    let palabras: Vec<String> = filtro
        .texto
        .as_deref()
        .unwrap_or("")
        .split_whitespace()
        .take(12)
        .map(|p| p.to_lowercase())
        .collect();

    let total_empresas = datos.companies.len();
    let total_oficiales = datos.companies.iter().filter(|e| e.official).count();
    let total_comunidad = datos.companies.iter()
        .filter(|e| !e.official || e.componentes_comunidad.is_some_and(|n| n > 0)).count();
    let indice = catalogo.map(IndiceEmpresaCatalogo::construir);

    let mut filtradas: Vec<ResumenEmpresa> = datos
        .companies
        .iter()
        .filter(|e| match origen {
            "oficial" => e.official,
            "comunidad" => !e.official || e.componentes_comunidad.is_some_and(|n| n > 0),
            _ => true,
        })
        .filter(|e| coincide_texto_empresa(e, &palabras))
        .map(|e| {
            let (estado, resueltos, _) = resolver_componentes(e, indice.as_ref());
            construir_resumen(e, estado, resueltos.len())
        })
        .collect();

    filtradas.sort_by(|a, b| match orden {
        "componentes" => b
            .total_componentes
            .unwrap_or(0)
            .cmp(&a.total_componentes.unwrap_or(0))
            .then_with(|| b.installs.cmp(&a.installs))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.slug.cmp(&b.slug)),
        "recientes" => b
            .last_added
            .as_deref()
            .unwrap_or("")
            .cmp(a.last_added.as_deref().unwrap_or(""))
            .then_with(|| b.installs.cmp(&a.installs))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase())),
        "nombre" => a
            .name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.slug.cmp(&b.slug)),
        _ => b
            .installs
            .cmp(&a.installs)
            .then_with(|| b.official.cmp(&a.official))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.slug.cmp(&b.slug)),
    });

    let total_filtradas = filtradas.len();
    filtradas.truncate(limite);

    Ok(RespuestaEmpresas {
        version: VERSION_CATALOGO,
        origen: origen.into(),
        orden: orden.into(),
        fuente,
        fecha_dato: ultima_fecha_empresas(datos),
        actualizado_en,
        desde_cache,
        aviso,
        alcance_cifras: NOTA_ALCANCE_CIFRAS.into(),
        total_empresas,
        total_oficiales,
        total_comunidad,
        total_filtradas,
        items: filtradas,
    })
}

pub fn detalle_empresa(
    datos: &DatosEmpresas,
    catalogo: Option<&CatalogoValidado>,
    slug: &str,
    mostrar_bloqueadas: bool,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<DetalleEmpresa, String> {
    let slug_limpio = validar_slug_empresa(slug)
        .map_err(|_| "BIBLIOTECA_DATOS: slug de empresa inválido".to_string())?;
    let empresa = datos
        .companies
        .iter()
        .find(|e| e.slug == slug_limpio)
        .ok_or_else(|| "BIBLIOTECA_NO_ENCONTRADO: empresa no encontrada en el catálogo".to_string())?;
    let indice = catalogo.map(IndiceEmpresaCatalogo::construir);
    let (estado, mut componentes, componentes_no_resueltos) =
        resolver_componentes(empresa, indice.as_ref());
    let resumen = construir_resumen(empresa, estado, componentes.len());

    let es_bloqueada = |componente: &ResumenElemento| componente.skillspector.as_ref().is_some_and(|rev| {
        rev.recommendation == super::esquema::RecomendacionSeguridad::DoNotInstall
    });
    let bloqueadas = componentes.iter().filter(|c| es_bloqueada(c)).count();
    if !mostrar_bloqueadas {
        componentes.retain(|c| !es_bloqueada(c));
    }
    Ok(DetalleEmpresa {
        version: VERSION_CATALOGO,
        fuente,
        fecha_dato: empresa.last_added.clone(),
        actualizado_en,
        desde_cache,
        aviso,
        alcance_cifras: NOTA_ALCANCE_CIFRAS.into(),
        empresa: resumen,
        componentes_declarados: empresa.components.clone(),
        componentes,
        componentes_no_resueltos,
        bloqueadas,
    })
}
