//! Esquemas y validación estricta del catálogo de la biblioteca (aitmpl.com y GitHub).
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub const VERSION_CATALOGO: u32 = 1;
const MAX_ELEMENTOS_SECCION: usize = 5_000;
const MAX_KEYWORDS: usize = 32;
const MAX_REFERENCIAS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TipoElemento {
    Skills,
    Agents,
    Commands,
    Mcps,
    Plugins,
    Settings,
    Hooks,
    Mods,
    Templates,
    Loops,
    Sandbox,
}

impl TipoElemento {
    pub const TODOS: [Self; 11] = [
        Self::Skills,
        Self::Agents,
        Self::Commands,
        Self::Mcps,
        Self::Plugins,
        Self::Settings,
        Self::Hooks,
        Self::Mods,
        Self::Templates,
        Self::Loops,
        Self::Sandbox,
    ];

    pub const PRINCIPALES: [Self; 8] = [
        Self::Skills,
        Self::Agents,
        Self::Commands,
        Self::Mcps,
        Self::Plugins,
        Self::Settings,
        Self::Hooks,
        Self::Mods,
    ];

    pub fn clave(self) -> &'static str {
        match self {
            Self::Skills => "skills",
            Self::Agents => "agents",
            Self::Commands => "commands",
            Self::Mcps => "mcps",
            Self::Plugins => "plugins",
            Self::Settings => "settings",
            Self::Hooks => "hooks",
            Self::Mods => "mods",
            Self::Templates => "templates",
            Self::Loops => "loops",
            Self::Sandbox => "sandbox",
        }
    }

    pub fn desde_clave(valor: &str) -> Option<Self> {
        match valor.trim().to_ascii_lowercase().as_str() {
            "skills" | "skill" => Some(Self::Skills),
            "agents" | "agent" => Some(Self::Agents),
            "commands" | "command" => Some(Self::Commands),
            "mcps" | "mcp" => Some(Self::Mcps),
            "plugins" | "plugin" => Some(Self::Plugins),
            "settings" | "setting" => Some(Self::Settings),
            "hooks" | "hook" => Some(Self::Hooks),
            "mods" | "mod" => Some(Self::Mods),
            "templates" | "template" => Some(Self::Templates),
            "loops" | "loop" => Some(Self::Loops),
            "sandbox" | "sandboxes" => Some(Self::Sandbox),
            _ => None,
        }
    }

    pub fn politica(self) -> &'static str {
        match self {
            Self::Skills | Self::Agents | Self::Commands => "inspeccionable_texto",
            Self::Mcps | Self::Plugins => "requiere_aprobacion_reforzada",
            Self::Settings | Self::Hooks | Self::Mods | Self::Templates | Self::Loops | Self::Sandbox => {
                "solo_lectura"
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecomendacionSeguridad {
    #[serde(rename = "SAFE")]
    Safe,
    #[serde(rename = "CAUTION")]
    Caution,
    #[serde(rename = "DO_NOT_INSTALL")]
    DoNotInstall,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RevisionSeguridad {
    pub score: Option<f64>,
    pub severity: Option<String>,
    pub recommendation: RecomendacionSeguridad,
    pub issue_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContenidoPlugin {
    pub elementos: Vec<String>,
    pub resumen: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementoCatalogo {
    pub id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub path: String,
    pub category: String,
    pub description: String,
    pub author: Option<String>,
    pub repo: Option<String>,
    pub version: Option<String>,
    pub license: Option<String>,
    pub keywords: Vec<String>,
    pub downloads: u64,
    pub references: Vec<String>,
    pub skillspector: Option<RevisionSeguridad>,
    pub install_command: Option<String>,
    pub contains: Option<ContenidoPlugin>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogoValidado {
    pub version: u32,
    pub elementos: Vec<ElementoCatalogo>,
    pub conteos: BTreeMap<String, usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivoElemento {
    pub nombre: String,
    pub ruta_repo: String,
    pub candidatos_repo: Vec<String>,
    pub principal: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntradaTendencia {
    pub id: Option<String>,
    pub name: String,
    pub category: String,
    pub path: String,
    pub downloads_today: u64,
    pub downloads_week: u64,
    pub downloads_month: u64,
    pub downloads_total: u64,
    pub installers_week: u64,
    pub installers_prev_week: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntradaEnSubida {
    pub tipo: String,
    pub name: String,
    pub category: String,
    pub path: String,
    pub installers_week: u64,
    pub installers_prev_week: u64,
    pub downloads_total: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatosTendencias {
    pub version: u32,
    pub last_updated: Option<String>,
    pub trending: BTreeMap<String, Vec<EntradaTendencia>>,
    pub rising: Vec<EntradaEnSubida>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EmpresaCatalogo {
    pub slug: String,
    pub name: String,
    pub description: String,
    pub website: Option<String>,
    pub github: Option<String>,
    pub components: Vec<String>,
    pub official: bool,
    pub installs: u64,
    pub counts: BTreeMap<String, u64>,
    pub last_added: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DatosEmpresas {
    pub version: u32,
    pub companies: Vec<EmpresaCatalogo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepositorioGithub {
    pub nombre: String,
    pub autor: String,
    pub descripcion: String,
    pub estrellas: u64,
    pub licencia: String,
    pub creado: String,
    pub actualizado: String,
}

fn texto_recortado(valor: &str, max_chars: usize) -> String {
    valor.trim().chars().take(max_chars).collect()
}

fn campo_texto_opcional(obj: &serde_json::Map<String, Value>, clave: &str, max_chars: usize) -> Result<Option<String>, String> {
    match obj.get(clave) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => {
            let limpio = texto_recortado(s, max_chars);
            Ok((!limpio.is_empty()).then_some(limpio))
        }
        Some(_) => Err(format!("BIBLIOTECA_FORMATO: el campo '{clave}' debe ser texto")),
    }
}

fn campo_u64_opcional(obj: &serde_json::Map<String, Value>, clave: &str) -> Result<u64, String> {
    match obj.get(clave) {
        None | Some(Value::Null) => Ok(0),
        Some(Value::Number(n)) => n
            .as_u64()
            .ok_or_else(|| format!("BIBLIOTECA_FORMATO: '{clave}' debe ser entero positivo")),
        Some(_) => Err(format!("BIBLIOTECA_FORMATO: '{clave}' debe ser numérico")),
    }
}

pub fn validar_ruta_relativa(ruta: &str) -> Result<String, String> {
    let limpia = ruta.trim().trim_end_matches('/');
    if limpia.is_empty() || limpia.len() > 240 {
        return Err("BIBLIOTECA_FORMATO: ruta vacía o demasiado larga".into());
    }
    if limpia.starts_with('/') || limpia.contains('\\') || limpia.contains(['\0', '?', '#', ':', '%']) {
        return Err("BIBLIOTECA_FORMATO: ruta con caracteres no permitidos".into());
    }
    for segmento in limpia.split('/') {
        if segmento.is_empty() || segmento == "." || segmento == ".." {
            return Err("BIBLIOTECA_FORMATO: ruta con segmento inválido".into());
        }
        if !segmento
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'@' | b'+'))
        {
            return Err("BIBLIOTECA_FORMATO: segmento de ruta fuera de formato seguro".into());
        }
    }
    Ok(limpia.to_string())
}

fn parsear_skillspector(valor: Option<&Value>) -> Result<Option<RevisionSeguridad>, String> {
    let Some(v) = valor else { return Ok(None); };
    if v.is_null() { return Ok(None); }
    let obj = v.as_object().ok_or("BIBLIOTECA_FORMATO: skillspector debe ser un objeto")?;
    let rec_str = obj
        .get("recommendation")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_FORMATO: skillspector.recommendation es obligatorio")?;
    let recommendation = match rec_str {
        "SAFE" => RecomendacionSeguridad::Safe,
        "CAUTION" => RecomendacionSeguridad::Caution,
        "DO_NOT_INSTALL" => RecomendacionSeguridad::DoNotInstall,
        _ => return Err(format!("BIBLIOTECA_FORMATO: recomendación de seguridad desconocida '{rec_str}'")),
    };
    let score = match obj.get("score") {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => {
            let f = n.as_f64().ok_or("BIBLIOTECA_FORMATO: score inválido")?;
            if !f.is_finite() || !(0.0..=100.0).contains(&f) {
                return Err("BIBLIOTECA_FORMATO: score fuera de rango 0..100".into());
            }
            Some(f)
        }
        Some(_) => return Err("BIBLIOTECA_FORMATO: score debe ser numérico".into()),
    };
    let severity = campo_texto_opcional(obj, "severity", 40)?;
    let issue_u64 = campo_u64_opcional(obj, "issueCount")?;
    let issue_count = u32::try_from(issue_u64).map_err(|_| "BIBLIOTECA_FORMATO: issueCount fuera de rango")?;
    Ok(Some(RevisionSeguridad { score, severity, recommendation, issue_count }))
}

fn parsear_lista_textos(valor: Option<&Value>, limite: usize, max_chars: usize, clave: &str) -> Result<Vec<String>, String> {
    let Some(v) = valor else { return Ok(vec![]); };
    if v.is_null() { return Ok(vec![]); }
    let lista = v.as_array().ok_or_else(|| format!("BIBLIOTECA_FORMATO: '{clave}' debe ser una lista"))?;
    let mut salida = Vec::with_capacity(lista.len().min(limite));
    for item in lista.iter().take(limite) {
        let s = item.as_str().ok_or_else(|| format!("BIBLIOTECA_FORMATO: '{clave}' contiene un valor no textual"))?;
        let limpio = texto_recortado(s, max_chars);
        if !limpio.is_empty() {
            salida.push(limpio);
        }
    }
    Ok(salida)
}

fn parsear_referencias(valor: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(v) = valor else { return Ok(vec![]); };
    if v.is_null() { return Ok(vec![]); }
    let lista = v.as_array().ok_or("BIBLIOTECA_FORMATO: 'references' debe ser una lista")?;
    let mut vistas = BTreeSet::new();
    let mut salida = Vec::with_capacity(lista.len().min(MAX_REFERENCIAS));
    for item in lista.iter().take(MAX_REFERENCIAS) {
        let raw = item.as_str().ok_or("BIBLIOTECA_FORMATO: cada referencia debe ser texto")?;
        let ruta = validar_ruta_relativa(raw)?;
        if vistas.insert(ruta.clone()) {
            salida.push(ruta);
        }
    }
    Ok(salida)
}

fn parsear_contains(valor: Option<&Value>) -> Result<Option<ContenidoPlugin>, String> {
    let Some(v) = valor else { return Ok(None); };
    if v.is_null() { return Ok(None); }
    let mut elementos = Vec::new();
    let mut resumen = BTreeMap::new();
    match v {
        Value::Array(arr) => {
            for item in arr.iter().take(100) {
                let s = item.as_str().ok_or("BIBLIOTECA_FORMATO: 'contains' debe contener texto")?;
                let limpio = texto_recortado(s, 160);
                if !limpio.is_empty() { elementos.push(limpio); }
            }
        }
        Value::Object(map) => {
            for (k, val) in map {
                let clave = texto_recortado(k, 40);
                if clave.is_empty() { continue; }
                match val {
                    Value::Number(n) => {
                        let c = n.as_u64().ok_or("BIBLIOTECA_FORMATO: conteo inválido en 'contains'")?;
                        resumen.insert(clave, c as usize);
                    }
                    Value::Array(arr) => {
                        resumen.insert(clave.clone(), arr.len());
                        for item in arr.iter().take(50) {
                            if let Some(s) = item.as_str() {
                                let limpio = texto_recortado(s, 160);
                                if !limpio.is_empty() && elementos.len() < 120 {
                                    elementos.push(format!("{clave}: {limpio}"));
                                }
                            }
                        }
                    }
                    _ => return Err("BIBLIOTECA_FORMATO: valor inesperado en 'contains'".into()),
                }
            }
        }
        _ => return Err("BIBLIOTECA_FORMATO: 'contains' debe ser lista u objeto".into()),
    }
    if elementos.is_empty() && resumen.is_empty() {
        Ok(None)
    } else {
        Ok(Some(ContenidoPlugin { elementos, resumen }))
    }
}

pub fn parsear_catalogo(bytes: &[u8]) -> Result<CatalogoValidado, String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_FORMATO: components.json no es un JSON válido".to_string())?;
    let obj = raiz.as_object().ok_or("BIBLIOTECA_FORMATO: components.json debe ser un objeto")?;
    let mut encontro_seccion = false;
    let mut elementos = Vec::new();
    let mut conteos = BTreeMap::new();
    let mut ids_vistos = BTreeSet::new();

    for tipo in TipoElemento::TODOS {
        let clave = tipo.clave();
        let Some(valor) = obj.get(clave) else {
            conteos.insert(clave.into(), 0);
            continue;
        };
        if valor.is_null() {
            conteos.insert(clave.into(), 0);
            continue;
        }
        let arr = valor
            .as_array()
            .ok_or_else(|| format!("BIBLIOTECA_FORMATO: la sección '{clave}' debe ser una lista"))?;
        encontro_seccion = true;
        if arr.len() > MAX_ELEMENTOS_SECCION {
            return Err(format!("BIBLIOTECA_FORMATO: la sección '{clave}' supera el máximo permitido"));
        }
        let mut cantidad_tipo = 0usize;
        for entrada in arr {
            let item = entrada
                .as_object()
                .ok_or_else(|| format!("BIBLIOTECA_FORMATO: elemento inválido en '{clave}'"))?;
            let name = campo_texto_opcional(item, "name", 160)?
                .ok_or_else(|| format!("BIBLIOTECA_FORMATO: falta 'name' en '{clave}'"))?;
            let raw_path = campo_texto_opcional(item, "path", 240)?
                .ok_or_else(|| format!("BIBLIOTECA_FORMATO: falta 'path' en '{clave}'"))?;
            let path = validar_ruta_relativa(&raw_path)?;
            let _ = campo_texto_opcional(item, "type", 40)?;
            let id = format!("{clave}/{path}");
            if !ids_vistos.insert(id.clone()) {
                continue;
            }
            let category = campo_texto_opcional(item, "category", 80)?.unwrap_or_else(|| "general".into());
            let description = campo_texto_opcional(item, "description", 4_000)?.unwrap_or_default();
            let author = campo_texto_opcional(item, "author", 120)?;
            let repo = campo_texto_opcional(item, "repo", 200)?;
            let version = campo_texto_opcional(item, "version", 60)?;
            let license = campo_texto_opcional(item, "license", 80)?;
            let keywords = parsear_lista_textos(item.get("keywords"), MAX_KEYWORDS, 60, "keywords")?;
            let downloads = campo_u64_opcional(item, "downloads")?;
            let references = parsear_referencias(item.get("references"))?;
            let skillspector = parsear_skillspector(item.get("skillspector"))?;
            let install_command = if tipo == TipoElemento::Plugins {
                campo_texto_opcional(item, "installCommand", 300)?
            } else {
                None
            };
            let contains = if tipo == TipoElemento::Plugins {
                parsear_contains(item.get("contains"))?
            } else {
                None
            };
            let source = if tipo == TipoElemento::Plugins {
                campo_texto_opcional(item, "source", 200)?
            } else {
                None
            };
            elementos.push(ElementoCatalogo {
                id,
                tipo,
                name,
                path,
                category,
                description,
                author,
                repo,
                version,
                license,
                keywords,
                downloads,
                references,
                skillspector,
                install_command,
                contains,
                source,
            });
            cantidad_tipo += 1;
        }
        conteos.insert(clave.into(), cantidad_tipo);
    }

    if !encontro_seccion {
        return Err("BIBLIOTECA_FORMATO: components.json no contiene secciones reconocidas del catálogo".into());
    }

    Ok(CatalogoValidado { version: VERSION_CATALOGO, elementos, conteos })
}

fn tiene_extension(ruta: &str) -> bool {
    ruta.rsplit('/').next().is_some_and(|seg| {
        seg.rsplit_once('.').is_some_and(|(a, ext)| !a.is_empty() && (1..=8).contains(&ext.len()))
    })
}

pub fn resolver_archivos_elemento(elemento: &ElementoCatalogo) -> Vec<ArchivoElemento> {
    let prefijo = format!("cli-tool/components/{}", elemento.tipo.clave());
    let base = if elemento.path.starts_with("cli-tool/components/") {
        elemento.path.clone()
    } else {
        format!("{prefijo}/{}", elemento.path)
    };
    let mut archivos = Vec::new();
    let mut vistas = BTreeSet::new();

    let (nombre_principal, ruta_principal, candidatos) = match elemento.tipo {
        TipoElemento::Skills => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or("SKILL.md").to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}/SKILL.md");
                (
                    "SKILL.md".to_string(),
                    principal.clone(),
                    vec![principal, format!("{base}/skill.md"), format!("{base}.md")],
                )
            }
        }
        TipoElemento::Agents | TipoElemento::Commands => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or(&elemento.name).to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}.md");
                let n = format!("{}.md", elemento.path.rsplit('/').next().unwrap_or(&elemento.name));
                (n, principal.clone(), vec![principal])
            }
        }
        TipoElemento::Mcps | TipoElemento::Settings | TipoElemento::Hooks => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or(&elemento.name).to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}.json");
                let n = format!("{}.json", elemento.path.rsplit('/').next().unwrap_or(&elemento.name));
                (n, principal.clone(), vec![principal, format!("{base}.md")])
            }
        }
        TipoElemento::Mods => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or(&elemento.name).to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}.json");
                let n = format!("{}.json", elemento.path.rsplit('/').next().unwrap_or(&elemento.name));
                (
                    n,
                    principal.clone(),
                    vec![principal, format!("{base}.md"), format!("{base}/README.md"), format!("{base}/SKILL.md")],
                )
            }
        }
        TipoElemento::Plugins => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or(&elemento.name).to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}/.claude-plugin/plugin.json");
                (
                    "plugin.json".to_string(),
                    principal.clone(),
                    vec![
                        principal,
                        format!("{base}/plugin.json"),
                        format!("{base}.json"),
                        format!("{base}/README.md"),
                        format!("{base}.md"),
                    ],
                )
            }
        }
        TipoElemento::Templates | TipoElemento::Loops | TipoElemento::Sandbox => {
            if tiene_extension(&elemento.path) {
                let n = elemento.path.rsplit('/').next().unwrap_or(&elemento.name).to_string();
                (n, base.clone(), vec![base.clone()])
            } else {
                let principal = format!("{base}.json");
                let n = format!("{}.json", elemento.path.rsplit('/').next().unwrap_or(&elemento.name));
                (n, principal.clone(), vec![principal, format!("{base}.md"), format!("{base}/README.md")])
            }
        }
    };

    vistas.insert(ruta_principal.clone());
    archivos.push(ArchivoElemento {
        nombre: nombre_principal,
        ruta_repo: ruta_principal,
        candidatos_repo: candidatos,
        principal: true,
    });

    let base_carpeta = if tiene_extension(&base) {
        base.rsplit_once('/').map_or(prefijo.as_str(), |(carpeta, _)| carpeta)
    } else {
        base.as_str()
    };

    for referencia in &elemento.references {
        let ruta_ref = if referencia.starts_with("cli-tool/components/") {
            referencia.clone()
        } else if referencia.starts_with(&format!("{}/", elemento.path)) {
            format!("{prefijo}/{referencia}")
        } else {
            format!("{base_carpeta}/{referencia}")
        };
        if vistas.insert(ruta_ref.clone()) {
            archivos.push(ArchivoElemento {
                nombre: referencia.clone(),
                ruta_repo: ruta_ref.clone(),
                candidatos_repo: vec![ruta_ref],
                principal: false,
            });
        }
    }

    archivos
}

