use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const CONTENIDO_DEL_PEDIDO: &str = "Si el pedido solicita que la app traiga datos o contenido fijo (tickets, preguntas, productos, textos), encarga a una fase crearlos y guardarlos en el archivo de datos, antes de consumirlos. Incluye criterios y pruebas de cantidad exacta pedida, campos completos, identificadores únicos y contenido sin repetirse; nunca archivos vacíos, marcadores ni contenido por confirmar o pendiente de confirmación. Para tickets con tres soluciones, crea tres opciones distintas y exactamente una correcta por ticket, con una prueba que lo compruebe. El contenido que se pide crear es un entregable, no un dato del negocio que deba aportar la persona. Si la persona elige «Que Quimera lo decida», inventa contenido realista respetando el pedido y escribe esa decisión en el plan. Si falta una decisión imprescindible ajena al contenido solicitado, pregunta antes de crear; no dejes entregables pendientes.";

/// Reglas que comprueban `validar_detalle` y `validar_fases`, dichas al planificador antes de que responda.
pub const REGLAS_DEL_PLAN: &str = "El plan se rechaza si incumple cualquiera de estas reglas. \
1) Cada fase tiene objetivo, pasos, criterios, pruebas y archivos, sin elementos vacíos. \
2) Archivos de backend son los de las carpetas api/, backend/, server/ o migrations/, los llamados server.* o api.* y los .sql. Archivos de frontend son los de la carpeta frontend/ y los .html, .css, .svelte, .vue, .jsx y .tsx. Una fase con area \"backend\" no lleva archivos de frontend y una con area \"frontend\" no lleva archivos de backend; si una fase necesita ambos, usa area \"otro\". \
3) Toda fase con area \"frontend\" declara ruta_captura; una fase \"backend\" nunca la declara. \
4) Si hay alguna fase \"frontend\" y alguna \"backend\", existe una fase \"integracion\" cuyo depende_de incluye el id de todas ellas, y ningún archivo de frontend se repite en backend. \
5) Dos fases que no dependen una de otra no comparten archivos. \
6) comando_pruebas solo puede ser: cargo test --offline (requiere Cargo.toml), bun test, bun run test o npm test (estos dos requieren package.json), python3 -m pytest -q, python3 -m unittest discover -s tests, go test ./... (requiere go.mod) o node --test. No agregues otras opciones, como --manifest-path, ni operadores de shell. El archivo que requiere el comando existe ya o está en los archivos de la fase o de una fase de la que depende. Sin comando detectado, toda fase de código declara comando_pruebas.";

#[derive(Debug, Default, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FasePrevista {
    #[serde(deserialize_with = "id_a_string")]
    pub id: String,
    pub titulo: String,
    pub area: String,
    pub detalle: String,
    pub archivos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depende_de: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agente: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub objetivo: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pasos: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criterios: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pruebas: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comando_pruebas: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ruta_captura: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endpoints: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo_fase_unica: Option<String>,
}

fn es_letra_espanol_ruta(c: char) -> bool {
    matches!(
        c,
        'ñ' | 'Ñ' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'Á' | 'É' | 'Í' | 'Ó' | 'Ú' | 'ü' | 'Ü'
    )
}

fn es_caracter_ruta_local(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '/' | '-' | '.' | '_' | '~') || es_letra_espanol_ruta(c)
}

pub fn ruta_local(ruta: &str) -> bool {
    ruta.len() <= 240
        && ruta.starts_with('/')
        && !ruta.starts_with("//")
        && ruta.chars().all(es_caracter_ruta_local)
        && !ruta.split('/').any(|p| matches!(p, "." | ".."))
}

pub fn codificar_ruta_url(ruta: &str) -> String {
    let mut salida = String::with_capacity(ruta.len());
    for &byte in ruta.as_bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            salida.push(byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(&mut salida, "%{byte:02X}");
        }
    }
    salida
}

fn quitar_prefijo_local(texto: &str) -> Option<&str> {
    let bytes = texto.as_bytes();
    let mut inicio = 0;
    if bytes.len() >= 7 && bytes[..7].eq_ignore_ascii_case(b"http://") {
        inicio = 7;
    } else if bytes.len() >= 8 && bytes[..8].eq_ignore_ascii_case(b"https://") {
        inicio = 8;
    }
    let sin_esquema = &texto[inicio..];
    let resto = if sin_esquema.len() >= 9 && sin_esquema.as_bytes()[..9].eq_ignore_ascii_case(b"localhost") {
        &sin_esquema[9..]
    } else if let Some(r) = sin_esquema.strip_prefix("127.0.0.1") {
        r
    } else {
        return None;
    };
    let despues_puerto = if let Some(puerto) = resto.strip_prefix(':') {
        let digitos = puerto.bytes().take_while(|b| b.is_ascii_digit()).count();
        if digitos == 0 {
            return None;
        }
        &puerto[digitos..]
    } else {
        resto
    };
    if despues_puerto.is_empty()
        || despues_puerto.starts_with('/')
        || despues_puerto.starts_with('?')
        || despues_puerto.starts_with('#')
    {
        Some(despues_puerto)
    } else {
        None
    }
}

