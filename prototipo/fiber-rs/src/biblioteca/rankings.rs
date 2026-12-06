//! Consultas puras de rankings de la biblioteca (top del día, semana, en subida y más instalados).
use super::{resumenes, seguridad};
use crate::biblioteca::esquema::{
    CatalogoValidado, DatosTendencias, ElementoCatalogo, EntradaTendencia, RevisionSeguridad,
    TipoElemento, VERSION_CATALOGO,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const LIMITE_RANKING_DEFECTO: usize = 25;
pub const LIMITE_RANKING_MAXIMO: usize = 100;
pub const NOTA_ALCANCE_CIFRAS: &str =
    "Cifras de instalaciones registradas en el catálogo de aitmpl.com, no globales.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRanking {
    Dia,
    Semana,
    Subida,
    Instalados,
}

impl TipoRanking {
    pub fn clave(self) -> &'static str {
        match self {
            Self::Dia => "dia",
            Self::Semana => "semana",
            Self::Subida => "subida",
            Self::Instalados => "instalados",
        }
    }

    pub fn desde_clave(valor: &str) -> Option<Self> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "dia" | "top_dia" | "hoy" => Some(Self::Dia),
            "semana" | "top_semana" => Some(Self::Semana),
            "subida" | "en_subida" | "rising" => Some(Self::Subida),
            "instalados" | "mas_instalados" | "total" => Some(Self::Instalados),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FiltroRanking {
    pub lista: Option<String>,
    pub tipo: Option<String>,
    pub limite: Option<usize>,
    pub mostrar_bloqueadas: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementoRanking {
    pub posicion: usize,
    pub catalogo_id: Option<String>,
    pub id_fuente: Option<String>,
    pub tipo: Option<TipoElemento>,
    pub name: String,
    pub category: String,
    pub resumen_es: String,
    pub grupo: String,
    pub path: String,
    pub downloads_today: Option<u64>,
    pub downloads_week: Option<u64>,
    pub downloads_month: Option<u64>,
    pub downloads_total: u64,
    pub installers_week: Option<u64>,
    pub installers_prev_week: Option<u64>,
    pub delta_instaladores: Option<i64>,
    pub crecimiento_porcentaje: Option<f64>,
    pub author: Option<String>,
    pub license: Option<String>,
    pub skillspector: Option<RevisionSeguridad>,
    pub politica: Option<String>,
    pub disponible_en_catalogo: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaRanking {
    pub version: u32,
    pub lista: String,
    pub tipo: String,
    pub fuente: String,
    pub fecha_dato: Option<String>,
    pub actualizado_en: u64,
    pub desde_cache: bool,
    pub aviso: String,
    pub alcance_cifras: String,
    pub total: usize,
    pub limite: usize,
    pub tipos_disponibles: Vec<String>,
    pub bloqueadas: usize,
    pub items: Vec<ElementoRanking>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RespuestaRankingsResumen {
    pub version: u32,
    pub tipo: String,
    pub limite: usize,
    pub fuente: String,
    pub fecha_dato: Option<String>,
    pub actualizado_en: u64,
    pub desde_cache: bool,
    pub aviso: String,
    pub alcance_cifras: String,
    pub tipos_disponibles: Vec<String>,
    pub bloqueadas: usize,
    pub dia: Vec<ElementoRanking>,
    pub semana: Vec<ElementoRanking>,
    pub subida: Vec<ElementoRanking>,
    pub instalados: Vec<ElementoRanking>,
}

struct IndiceCatalogo<'a> {
    por_id: BTreeMap<&'a str, &'a ElementoCatalogo>,
    por_ruta_unica: BTreeMap<&'a str, Option<&'a ElementoCatalogo>>,
}

impl<'a> IndiceCatalogo<'a> {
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

    fn buscar(&self, tipo: Option<TipoElemento>, path: &str) -> Option<&'a ElementoCatalogo> {
        // Las tendencias nombran agentes y comandos sin «.md»; el catálogo los guarda con él.
        let alterna = path.strip_suffix(".md").map(str::to_owned).unwrap_or_else(|| format!("{path}.md"));
        if let Some(t) = tipo {
            let clave = format!("{}/{path}", t.clave());
            let clave_alterna = format!("{}/{alterna}", t.clave());
            return self.por_id.get(clave.as_str()).or_else(|| self.por_id.get(clave_alterna.as_str())).copied();
        }
        self.por_ruta_unica.get(path).copied().flatten()
            .or_else(|| self.por_ruta_unica.get(alterna.as_str()).copied().flatten())
    }
}

fn delta_instaladores(semana: u64, anterior: u64) -> i64 {
    (semana as i128 - anterior as i128).clamp(i64::MIN as i128, i64::MAX as i128) as i64
}

fn crecimiento_porcentaje(semana: u64, anterior: u64) -> Option<f64> {
    if anterior == 0 {
        return None;
    }
    let pct = ((semana as f64 - anterior as f64) / anterior as f64) * 100.0;
    pct.is_finite().then(|| (pct * 10.0).round() / 10.0)
}

fn parsear_tipo_filtro(tipo: Option<&str>) -> Result<Option<TipoElemento>, String> {
    let Some(raw) = tipo.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if raw.eq_ignore_ascii_case("todos") || raw.eq_ignore_ascii_case("all") {
        return Ok(None);
    }
    TipoElemento::desde_clave(raw)
        .map(Some)
        .ok_or_else(|| format!("BIBLIOTECA_FILTRO: tipo de elemento desconocido '{raw}'"))
}

fn indice_tipos_tendencia(
    datos: &DatosTendencias,
) -> (BTreeMap<(String, String), Option<TipoElemento>>, BTreeMap<String, Option<TipoElemento>>) {
    let mut por_ruta_nombre: BTreeMap<(String, String), Option<TipoElemento>> = BTreeMap::new();
    let mut por_ruta: BTreeMap<String, Option<TipoElemento>> = BTreeMap::new();
    for (clave, lista) in &datos.trending {
        if clave == "all" {
            continue;
        }
        let Some(tipo) = TipoElemento::desde_clave(clave) else {
            continue;
        };
        for entrada in lista {
            let par = (entrada.path.clone(), entrada.name.to_lowercase());
            por_ruta_nombre
                .entry(par)
                .and_modify(|prev| {
                    if *prev != Some(tipo) {
                        *prev = None;
                    }
                })
                .or_insert(Some(tipo));
            por_ruta
                .entry(entrada.path.clone())
                .and_modify(|prev| {
                    if *prev != Some(tipo) {
                        *prev = None;
                    }
                })
                .or_insert(Some(tipo));
        }
    }
    (por_ruta_nombre, por_ruta)
}

fn tipos_disponibles_en_tendencias(datos: &DatosTendencias, lista: TipoRanking) -> Vec<String> {
    let mut tipos = BTreeSet::new();
    if lista == TipoRanking::Subida {
        for r in &datos.rising {
            if let Some(t) = TipoElemento::desde_clave(&r.tipo) {
                tipos.insert(t.clave().to_string());
            }
        }
    } else {
        for (clave, entradas) in &datos.trending {
            if clave != "all" && !entradas.is_empty() {
                if let Some(t) = TipoElemento::desde_clave(clave) {
                    tipos.insert(t.clave().to_string());
                }
            }
        }
    }
    tipos.into_iter().collect()
}

fn entradas_para_tipo<'a>(
    datos: &'a DatosTendencias,
    tipo_filtro: Option<TipoElemento>,
) -> Vec<(Option<TipoElemento>, &'a EntradaTendencia)> {
    if let Some(t) = tipo_filtro {
        return datos
            .trending
            .get(t.clave())
            .map(|lista| lista.iter().map(|e| (Some(t), e)).collect())
            .unwrap_or_default();
    }
    if let Some(all) = datos.trending.get("all").filter(|v| !v.is_empty()) {
        return all
            .iter()
            .map(|e| (e.tipo.as_deref().and_then(TipoElemento::desde_clave), e))
            .collect();
    }
    let mut salida = Vec::new();
    for (clave, lista) in &datos.trending {
        if clave == "all" {
            continue;
        }
        let tipo_seccion = TipoElemento::desde_clave(clave);
        for e in lista {
            let tipo = e
                .tipo
                .as_deref()
                .and_then(TipoElemento::desde_clave)
                .or(tipo_seccion);
            salida.push((tipo, e));
        }
    }
    salida
}