pub fn nombre_github_valido(autor: &str, nombre: &str) -> bool {
    let autor_ok = !autor.is_empty()
        && autor.len() <= 39
        && autor.as_bytes()[0].is_ascii_alphanumeric()
        && autor.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-');
    let nombre_ok = !nombre.is_empty()
        && nombre.len() <= 100
        && nombre != "."
        && nombre != ".."
        && nombre.bytes().all(|c| c.is_ascii_alphanumeric() || b"_.-".contains(&c));
    autor_ok && nombre_ok
}

pub fn parsear_repo_github(repo: Option<&str>) -> Option<(String, String)> {
    let valor = repo?.trim();
    let sin_prefijo = valor
        .strip_prefix("https://github.com/")
        .or_else(|| valor.strip_prefix("http://github.com/"))
        .or_else(|| valor.strip_prefix("github.com/"))
        .unwrap_or(valor);
    let limpio = sin_prefijo.trim_end_matches('/').trim_end_matches(".git");
    let mut partes = limpio.split('/');
    let autor = partes.next()?;
    let nombre = partes.next()?;
    if partes.next().is_some() || !nombre_github_valido(autor, nombre) {
        return None;
    }
    Some((autor.to_string(), nombre.to_string()))
}

pub fn parsear_tendencias(bytes: &[u8]) -> Result<DatosTendencias, String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_FORMATO: trending-data.json no es un JSON válido".to_string())?;
    let obj = raiz.as_object().ok_or("BIBLIOTECA_FORMATO: trending-data.json debe ser un objeto")?;
    let last_updated = campo_texto_opcional(obj, "lastUpdated", 64)?;
    let trending_obj = obj
        .get("trending")
        .and_then(Value::as_object)
        .ok_or("BIBLIOTECA_FORMATO: falta objeto 'trending'")?;
    let mut trending = BTreeMap::new();
    for clave in ["skills", "agents", "commands", "mcps", "settings", "hooks", "templates", "mods", "loops", "plugins", "all"] {
        let Some(val) = trending_obj.get(clave) else { continue; };
        if val.is_null() { continue; }
        let arr = val.as_array().ok_or_else(|| format!("BIBLIOTECA_FORMATO: trending.{clave} debe ser lista"))?;
        let mut entradas = Vec::with_capacity(arr.len().min(500));
        for item in arr.iter().take(500) {
            let m = item.as_object().ok_or("BIBLIOTECA_FORMATO: entrada de tendencia inválida")?;
            let name = campo_texto_opcional(m, "name", 160)?.ok_or("BIBLIOTECA_FORMATO: falta name en tendencia")?;
            let path = validar_ruta_relativa(&campo_texto_opcional(m, "path", 240)?.ok_or("BIBLIOTECA_FORMATO: falta path en tendencia")?)?;
            entradas.push(EntradaTendencia {
                id: campo_texto_opcional(m, "id", 160)?,
                name,
                category: campo_texto_opcional(m, "category", 80)?.unwrap_or_else(|| "general".into()),
                path,
                downloads_today: campo_u64_opcional(m, "downloadsToday")?,
                downloads_week: campo_u64_opcional(m, "downloadsWeek")?,
                downloads_month: campo_u64_opcional(m, "downloadsMonth")?,
                downloads_total: campo_u64_opcional(m, "downloadsTotal")?,
                installers_week: campo_u64_opcional(m, "installersWeek")?,
                installers_prev_week: campo_u64_opcional(m, "installersPrevWeek")?,
            });
        }
        trending.insert(clave.to_string(), entradas);
    }
    let mut rising = Vec::new();
    if let Some(val) = obj.get("rising") {
        if !val.is_null() {
            let arr = val.as_array().ok_or("BIBLIOTECA_FORMATO: 'rising' debe ser lista")?;
            for item in arr.iter().take(200) {
                let m = item.as_object().ok_or("BIBLIOTECA_FORMATO: entrada de rising inválida")?;
                let tipo = campo_texto_opcional(m, "type", 40)?.ok_or("BIBLIOTECA_FORMATO: falta type en rising")?;
                let name = campo_texto_opcional(m, "name", 160)?.ok_or("BIBLIOTECA_FORMATO: falta name en rising")?;
                let path = validar_ruta_relativa(&campo_texto_opcional(m, "path", 240)?.ok_or("BIBLIOTECA_FORMATO: falta path en rising")?)?;
                rising.push(EntradaEnSubida {
                    tipo,
                    name,
                    category: campo_texto_opcional(m, "category", 80)?.unwrap_or_else(|| "general".into()),
                    path,
                    installers_week: campo_u64_opcional(m, "installersWeek")?,
                    installers_prev_week: campo_u64_opcional(m, "installersPrevWeek")?,
                    downloads_total: campo_u64_opcional(m, "downloadsTotal")?,
                });
            }
        }
    }
    Ok(DatosTendencias { version: VERSION_CATALOGO, last_updated, trending, rising })
}