pub fn normalizar_ruta_local(ruta: &str) -> Option<String> {
    let mut valor = ruta.trim();
    if valor.is_empty() {
        return None;
    }
    if let Some((primero, resto)) = valor.split_once(char::is_whitespace) {
        if matches!(
            primero.to_ascii_uppercase().as_str(),
            "GET" | "POST" | "PUT" | "PATCH" | "DELETE"
        ) {
            valor = resto.trim_start();
        }
    }
    let venia_de_local = if let Some(resto) = quitar_prefijo_local(valor) {
        valor = resto;
        true
    } else {
        false
    };
    if let Some(pos) = valor.find(['?', '#']) {
        valor = &valor[..pos];
    }
    if valor.is_empty() && venia_de_local {
        valor = "/";
    }
    if !valor.starts_with('/') || valor.starts_with("//") {
        return None;
    }
    let normalizada = valor
        .split('/')
        .map(|seg| {
            let es_param_dos_puntos = seg.strip_prefix(':').is_some_and(|n| {
                !n.is_empty()
                    && n.chars().all(|c| {
                        c.is_ascii_alphanumeric() || matches!(c, '_' | '-') || es_letra_espanol_ruta(c)
                    })
            });
            let es_param_llaves = seg
                .strip_prefix('{')
                .and_then(|s| s.strip_suffix('}'))
                .is_some_and(|n| {
                    !n.is_empty()
                        && n.chars().all(|c| {
                            c.is_ascii_alphanumeric() || matches!(c, '_' | '-') || es_letra_espanol_ruta(c)
                        })
                });
            if es_param_dos_puntos || es_param_llaves {
                "1"
            } else {
                seg
            }
        })
        .collect::<Vec<_>>()
        .join("/");
    ruta_local(&normalizada).then_some(normalizada)
}

pub fn validar_plan_nuevo(fases: &[FasePrevista]) -> Result<(), String> {
    if !(1..=6).contains(&fases.len()) {
        return Err("El plan debe tener entre una y seis fases.".into());
    }
    if fases.len() == 1 && !fases[0].motivo_fase_unica.as_deref().is_some_and(|m| !m.trim().is_empty()) {
        return Err("Una sola fase requiere una justificación del planificador.".into());
    }
    Ok(())
}

pub fn validar_detalle(fases: &[FasePrevista]) -> Result<(), String> {
    validar_plan_nuevo(fases)?;
    for fase in fases {
        if std::iter::once(&fase.detalle).chain([&fase.objetivo, &fase.titulo])
            .chain(&fase.pasos).chain(&fase.criterios).chain(&fase.pruebas)
            .any(|texto| {
                let texto = texto.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
                ["por confirmar", "pendiente de confirmación", "pendiente de confirmacion"].iter().any(|marca| texto.contains(marca))
            }) {
            return Err(format!("CONTENIDO_SIN_DEFINIR: ¿Qué debe producir la fase «{}»? Responde con el contenido o elige «Que Quimera lo decida» para crearlo con cantidad exacta, campos completos, sin repetirse y pruebas.", fase.titulo));
        }
        if fase.objetivo.trim().is_empty() || fase.archivos.is_empty()
            || [&fase.pasos, &fase.criterios, &fase.pruebas].iter().any(|lista| lista.is_empty() || lista.iter().any(|s| s.trim().is_empty()))
        {
            return Err(format!("Completa el objetivo, pasos, archivos, criterios y pruebas de «{}».", fase.titulo));
        }
        if fase.archivos.iter().any(|p| !crate::scope_audit::ruta_relativa_valida(p)
            || !crate::scope_audit::patron_valido(p)) {
            return Err(format!("«{}» requiere archivos exactos dentro del proyecto.", fase.titulo));
        }
        if let Some(comando) = &fase.comando_pruebas {
            crate::trusted_runner::validar_pruebas_planificador(comando)?;
        }
        if fase.agente.as_deref().is_some_and(|a| !crate::mission::MISSION_IMPLEMENTERS.contains(&a)) {
            return Err(format!("El implementador de «{}» no es válido.", fase.titulo));
        }
        if fase.area == "backend" && fase.archivos.iter().any(|p| area_archivo(p) == Some("frontend"))
            || fase.area == "frontend" && fase.archivos.iter().any(|p| area_archivo(p) == Some("backend")) {
            return Err(format!("Separa los archivos de frontend y backend de «{}».", fase.titulo));
        }
        if fase.area == "frontend" && fase.ruta_captura.is_none() {
            return Err(format!("Declara la ruta de captura de «{}».", fase.titulo));
        }
        if fase.area == "backend" && fase.ruta_captura.is_some() {
            return Err("Una fase de backend usa evidencia de API.".into());
        }
    }
    let frontend: Vec<_> = fases.iter().filter(|f| f.area == "frontend").collect();
    let backend: Vec<_> = fases.iter().filter(|f| f.area == "backend").collect();
    if frontend.iter().any(|f| backend.iter().any(|b| f.archivos.iter().any(|a| b.archivos.iter().any(|p| solapan(a, p))))) {
        return Err("Frontend y backend deben tener alcances de escritura separados.".into());
    }
    if !frontend.is_empty() && !backend.is_empty() && !fases.iter().any(|f| f.area == "integracion") {
        return Err("Agrega una fase de integración posterior al frontend y al backend.".into());
    }
    for integracion in fases.iter().filter(|f| f.area == "integracion") {
        if frontend.iter().chain(&backend).any(|f| !integracion.depende_de.as_ref().is_some_and(|ids| ids.contains(&f.id))) {
            return Err("La fase de integración debe depender del frontend y del backend.".into());
        }
    }
    Ok(())
}