fn enriquecer_con_catalogo(
    tipo_inicial: Option<TipoElemento>,
    path: &str,
    indice: Option<&IndiceCatalogo<'_>>,
) -> (
    Option<TipoElemento>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<RevisionSeguridad>,
    Option<String>,
    bool,
) {
    if let Some(idx) = indice {
        if let Some(el) = idx.buscar(tipo_inicial, path) {
            return (
                Some(el.tipo),
                Some(el.id.clone()),
                el.author.clone(),
                el.license.clone(),
                seguridad::revision_con_hallazgos(el, 0),
                Some(el.tipo.politica().to_string()),
                true,
            );
        }
        return (tipo_inicial, None, None, None, None, tipo_inicial.map(|t| t.politica().into()), false);
    }
    let catalogo_id = tipo_inicial.map(|t| format!("{}/{path}", t.clave()));
    let politica = tipo_inicial.map(|t| t.politica().to_string());
    (tipo_inicial, catalogo_id, None, None, None, politica, false)
}

fn ids_bloqueados<'a>(
    indice: Option<&IndiceCatalogo<'a>>,
    entradas: impl Iterator<Item = (Option<TipoElemento>, &'a str)>,
) -> BTreeSet<String> {
    entradas.filter_map(|(tipo, path)| indice?.buscar(tipo, path))
        .filter(|el| seguridad::bloqueado(el)).map(|el| el.id.clone()).collect()
}