pub fn parsear_empresas(bytes: &[u8]) -> Result<DatosEmpresas, String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_FORMATO: companies.json no es un JSON válido".to_string())?;
    let arr = raiz
        .as_object()
        .and_then(|o| o.get("companies"))
        .and_then(Value::as_array)
        .ok_or("BIBLIOTECA_FORMATO: falta lista 'companies'")?;
    let mut companies = Vec::with_capacity(arr.len().min(200));
    for item in arr.iter().take(200) {
        let m = item.as_object().ok_or("BIBLIOTECA_FORMATO: entrada de empresa inválida")?;
        let slug = campo_texto_opcional(m, "slug", 80)?.ok_or("BIBLIOTECA_FORMATO: falta slug de empresa")?;
        let name = campo_texto_opcional(m, "name", 120)?.ok_or("BIBLIOTECA_FORMATO: falta name de empresa")?;
        let official = match m.get("official") {
            None | Some(Value::Null) => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => return Err("BIBLIOTECA_FORMATO: 'official' debe ser booleano".into()),
        };
        let mut counts = BTreeMap::new();
        if let Some(c) = m.get("counts").and_then(Value::as_object) {
            for (k, v) in c {
                let n = v.as_u64().ok_or("BIBLIOTECA_FORMATO: conteo de empresa inválido")?;
                counts.insert(texto_recortado(k, 40), n);
            }
        }
        companies.push(EmpresaCatalogo {
            slug,
            name,
            description: campo_texto_opcional(m, "description", 1_000)?.unwrap_or_default(),
            website: campo_texto_opcional(m, "website", 240)?,
            github: campo_texto_opcional(m, "github", 240)?,
            components: parsear_lista_textos(m.get("components"), 200, 160, "components")?,
            official,
            installs: campo_u64_opcional(m, "installs")?,
            counts,
            last_added: campo_texto_opcional(m, "lastAdded", 64)?,
        });
    }
    Ok(DatosEmpresas { version: VERSION_CATALOGO, companies })
}