fn es_archivo_doc(ruta: &str) -> bool {
    let lower = ruta.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".txt") || lower.starts_with("docs/")
}

fn fase_requiere_comando_pruebas(fase: &FasePrevista) -> bool {
    match fase.area.as_str() {
        "docs" => false,
        "backend" | "frontend" | "integracion" | "pruebas" | "datos" => true,
        _ => fase.archivos.iter().any(|p| !es_archivo_doc(p)),
    }
}

fn ancestros_fases(fases: &[FasePrevista]) -> Vec<HashSet<usize>> {
    let indices: HashMap<&str, usize> = fases.iter().enumerate().map(|(i, f)| (f.id.as_str(), i)).collect();
    let deps: Vec<Vec<usize>> = fases.iter().enumerate().map(|(i, f)| {
        let ids: Vec<&str> = f.depende_de.as_ref()
            .map(|d| d.iter().map(String::as_str).collect())
            .unwrap_or_else(|| if i == 0 { vec![] } else { vec![fases[i - 1].id.as_str()] });
        ids.into_iter().filter_map(|id| indices.get(id).copied()).collect()
    }).collect();
    let mut cache = vec![HashSet::new(); fases.len()];
    fn rec(i: usize, deps: &[Vec<usize>], cache: &mut [HashSet<usize>], visitando: &mut HashSet<usize>) {
        if !visitando.insert(i) { return; }
        for &d in &deps[i] {
            if cache[i].insert(d) {
                rec(d, deps, cache, visitando);
                let sub: Vec<usize> = cache[d].iter().copied().collect();
                cache[i].extend(sub);
            }
        }
        visitando.remove(&i);
    }
    let mut visitando = HashSet::new();
    for i in 0..fases.len() {
        rec(i, &deps, &mut cache, &mut visitando);
    }
    cache
}

fn archivo_config_disponible(
    nombre_config: &str,
    fase_idx: usize,
    fases: &[FasePrevista],
    ancestros: &[HashSet<usize>],
    repo: Option<&std::path::Path>,
) -> bool {
    let coincide = |ruta: &str| {
        std::path::Path::new(ruta)
            .file_name()
            .and_then(|n| n.to_str())
            == Some(nombre_config)
    };
    if fases[fase_idx].archivos.iter().any(|p| coincide(p)) {
        return true;
    }
    if ancestros[fase_idx].iter().any(|&dep| fases[dep].archivos.iter().any(|p| coincide(p))) {
        return true;
    }
    if let Some(raiz) = repo {
        if raiz.join(nombre_config).is_file() {
            return true;
        }
        // También revisa subdirectorios donde esta fase o sus dependencias escriben archivos.
        for ruta in fases[fase_idx].archivos.iter().chain(
            ancestros[fase_idx].iter().flat_map(|&dep| fases[dep].archivos.iter())
        ) {
            let mut dir = std::path::Path::new(ruta).parent();
            while let Some(d) = dir {
                if d.as_os_str().is_empty() { break; }
                let rel = d.to_string_lossy().replace('\\', "/");
                if let Ok(seguro) = crate::scope_audit::ruta_segura(raiz, &rel) {
                    if seguro.join(nombre_config).is_file() {
                        return true;
                    }
                }
                dir = d.parent();
            }
        }
    }
    false
}

/// Valida el detalle del plan y exige un `comando_pruebas` ejecutable (y sus archivos de configuración)
/// cuando ni el repositorio ni la plantilla tienen ya un comando de pruebas detectado.
pub fn validar_detalle_con_contexto(
    fases: &[FasePrevista],
    repo: Option<&std::path::Path>,
    comando_base: Option<&str>,
) -> Result<(), String> {
    validar_detalle(fases)?;
    let tiene_comando_base = comando_base.is_some_and(|c| !c.trim().is_empty())
        || repo.and_then(crate::contexto_proyecto::comando_pruebas).is_some();
    let ancestros = ancestros_fases(fases);
    for (i, fase) in fases.iter().enumerate() {
        let cmd_fase = fase.comando_pruebas.as_deref().map(str::trim).filter(|c| !c.is_empty());
        if fase_requiere_comando_pruebas(fase) && cmd_fase.is_none() && !tiene_comando_base {
            return Err(format!(
                "La fase «{}» debe declarar un comando_pruebas ejecutable porque el repositorio no tiene pruebas configuradas.",
                fase.titulo
            ));
        }
        if let Some(cmd) = cmd_fase {
            crate::trusted_runner::validar_pruebas_planificador(cmd)?;
            for req in crate::trusted_runner::archivos_config_requeridos(cmd) {
                if !archivo_config_disponible(req, i, fases, &ancestros, repo) {
                    return Err(format!(
                        "La fase «{}» usa «{cmd}», pero falta {req} en el repositorio, en sus archivos o en una fase de la que depende.",
                        fase.titulo
                    ));
                }
            }
        }
    }
    Ok(())
}