fn visible(indice: Option<&IndiceCatalogo<'_>>, tipo: Option<TipoElemento>, path: &str, mostrar: bool) -> bool {
    mostrar || !indice.and_then(|idx| idx.buscar(tipo, path)).is_some_and(seguridad::bloqueado)
}

fn construir_items_tendencia(
    datos: &DatosTendencias,
    indice_cat: Option<&IndiceCatalogo<'_>>,
    lista: TipoRanking,
    tipo_filtro: Option<TipoElemento>,
    limite: usize,
    mostrar: bool,
) -> (usize, Vec<ElementoRanking>, BTreeSet<String>) {
    let (por_ruta_nombre, por_ruta) = indice_tipos_tendencia(datos);
    let mut deduplicados: BTreeMap<(String, String), (Option<TipoElemento>, &EntradaTendencia)> =
        BTreeMap::new();

    for (tipo_base, entrada) in entradas_para_tipo(datos, tipo_filtro) {
        let tipo_resuelto = tipo_base
            .or_else(|| {
                entrada
                    .id
                    .as_deref()
                    .and_then(|raw| raw.split_once('/'))
                    .and_then(|(p, _)| TipoElemento::desde_clave(p))
            })
            .or_else(|| {
                por_ruta_nombre
                    .get(&(entrada.path.clone(), entrada.name.to_lowercase()))
                    .copied()
                    .flatten()
            })
            .or_else(|| por_ruta.get(&entrada.path).copied().flatten());

        let clave_dedup = (
            tipo_resuelto.map_or_else(|| "*".to_string(), |t| t.clave().to_string()),
            entrada.path.clone(),
        );
        deduplicados
            .entry(clave_dedup)
            .and_modify(|actual| {
                let mejor = (entrada.downloads_total, entrada.downloads_week, entrada.downloads_today)
                    > (actual.1.downloads_total, actual.1.downloads_week, actual.1.downloads_today);
                if mejor {
                    *actual = (tipo_resuelto, entrada);
                }
            })
            .or_insert((tipo_resuelto, entrada));
    }

    let mut candidatos: Vec<(Option<TipoElemento>, &EntradaTendencia)> = deduplicados
        .into_values()
        .filter(|(_, e)| match lista {
            TipoRanking::Dia => e.downloads_today > 0,
            TipoRanking::Semana => e.downloads_week > 0 || e.installers_week > 0,
            TipoRanking::Instalados => e.downloads_total > 0,
            TipoRanking::Subida => false,
        })
        .collect();

    candidatos.sort_by(|(_, a), (_, b)| match lista {
        TipoRanking::Dia => b
            .downloads_today
            .cmp(&a.downloads_today)
            .then_with(|| b.downloads_week.cmp(&a.downloads_week))
            .then_with(|| b.downloads_total.cmp(&a.downloads_total))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path)),
        TipoRanking::Semana => b
            .downloads_week
            .cmp(&a.downloads_week)
            .then_with(|| b.installers_week.cmp(&a.installers_week))
            .then_with(|| b.downloads_today.cmp(&a.downloads_today))
            .then_with(|| b.downloads_total.cmp(&a.downloads_total))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path)),
        TipoRanking::Instalados => b
            .downloads_total
            .cmp(&a.downloads_total)
            .then_with(|| b.downloads_month.cmp(&a.downloads_month))
            .then_with(|| b.downloads_week.cmp(&a.downloads_week))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path)),
        TipoRanking::Subida => std::cmp::Ordering::Equal,
    });

    let bloqueadas = ids_bloqueados(indice_cat, candidatos.iter().map(|(tipo, e)| (*tipo, e.path.as_str())));
    candidatos.retain(|(tipo, e)| visible(indice_cat, *tipo, &e.path, mostrar));
    let total = candidatos.len();
    let items = candidatos
        .into_iter()
        .take(limite)
        .enumerate()
        .map(|(i, (tipo_res, e))| {
            let (tipo, catalogo_id, author, license, skillspector, politica, disponible_en_catalogo) =
                enriquecer_con_catalogo(tipo_res, &e.path, indice_cat);
            let el = indice_cat.and_then(|idx| idx.buscar(tipo_res, &e.path));
            let (resumen, grupo) = resumenes::para_elemento(
                catalogo_id.as_deref().unwrap_or_default(), &e.category,
                el.map_or("", |el| el.description.as_str()),
            );
            ElementoRanking {
                posicion: i + 1,
                catalogo_id,
                id_fuente: e.id.clone(),
                tipo,
                name: e.name.clone(),
                category: e.category.clone(),
                resumen_es: resumen.into(),
                grupo: grupo.into(),
                path: e.path.clone(),
                downloads_today: Some(e.downloads_today),
                downloads_week: Some(e.downloads_week),
                downloads_month: Some(e.downloads_month),
                downloads_total: e.downloads_total,
                installers_week: Some(e.installers_week),
                installers_prev_week: Some(e.installers_prev_week),
                delta_instaladores: Some(delta_instaladores(e.installers_week, e.installers_prev_week)),
                crecimiento_porcentaje: crecimiento_porcentaje(e.installers_week, e.installers_prev_week),
                author,
                license,
                skillspector,
                politica,
                disponible_en_catalogo,
            }
        })
        .collect();
    (total, items, bloqueadas)
}