const TEMAS_GITHUB: &[&str] = &["claude-skills", "claude-code-plugins", "agent-skills", "codex", "mcp"];

pub fn construir_consulta_github(vista: &str, categoria: Option<&str>, texto: Option<&str>, fecha_hace_7_dias: &str) -> Result<String, String> {
    let temas = TEMAS_GITHUB.iter().map(|t| format!("topic:{t}")).collect::<Vec<_>>().join(" OR ");
    let mut q = match vista {
        "recientes" => format!("{temas} pushed:>={fecha_hace_7_dias}"),
        "estrellas" => temas,
        "categoria" => {
            let cat = categoria.unwrap_or("").trim();
            if !TEMAS_GITHUB.contains(&cat) {
                return Err("BIBLIOTECA_GITHUB: Selecciona una categoría válida.".into());
            }
            format!("topic:{cat}")
        }
        "busqueda" => {
            let t = texto.unwrap_or("").trim();
            if t.is_empty() || t.chars().count() > 80 || !t.chars().all(|c| c.is_alphanumeric() || matches!(c, ' ' | '.' | '_' | '-')) {
                return Err("BIBLIOTECA_GITHUB: Escribe hasta 80 caracteres: letras, números, espacios, puntos o guiones.".into());
            }
            format!("{t} in:name,description")
        }
        _ => return Err("BIBLIOTECA_GITHUB: Vista de GitHub no válida.".into()),
    };
    q.push_str(" archived:false fork:false");
    Ok(q)
}