fn area_archivo(ruta: &str) -> Option<&'static str> {
    let area = ruta.split('/').next()?;
    let archivo = std::path::Path::new(ruta);
    let nombre = archivo.file_stem().and_then(|s| s.to_str());
    if matches!(area, "api" | "backend" | "server" | "migrations")
        || matches!(nombre, Some("server" | "api")) || ruta.ends_with(".sql") {
        return Some("backend");
    }
    let extension = archivo.extension().and_then(|s| s.to_str());
    if matches!(area, "frontend") || matches!(extension, Some("html" | "css" | "svelte" | "vue" | "jsx" | "tsx")) {
        return Some("frontend");
    }
    None
}

fn solapan(a: &str, b: &str) -> bool {
    a == b || (a.ends_with('/') && b.starts_with(a)) || (b.ends_with('/') && a.starts_with(b))
}

fn id_a_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Id {
        Texto(String),
        Entero(i64),
    }
    Ok(match Id::deserialize(deserializer)? {
        Id::Texto(s) => s,
        Id::Entero(n) => n.to_string(),
    })
}

fn primer_array_json(texto: &str) -> Option<&str> {
    let inicio = texto.find('[')?;
    let mut profundidad = 0;
    let mut en_cadena = false;
    let mut escape = false;
    for (offset, caracter) in texto[inicio..].char_indices() {
        if en_cadena {
            if escape {
                escape = false;
            } else if caracter == '\\' {
                escape = true;
            } else if caracter == '"' {
                en_cadena = false;
            }
        } else {
            match caracter {
                '"' => en_cadena = true,
                '[' => profundidad += 1,
                ']' => {
                    profundidad -= 1;
                    if profundidad == 0 {
                        return Some(&texto[inicio..inicio + offset + caracter.len_utf8()]);
                    }
                }
                _ => {}
            }
        }
    }
    None
}

pub fn incluir_pruebas_relacionadas(fases: &mut [FasePrevista], repo: Option<&std::path::Path>) {
    crate::alcance_pruebas::incluir_pruebas_relacionadas(fases, repo);
}

pub fn validar_fases(texto: &str) -> Result<Vec<FasePrevista>, String> {
    validar_fases_con(texto, false)
}

/// Como `validar_fases`, pero corrige antes los errores deterministas de un plan recién generado,
/// para no gastar otra consulta en ellos.
pub fn validar_fases_del_planificador(texto: &str) -> Result<Vec<FasePrevista>, String> {
    validar_fases_con(texto, true)
}

fn corregir_plan(fases: &mut [FasePrevista]) {
    let de_capa: Vec<usize> = (0..fases.len())
        .filter(|&i| matches!(fases[i].area.as_str(), "frontend" | "backend"))
        .collect();
    for &i in &de_capa {
        let fase = &mut fases[i];
        let ajena = if fase.area == "frontend" { "backend" } else { "frontend" };
        if fase.archivos.iter().any(|p| area_archivo(p) == Some(ajena)) {
            fase.area = "otro".into();
            fase.ruta_captura = None;
        } else if fase.area == "backend" {
            fase.ruta_captura = None;
        }
    }
    // Sin las dos capas no hay nada que integrar.
    if !["frontend", "backend"].iter().all(|a| fases.iter().any(|f| f.area == *a)) {
        return;
    }
    for i in 0..fases.len() {
        if fases[i].area != "integracion" {
            continue;
        }
        for &j in &de_capa {
            let actuales = fases[i].depende_de.clone().unwrap_or_else(|| {
                i.checked_sub(1).map(|previa| fases[previa].id.clone()).into_iter().collect()
            });
            // Si la otra fase ya depende de la integración, añadirla crearía un ciclo.
            if actuales.contains(&fases[j].id) || ancestros_fases(fases)[j].contains(&i) {
                continue;
            }
            let mut nuevas = actuales;
            nuevas.push(fases[j].id.clone());
            fases[i].depende_de = Some(nuevas);
        }
    }
}