fn construir_items_subida(
    datos: &DatosTendencias,
    indice_cat: Option<&IndiceCatalogo<'_>>,
    tipo_filtro: Option<TipoElemento>,
    limite: usize,
    mostrar: bool,
) -> (usize, Vec<ElementoRanking>, BTreeSet<String>) {
    let mut vistas = BTreeSet::new();
    let mut candidatos: Vec<(Option<TipoElemento>, i64, &crate::biblioteca::esquema::EntradaEnSubida)> =
        Vec::new();
    for e in &datos.rising {
        let tipo = TipoElemento::desde_clave(&e.tipo);
        if tipo_filtro.is_some_and(|tf| tipo != Some(tf)) {
            continue;
        }
        if !vistas.insert((e.tipo.clone(), e.path.clone())) {
            continue;
        }
        let delta = delta_instaladores(e.installers_week, e.installers_prev_week);
        candidatos.push((tipo, delta, e));
    }

    candidatos.sort_by(|(_, da, a), (_, db, b)| {
        db.cmp(da)
            .then_with(|| b.installers_week.cmp(&a.installers_week))
            .then_with(|| b.downloads_total.cmp(&a.downloads_total))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path))
    });

    let bloqueadas = ids_bloqueados(indice_cat, candidatos.iter().map(|(tipo, _, e)| (*tipo, e.path.as_str())));
    candidatos.retain(|(tipo, _, e)| visible(indice_cat, *tipo, &e.path, mostrar));
    let total = candidatos.len();
    let items = candidatos
        .into_iter()
        .take(limite)
        .enumerate()
        .map(|(i, (tipo_res, delta, e))| {
            let (tipo, catalogo_id, author, license, skillspector, politica, disponible_en_catalogo) =
                enriquecer_con_catalogo(tipo_res, &e.path, indice_cat);
            let el = indice_cat.and_then(|idx| idx.buscar(tipo_res, &e.path));
            let (resumen, grupo) = resumenes::para_elemento(
                catalogo_id.as_deref().unwrap_or_default(), &e.category,
                el.map_or("", |el| el.description.as_str()),
            );
            ElementoRanking {
                posicion: i + 1,
                catalogo_id,
                id_fuente: None,
                tipo,
                name: e.name.clone(),
                category: e.category.clone(),
                resumen_es: resumen.into(),
                grupo: grupo.into(),
                path: e.path.clone(),
                downloads_today: None,
                downloads_week: None,
                downloads_month: None,
                downloads_total: e.downloads_total,
                installers_week: Some(e.installers_week),
                installers_prev_week: Some(e.installers_prev_week),
                delta_instaladores: Some(delta),
                crecimiento_porcentaje: crecimiento_porcentaje(e.installers_week, e.installers_prev_week),
                author,
                license,
                skillspector,
                politica,
                disponible_en_catalogo,
            }
        })
        .collect();
    (total, items, bloqueadas)
}