pub fn parsear_respuesta_github(bytes: &[u8]) -> Result<(Vec<RepositorioGithub>, bool), String> {
    let raiz: Value = serde_json::from_slice(bytes)
        .map_err(|_| "BIBLIOTECA_GITHUB: Respuesta de GitHub no válida.".to_string())?;
    let items = raiz.get("items").and_then(Value::as_array)
        .ok_or("BIBLIOTECA_GITHUB: Respuesta de GitHub no válida.")?;
    let parcial = raiz.get("incomplete_results").and_then(Value::as_bool).unwrap_or(false);
    let mut repos = Vec::new();
    for item in items.iter().take(30) {
        let Some(obj) = item.as_object() else { continue; };
        let Some(autor) = obj.get("owner").and_then(|o| o.get("login")).and_then(Value::as_str) else { continue; };
        let Some(nombre) = obj.get("name").and_then(Value::as_str) else { continue; };
        let Some(estrellas) = obj.get("stargazers_count").and_then(Value::as_u64) else { continue; };
        let Some(creado) = obj.get("created_at").and_then(Value::as_str).filter(|s| s.len() < 40 && s.contains('-')) else { continue; };
        let Some(actualizado) = obj.get("pushed_at").and_then(Value::as_str).filter(|s| s.len() < 40 && s.contains('-')) else { continue; };
        if !nombre_github_valido(autor, nombre) { continue; }
        let descripcion = obj.get("description").and_then(Value::as_str).map(|s| texto_recortado(s, 1_000)).unwrap_or_default();
        let licencia = obj.get("license").and_then(|l| l.get("spdx_id")).and_then(Value::as_str)
            .map(|s| texto_recortado(s, 80))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Sin licencia indicada".into());
        repos.push(RepositorioGithub {
            nombre: nombre.into(),
            autor: autor.into(),
            descripcion,
            estrellas,
            licencia,
            creado: creado.into(),
            actualizado: actualizado.into(),
        });
    }
    Ok((repos, parcial))
}