fn validar_fases_con(texto: &str, corregir: bool) -> Result<Vec<FasePrevista>, String> {
    if texto.len() > 64 * 1024 { return Err("El plan supera 64 KiB.".into()); }
    let json = primer_array_json(texto).unwrap_or(texto);
    let mut fases: Vec<FasePrevista> =
        serde_json::from_str(json).map_err(|e| format!("JSON de fases inválido: {e}"))?;
    if fases.is_empty() {
        return Err("El plan debe contener al menos una fase".into());
    }
    for f in &mut fases {
        if f.id.trim().is_empty() || f.titulo.trim().is_empty() {
            return Err("El plan contiene una fase sin id o título".into());
        }
        if !matches!(
            f.area.as_str(),
            "backend" | "frontend" | "integracion" | "pruebas" | "docs" | "datos" | "otro"
        ) {
            f.area = "otro".into();
        }
        f.ruta_captura = f.ruta_captura.as_deref().and_then(normalizar_ruta_local);
        let mut rutas_vistas = HashSet::new();
        f.endpoints = f
            .endpoints
            .iter()
            .filter_map(|ruta| normalizar_ruta_local(ruta))
            .filter(|ruta| rutas_vistas.insert(ruta.clone()))
            .collect();
        if f.detalle.chars().count() > 600 {
            f.detalle = f.detalle.chars().take(600).collect();
        }
        f.archivos = f
            .archivos
            .iter()
            .filter_map(|ruta| {
            let ruta = ruta.trim();
                if ruta.is_empty()
                    || ruta.starts_with('/')
                    || ruta.split('/').any(|parte| parte == "..")
                {
                    return None;
                }
            if let Some((prefijo, _)) = ruta.split_once('*') {
                let directorio = prefijo.rsplit_once('/').map(|(dir, _)| format!("{dir}/"))?;
                    if directorio.split('/').any(|parte| parte == "..") {
                        return None;
                    }
                return Some(directorio);
            }
            Some(ruta.to_owned())
            })
            .collect();
        let mut archivos = std::mem::take(&mut f.archivos);
        archivos.sort();
        archivos.dedup();
        for ruta in archivos {
            if !f.archivos.last().is_some_and(|prev| prev.ends_with('/') && ruta.starts_with(prev)) {
                f.archivos.push(ruta);
            }
        }
    }
    if corregir {
        corregir_plan(&mut fases);
    }
    let indices: HashMap<_, _> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.as_str(), i))
        .collect();
    if indices.len() != fases.len() {
        return Err("El plan contiene ids de fase duplicados".into());
    }
    let deps: Vec<Vec<usize>> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let ids = f
                .depende_de
                .as_ref()
                .map(|d| d.iter().map(String::as_str).collect::<Vec<_>>())
                .unwrap_or_else(|| {
                    if i == 0 {
                        vec![]
                    } else {
                        vec![fases[i - 1].id.as_str()]
                    }
                });
            let mut unicos = HashSet::new();
            ids.into_iter()
                .map(|id| {
                    if !unicos.insert(id) {
                        return Err(format!("La fase '{}' repite la dependencia '{id}'", f.id));
                    }
                    if id == f.id {
                        return Err(format!("La fase '{}' no puede depender de sí misma", f.id));
                    }
                    indices.get(id).copied().ok_or_else(|| {
                        format!("La fase '{}' depende del id inexistente '{id}'", f.id)
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<_, _>>()?;
    let mut estado = vec![0u8; fases.len()];
    fn visitar(i: usize, deps: &[Vec<usize>], estado: &mut [u8]) -> bool {
        if estado[i] == 1 {
            return false;
        }
        if estado[i] == 2 {
            return true;
        }
        estado[i] = 1;
        if deps[i].iter().all(|&d| visitar(d, deps, estado)) {
            estado[i] = 2;
            true
        } else {
            false
        }
    }
    if (0..fases.len()).any(|i| !visitar(i, &deps, &mut estado)) {
        return Err("El plan contiene un ciclo de dependencias entre fases".into());
    }
    let mut alcanzables = vec![HashSet::new(); fases.len()];
    fn ancestros(i: usize, deps: &[Vec<usize>], cache: &mut [HashSet<usize>]) {
        for &d in &deps[i] {
            if cache[i].insert(d) {
                ancestros(d, deps, cache);
                let anteriores = cache[d].clone();
                cache[i].extend(anteriores);
            }
        }
    }
    for i in 0..fases.len() {
        ancestros(i, &deps, &mut alcanzables);
    }
    for i in 0..fases.len() {
        for j in i + 1..fases.len() {
            if alcanzables[i].contains(&j) || alcanzables[j].contains(&i) {
                continue;
            }
            let compartidos: Vec<_> = fases[i]
                .archivos
                .iter()
                .filter(|a| fases[j].archivos.iter().any(|b| solapan(a, b)))
                .collect();
            if !compartidos.is_empty() {
                return Err(format!(
                    "Las fases '{}' y '{}' son independientes pero comparten archivos: {}",
                    fases[i].id,
                    fases[j].id,
                    compartidos
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ));
            }
        }
    }
    incluir_pruebas_relacionadas(&mut fases, None);
    Ok(fases)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_plan_detallado_y_conserva_compatibilidad_con_cache_antigua() {
        let anterior = r#"[{"id":"a","titulo":"API","area":"backend","detalle":"Salud","archivos":["server.ts"]}]"#;
        let mut fases = validar_fases(anterior).unwrap();
        assert!(fases[0].pasos.is_empty());
        assert!(validar_plan_nuevo(&fases).is_err());
        fases[0].objetivo = "Exponer el estado del servidor".into();
        fases[0].pasos = vec!["Responder GET".into()];
        fases[0].pruebas = vec!["Ejecutar prueba de estado".into()];
        fases[0].criterios = vec!["Devuelve 200".into()];
        fases[0].endpoints = vec!["/api/salud".into()];
        fases[0].motivo_fase_unica = Some("La ruta se resuelve con una línea.".into());
        let json = serde_json::to_string(&fases).unwrap();
        assert_eq!(validar_fases(&json).unwrap(), fases);
        assert!(validar_detalle(&fases).is_ok());
        assert!(validar_fases(&json.replace("/api/salud", "//externo/salud")).unwrap()[0].endpoints.is_empty());
    }

    #[test]
    fn normaliza_rutas_locales_y_descarta_externas_o_invalidas() {
        assert_eq!(normalizar_ruta_local("GET /api/campanas").as_deref(), Some("/api/campanas"));
        assert_eq!(normalizar_ruta_local("post /api/campanas/:id").as_deref(), Some("/api/campanas/1"));
        assert_eq!(normalizar_ruta_local("PUT /api/campanas/{id}/items/{item_id}").as_deref(), Some("/api/campanas/1/items/1"));
        assert_eq!(normalizar_ruta_local("PATCH /api/x?pagina=1#top").as_deref(), Some("/api/x"));
        assert_eq!(normalizar_ruta_local("DELETE http://localhost:3000/api/campanas/:id?forzar=1").as_deref(), Some("/api/campanas/1"));
        assert_eq!(normalizar_ruta_local("https://localhost/api/salud").as_deref(), Some("/api/salud"));
        assert_eq!(normalizar_ruta_local("http://127.0.0.1:8080/api/salud?v=2").as_deref(), Some("/api/salud"));
        assert_eq!(normalizar_ruta_local("127.0.0.1:3000/panel#resumen").as_deref(), Some("/panel"));
        assert_eq!(normalizar_ruta_local("http://localhost:3000").as_deref(), Some("/"));
        assert_eq!(normalizar_ruta_local("http://localhost:3000?tab=1").as_deref(), Some("/"));

        for invalida in [
            "",
            "   ",
            "?pagina=1",
            "//externo/salud",
            "https://api.externo.com/api/salud",
            "http://localhost.externo.com/api/salud",
            "http://localhost:abc/api/salud",
            "http://localhost:3000//externo/salud",
            "/api/../secreto",
            "/api/con espacio",
            "GET https://externo.com/api",
            "sin-barra",
        ] {
            assert_eq!(normalizar_ruta_local(invalida), None, "debía descartarse: {invalida}");
        }
    }

    #[test]
    fn validar_fases_normaliza_y_descarta_rutas_sin_fallar_el_plan() {
        let entrada = r#"[
          {
            "id":"api",
            "titulo":"API",
            "area":"backend",
            "detalle":"Endpoints",
            "archivos":["backend/server.ts"],
            "endpoints":[
              "GET /api/campanas",
              "POST /api/campanas/:id",
              "PUT /api/campanas/{id}?activo=1",
              "http://localhost:3000/api/salud#ok",
              "https://externo.com/api/malo",
              "/api/../secreto",
              "//externo/salud"
            ]
          },
          {
            "id":"ui",
            "titulo":"Interfaz",
            "area":"frontend",
            "detalle":"Vista",
            "archivos":["frontend/index.html"],
            "ruta_captura":"GET http://127.0.0.1:5173/campanas/:id?vista=lista#inicio"
          },
          {
            "id":"api_invalida",
            "titulo":"API externa",
            "area":"backend",
            "detalle":"Solo inválidas",
            "archivos":["backend/otra.ts"],
            "endpoints":["https://externo.com/x", "//externo/y"]
          }
        ]"#;
        let fases = validar_fases(entrada).unwrap();
        assert_eq!(fases[0].endpoints, vec!["/api/campanas", "/api/campanas/1", "/api/salud"]);
        assert_eq!(fases[1].ruta_captura.as_deref(), Some("/campanas/1"));
        assert!(fases[2].endpoints.is_empty());
    }

    #[test]
    fn separa_api_interfaz_e_integracion_con_dependencias() {
        let entrada = r#"[
          {"id":"api","titulo":"API","area":"backend","detalle":"Salud","objetivo":"Exponer salud","pasos":["Crear ruta"],"criterios":["200"],"pruebas":["Prueba de ruta"],"archivos":["backend/server.ts"],"depende_de":[],"endpoints":["/api/salud"]},
          {"id":"ui","titulo":"Interfaz","area":"frontend","detalle":"Pantalla","objetivo":"Mostrar estado","pasos":["Construir vista"],"criterios":["Vista visible"],"pruebas":["Prueba de vista"],"archivos":["frontend/index.html"],"depende_de":[],"ruta_captura":"/"},
          {"id":"union","titulo":"Conexión","area":"integracion","detalle":"Cliente","objetivo":"Consultar la API","pasos":["Conectar el cliente"],"criterios":["Estado visible"],"pruebas":["Prueba de integración"],"archivos":["clientes/salud.ts"],"depende_de":["api","ui"],"ruta_captura":"/"}
        ]"#;
        let fases = validar_fases(entrada).unwrap();
        assert!(validar_detalle(&fases).is_ok());
        assert!(validar_detalle(&fases[..2]).is_err());
        let mezclado = entrada.replace("\"backend/server.ts\"", "\"backend/server.ts\",\"frontend/otra.html\"");
        assert!(validar_detalle(&validar_fases(&mezclado).unwrap()).is_err());
        let mezclado = entrada.replace("\"frontend/index.html\"", "\"frontend/index.html\",\"server.ts\"");
        assert!(validar_detalle(&validar_fases(&mezclado).unwrap()).is_err());
    }
    #[test]
    fn valida_estructura_y_rechaza_array_vacio() {
        let ok = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]},{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}]"#;
        assert_eq!(validar_fases(ok).unwrap().len(), 2);
        assert!(validar_fases("[]").is_err());
        assert!(
            validar_fases(&ok.replace("src/lib.rs", "../secreto")).unwrap()[0]
                .archivos
                .is_empty()
        );
    }

    #[test]
    fn normaliza_campos_informativos_y_rutas() {
        let entrada = r#"[{"id":"1","titulo":"Base","area":"infra","detalle":"Una sola frase.","archivos":["", "/etc/passwd", "../secreto", "src/*.rs", "src/**", "src/lib.rs"]}]"#;
        let fase = &validar_fases(entrada).unwrap()[0];
        assert_eq!(fase.area, "otro");
        assert_eq!(fase.detalle, "Una sola frase.");
        assert_eq!(fase.archivos, ["src/"]);
    }

    #[test]
    fn compacta_directorios_sin_confundir_prefijos_de_nombres() {
        let entrada = r#"[{"id":"1","titulo":"Base","area":"backend","detalle":"","archivos":["src/a.ts","src/","src/sub/b.ts","src2/a.ts","LEEME.md","LEEME.md"]}]"#;
        assert_eq!(validar_fases(entrada).unwrap()[0].archivos, ["LEEME.md", "src/", "src2/a.ts"]);
    }

    #[test]
    fn permite_archivos_vacios_y_trunca_detalle_largo() {
        let entrada = format!(
            r#"[{{"id":"1","titulo":"Base","area":"otro","detalle":"{}","archivos":[]}}]"#,
            "a".repeat(601)
        );
        let fase = &validar_fases(&entrada).unwrap()[0];
        assert_eq!(fase.detalle.chars().count(), 600);
        assert!(fase.archivos.is_empty());
    }

    #[test]
    fn rechaza_solo_campos_obligatorios_ausentes_o_json_invalido() {
        for entrada in [
            r#"[{"titulo":"Base","area":"otro","detalle":"","archivos":[]}]"#,
            r#"[{"id":"1","area":"otro","detalle":"","archivos":[]}]"#,
            "no json",
        ] {
            assert!(validar_fases(entrada).is_err());
        }
    }

    fn fases_con_id(id: &str) -> String {
        format!(
            r#"[{{"id":{id},"titulo":"Base","area":"backend","detalle":"Crear la base. Verificar compilación.","archivos":["src/lib.rs"]}},{{"id":"2","titulo":"UI","area":"frontend","detalle":"Añadir vista. Revisar flujo.","archivos":["src/view.rs"]}}]"#
        )
    }

    #[test]
    fn acepta_id_numerico() {
        assert_eq!(validar_fases(&fases_con_id("1")).unwrap()[0].id, "1");
    }

    #[test]
    fn acepta_bloque_markdown() {
        let entrada = format!("```json\n{}\n```", fases_con_id("\"1\""));
        assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
    }

    #[test]
    fn acepta_texto_alrededor_del_array() {
        let entrada = format!("Resultado del agente:\n{}\nFin.", fases_con_id("\"1\""));
        assert_eq!(validar_fases(&entrada).unwrap().len(), 2);
    }

    fn fase(id: &str, archivos: &[&str], depende_de: Option<Vec<&str>>) -> String {
        let mut value = serde_json::json!({"id":id,"titulo":id,"area":"otro","detalle":"x","archivos":archivos});
        if let Some(deps) = depende_de {
            value["depende_de"] = serde_json::json!(deps);
        }
        value.to_string()
    }

    #[test]
    fn rechaza_ciclo_e_id_inexistente() {
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], Some(vec!["b"])),
            fase("b", &["b.rs"], Some(vec!["a"]))
        ))
        .unwrap_err()
        .contains("ciclo"));
        assert!(validar_fases(&format!(
            "[{}]",
            fase("a", &["a.rs"], Some(vec!["fantasma"]))
        ))
        .unwrap_err()
        .contains("inexistente"));
    }

    #[test]
    fn rechaza_ids_duplicados_dependencia_repetida_y_archivos_independientes_compartidos() {
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], None),
            fase("a", &["b.rs"], None)
        ))
        .unwrap_err()
        .contains("duplicados"));
        assert!(validar_fases(&format!(
            "[{},{}]",
            fase("a", &["a.rs"], None),
            fase("b", &["b.rs"], Some(vec!["a", "a"]))
        ))
        .unwrap_err()
        .contains("repite"));
        let e = validar_fases(&format!(
            "[{},{}]",
            fase("a", &["shared.rs"], Some(vec![])),
            fase("b", &["shared.rs"], Some(vec![]))
        ))
        .unwrap_err();
        assert!(e.contains("a") && e.contains("b") && e.contains("shared.rs"));
    }

    #[test]
    fn ausencia_de_dependencias_preserva_cadena_y_compartir_archivo_en_secuencia_es_valido() {
        let fases = validar_fases(&format!(
            "[{},{}]",
            fase("a", &["shared.rs"], None),
            fase("b", &["shared.rs"], None)
        ))
        .unwrap();
        assert_eq!(fases[0].depende_de, None);
        assert_eq!(fases[1].depende_de, None);
    }

    #[test]
    fn acepta_ene_y_acentos_en_rutas_locales_y_codifica_url() {
        for valida in [
            "/api/campañas",
            "/api/categorías/1",
            "/pingüino",
            "/API/Ñandú/ÁÉÍÓÚ/Ü",
        ] {
            assert!(ruta_local(valida), "debía aceptarse: {valida}");
            assert_eq!(normalizar_ruta_local(valida).as_deref(), Some(valida));
        }
        assert_eq!(
            normalizar_ruta_local("GET /api/campañas/:id?activo=1").as_deref(),
            Some("/api/campañas/1")
        );
        assert_eq!(
            normalizar_ruta_local("http://localhost:3000/api/categorías/{categoría_id}#top").as_deref(),
            Some("/api/categorías/1")
        );
        for invalida in [
            "/api/a b",
            "//externo",
            "/api/../x",
            "/api/campañas?x=1",
            "/api/campañas#top",
            "/api/\"campañas\"",
            "/api/'campañas'",
        ] {
            assert!(!ruta_local(invalida), "debía rechazarse: {invalida}");
        }
        assert_eq!(codificar_ruta_url("/api/salud"), "/api/salud");
        assert_eq!(codificar_ruta_url("/api/campañas"), "/api/campa%C3%B1as");
        assert_eq!(codificar_ruta_url("/api/categorías/1"), "/api/categor%C3%ADas/1");
        assert_eq!(codificar_ruta_url("/pingüino"), "/ping%C3%BCino");
    }

    #[test]
    fn repo_vacio_exige_comando_pruebas_y_config_en_fase_o_dependencia() {
        let dir = std::env::temp_dir().join(format!("fiber-plan-vacio-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();

        let base_fase = |id: &str, area: &str, archivos: Vec<&str>, cmd: Option<&str>, deps: Option<Vec<&str>>| FasePrevista {
            id: id.into(),
            titulo: format!("Fase {id}"),
            area: area.into(),
            detalle: "detalle".into(),
            archivos: archivos.into_iter().map(str::to_owned).collect(),
            depende_de: deps.map(|d| d.into_iter().map(str::to_owned).collect()),
            objetivo: "Objetivo claro".into(),
            pasos: vec!["Paso 1".into()],
            criterios: vec!["Criterio 1".into()],
            pruebas: vec!["Prueba 1".into()],
            comando_pruebas: cmd.map(str::to_owned),
            motivo_fase_unica: Some("Cambio único".into()),
            ..FasePrevista::default()
        };

        // Repo vacío + fase sin comando -> falla
        let sin_cmd = vec![base_fase("1", "backend", vec!["backend/app.py", "tests/test_app.py"], None, Some(vec![]))];
        let err = validar_detalle_con_contexto(&sin_cmd, Some(&dir), None).unwrap_err();
        assert!(err.contains("comando_pruebas"), "{err}");

        // Repo vacío + fase con python3 -m pytest -> pasa
        let con_pytest = vec![base_fase("1", "backend", vec!["backend/app.py", "tests/test_app.py"], Some("python3 -m pytest"), Some(vec![]))];
        assert!(validar_detalle_con_contexto(&con_pytest, Some(&dir), None).is_ok());

        // Comando con && -> rechazado
        let con_shell = vec![base_fase("1", "backend", vec!["backend/app.py"], Some("python3 -m pytest && echo x"), Some(vec![]))];
        assert!(validar_detalle_con_contexto(&con_shell, Some(&dir), None).is_err());

        // cargo test sin Cargo.toml en repo ni en archivos -> falla
        let sin_cargo_toml = vec![base_fase("1", "backend", vec!["src/lib.rs"], Some("cargo test --offline"), Some(vec![]))];
        let err = validar_detalle_con_contexto(&sin_cargo_toml, Some(&dir), None).unwrap_err();
        assert!(err.contains("Cargo.toml"), "{err}");

        // Cargo.toml en fase de la que depende -> pasa
        let mut f1 = base_fase("1", "datos", vec!["Cargo.toml", "src/schema.rs"], Some("cargo test --offline"), Some(vec![]));
        f1.motivo_fase_unica = None;
        let mut f2 = base_fase("2", "backend", vec!["src/api.rs"], Some("cargo test --offline"), Some(vec!["1"]));
        f2.motivo_fase_unica = None;
        assert!(validar_detalle_con_contexto(&[f1, f2], Some(&dir), None).is_ok());

        // Fase docs sin comando en repo vacío -> pasa
        let docs = vec![base_fase("1", "docs", vec!["docs/guia.md"], None, Some(vec![]))];
        assert!(validar_detalle_con_contexto(&docs, Some(&dir), None).is_ok());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rechaza_entregables_sin_definir_y_acepta_crear_tickets_completos() {
        let base = FasePrevista {
            id: "datos".into(), titulo: "Crear los tickets".into(), area: "datos".into(),
            objetivo: "Crear 10 tickets de soporte realistas; la persona eligió que Quimera lo decida".into(),
            detalle: "Guardar los 10 tickets en public/datos/tickets.json".into(),
            archivos: vec!["public/datos/tickets.json".into(), "tests/tickets.test.ts".into()],
            pasos: vec!["Crear asunto, solicitante, prioridad, estado y detalle de cada ticket".into()],
            criterios: vec!["Exactamente 10 tickets sin repetirse, campos completos, identificadores únicos, tres opciones distintas y una sola correcta por ticket".into()],
            pruebas: vec!["Comprobar cantidad, campos, unicidad y una sola solución correcta".into()],
            motivo_fase_unica: Some("Solo crear los datos".into()),
            ..FasePrevista::default()
        };
        assert!(validar_detalle(&[base.clone()]).is_ok());
        for marca in ["por confirmar", "PENDIENTE DE CONFIRMACIÓN", "por\nconfirmar"] {
            for campo in 0..6 {
                let mut fase = base.clone();
                match campo {
                    0 => fase.detalle = marca.into(), 1 => fase.objetivo = marca.into(),
                    2 => fase.titulo = marca.into(), 3 => fase.pasos.push(marca.into()),
                    4 => fase.criterios.push(marca.into()), _ => fase.pruebas.push(marca.into()),
                }
                assert!(validar_detalle(&[fase]).unwrap_err().starts_with("CONTENIDO_SIN_DEFINIR:"));
            }
        }
    }
}