pub fn consultar_ranking(
    datos: &DatosTendencias,
    catalogo: Option<&CatalogoValidado>,
    filtro: &FiltroRanking,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<RespuestaRanking, String> {
    let lista = match filtro.lista.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => TipoRanking::Dia,
        Some(raw) => TipoRanking::desde_clave(raw)
            .ok_or_else(|| format!("BIBLIOTECA_FILTRO: lista de ranking desconocida '{raw}'"))?,
    };
    let tipo_filtro = parsear_tipo_filtro(filtro.tipo.as_deref())?;
    let limite = filtro
        .limite
        .unwrap_or(LIMITE_RANKING_DEFECTO)
        .clamp(1, LIMITE_RANKING_MAXIMO);
    let indice_cat = catalogo.map(IndiceCatalogo::construir);
    let tipos_disponibles = tipos_disponibles_en_tendencias(datos, lista);
    let (total, items, bloqueadas) = if lista == TipoRanking::Subida {
        construir_items_subida(datos, indice_cat.as_ref(), tipo_filtro, limite, filtro.mostrar_bloqueadas)
    } else {
        construir_items_tendencia(datos, indice_cat.as_ref(), lista, tipo_filtro, limite, filtro.mostrar_bloqueadas)
    };

    Ok(RespuestaRanking {
        version: VERSION_CATALOGO,
        lista: lista.clave().to_string(),
        tipo: tipo_filtro.map_or_else(|| "todos".to_string(), |t| t.clave().to_string()),
        fuente,
        fecha_dato: datos.last_updated.clone(),
        actualizado_en,
        desde_cache,
        aviso,
        alcance_cifras: NOTA_ALCANCE_CIFRAS.to_string(),
        total,
        limite,
        tipos_disponibles,
        bloqueadas: bloqueadas.len(),
        items,
    })
}

pub fn consultar_resumen_rankings(
    datos: &DatosTendencias,
    catalogo: Option<&CatalogoValidado>,
    tipo: Option<&str>,
    limite: Option<usize>,
    mostrar_bloqueadas: bool,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<RespuestaRankingsResumen, String> {
    let tipo_filtro = parsear_tipo_filtro(tipo)?;
    let lim = limite.unwrap_or(10).clamp(1, LIMITE_RANKING_MAXIMO);
    let indice_cat = catalogo.map(IndiceCatalogo::construir);
    let mut tipos_set: BTreeSet<String> = tipos_disponibles_en_tendencias(datos, TipoRanking::Dia)
        .into_iter()
        .collect();
    tipos_set.extend(tipos_disponibles_en_tendencias(datos, TipoRanking::Subida));

    let (_, dia, bloqueadas_dia) = construir_items_tendencia(datos, indice_cat.as_ref(), TipoRanking::Dia, tipo_filtro, lim, mostrar_bloqueadas);
    let (_, semana, bloqueadas_semana) = construir_items_tendencia(datos, indice_cat.as_ref(), TipoRanking::Semana, tipo_filtro, lim, mostrar_bloqueadas);
    let (_, subida, bloqueadas_subida) = construir_items_subida(datos, indice_cat.as_ref(), tipo_filtro, lim, mostrar_bloqueadas);
    let (_, instalados, bloqueadas_instalados) = construir_items_tendencia(datos, indice_cat.as_ref(), TipoRanking::Instalados, tipo_filtro, lim, mostrar_bloqueadas);

    Ok(RespuestaRankingsResumen {
        version: VERSION_CATALOGO,
        tipo: tipo_filtro.map_or_else(|| "todos".to_string(), |t| t.clave().to_string()),
        limite: lim,
        fuente,
        fecha_dato: datos.last_updated.clone(),
        actualizado_en,
        desde_cache,
        aviso,
        alcance_cifras: NOTA_ALCANCE_CIFRAS.to_string(),
        tipos_disponibles: tipos_set.into_iter().collect(),
        bloqueadas: bloqueadas_dia.into_iter().chain(bloqueadas_semana)
            .chain(bloqueadas_subida).chain(bloqueadas_instalados).collect::<BTreeSet<_>>().len(),
        dia,
        semana,
        subida,
        instalados,
    })
}

pub fn consultar_mas_instalados_catalogo(
    catalogo: &CatalogoValidado,
    tipo: Option<&str>,
    limite: Option<usize>,
    mostrar_bloqueadas: bool,
    fuente: String,
    actualizado_en: u64,
    desde_cache: bool,
    aviso: String,
) -> Result<RespuestaRanking, String> {
    let tipo_filtro = parsear_tipo_filtro(tipo)?;
    let lim = limite
        .unwrap_or(LIMITE_RANKING_DEFECTO)
        .clamp(1, LIMITE_RANKING_MAXIMO);
    let mut candidatos: Vec<&ElementoCatalogo> = catalogo
        .elementos
        .iter()
        .filter(|el| tipo_filtro.is_none_or(|t| el.tipo == t))
        .filter(|el| el.downloads > 0)
        .collect();
    candidatos.sort_by(|a, b| {
        b.downloads
            .cmp(&a.downloads)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });
    let tipos_disponibles: Vec<String> = catalogo
        .conteos
        .iter()
        .filter(|(_, &n)| n > 0)
        .map(|(k, _)| k.clone())
        .collect();
    let bloqueadas = candidatos.iter().filter(|el| seguridad::bloqueado(el)).count();
    candidatos.retain(|el| mostrar_bloqueadas || !seguridad::bloqueado(el));
    let total = candidatos.len();
    let items = candidatos
        .into_iter()
        .take(lim)
        .enumerate()
        .map(|(i, el)| {
            let (resumen, grupo) = resumenes::para_elemento(&el.id, &el.category, &el.description);
            ElementoRanking {
            posicion: i + 1,
            catalogo_id: Some(el.id.clone()),
            id_fuente: Some(el.id.clone()),
            tipo: Some(el.tipo),
            name: el.name.clone(),
            category: el.category.clone(),
            resumen_es: resumen.into(),
            grupo: grupo.into(),
            path: el.path.clone(),
            downloads_today: None,
            downloads_week: None,
            downloads_month: None,
            downloads_total: el.downloads,
            installers_week: None,
            installers_prev_week: None,
            delta_instaladores: None,
            crecimiento_porcentaje: None,
            author: el.author.clone(),
            license: el.license.clone(),
            skillspector: seguridad::revision_con_hallazgos(el, 0),
            politica: Some(el.tipo.politica().to_string()),
            disponible_en_catalogo: true,
        }})
        .collect();

    Ok(RespuestaRanking {
        version: VERSION_CATALOGO,
        lista: TipoRanking::Instalados.clave().to_string(),
        tipo: tipo_filtro.map_or_else(|| "todos".to_string(), |t| t.clave().to_string()),
        fuente,
        fecha_dato: None,
        actualizado_en,
        desde_cache,
        aviso,
        alcance_cifras: NOTA_ALCANCE_CIFRAS.to_string(),
        total,
        limite: lim,
        tipos_disponibles,
        bloqueadas,
        items,
    })
}
