use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

pub const CONTENIDO_DEL_PEDIDO: &str = "Si el pedido solicita que la app traiga datos o contenido fijo (tickets, preguntas, productos, textos), encarga a una fase crearlos y guardarlos en el archivo de datos, antes de consumirlos. Incluye criterios y pruebas de cantidad exacta pedida, campos completos, identificadores únicos y contenido sin repetirse; nunca archivos vacíos, marcadores ni contenido por confirmar o pendiente de confirmación. Para tickets con tres soluciones, crea tres opciones distintas y exactamente una correcta por ticket, con una prueba que lo compruebe. El contenido que se pide crear es un entregable, no un dato del negocio que deba aportar la persona. Si la persona elige «Que Quimera lo decida», inventa contenido realista respetando el pedido y escribe esa decisión en el plan. Si falta una decisión imprescindible ajena al contenido solicitado, pregunta antes de crear; no dejes entregables pendientes.";

/// Reglas que comprueban `validar_detalle` y `validar_fases`, dichas al planificador antes de que responda.
pub const REGLAS_DEL_PLAN: &str = "Si el proyecto no es web y procesa archivos o datos, encarga a la última fase crear quimera.prueba-real.json y su programa con métricas que detecten datos dañados. El plan se rechaza si incumple cualquiera de estas reglas. \
1) Cada fase tiene objetivo, pasos, criterios, pruebas y archivos, sin elementos vacíos. \
2) Archivos de backend son los de las carpetas api/, backend/, server/ o migrations/, los llamados server.* o api.* y los .sql. Archivos de frontend son los de la carpeta frontend/ y los .html, .css, .svelte, .vue, .jsx y .tsx. Una fase con area \"backend\" no lleva archivos de frontend y una con area \"frontend\" no lleva archivos de backend; si una fase necesita ambos, usa area \"otro\". \
3) Toda fase con area \"frontend\" declara ruta_captura; una fase \"backend\" nunca la declara. \
4) Si hay alguna fase \"frontend\" y alguna \"backend\", existe una fase \"integracion\" cuyo depende_de incluye el id de todas ellas, y ningún archivo de frontend se repite en backend. \
5) Dos fases que no dependen una de otra no comparten archivos. \
6) comando_pruebas solo puede ser: cargo test --offline (requiere Cargo.toml), bun test, bun run test o npm test (estos dos requieren package.json), python3 -m pytest -q, python3 -m unittest discover -s tests, go test ./... (requiere go.mod) o node --test. No agregues otras opciones, como --manifest-path, ni operadores de shell. El archivo que requiere el comando existe ya o está en los archivos de la fase o de una fase de la que depende. Sin comando detectado, toda fase de código declara comando_pruebas.";

pub const REGLA_LOTES: &str = "Toda fase que produzca en serie entidades de un mismo tipo, cada una con investigación o redacción propia, o que genere más de 200 KB de datos, declara lote_datos con serie (nombre estable del tipo de entidad), desde, hasta (índices inclusivos desde 1), total (cantidad exacta pedida, igual en todos los lotes de esa serie) y bytes_estimados (entero positivo para los datos de ese lote). Omite lote_datos para fases que no producen datos en serie, aunque lean muchos datos o editen muchos archivos, y para registros simples que salen juntos de una misma fuente o de un script (por ejemplo, una tabla de 84 cantones): esos van en una sola fase. Cada lote admite hasta 8 entidades y hasta 200 000 bytes (200 KB). Si la serie cabe en una fase, mantenla junta. Si supera algún límite, propón lotes consecutivos que cubran de 1 a total sin huecos ni repeticiones. Por cantidad, usa hasta 8 por lote (25 partidos: 1–8, 9–16, 17–24 y 25); reduce el rango si hace falta por tamaño. Titula cada lote con su rango, hazlo depender del anterior y dale archivos de escritura propios, incluidas sus pruebas. Pon los archivos compartidos de índice o unión en una fase aparte. Describe el rango exacto y cómo se comprobarán la cantidad y los identificadores únicos. Los lotes de una serie cuentan como una fase para el límite habitual, con un máximo de 50 fases reales por plan.";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LoteDatos {
    pub serie: String,
    pub desde: u32,
    pub hasta: u32,
    pub total: u32,
    pub bytes_estimados: u64,
}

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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lote_datos: Option<LoteDatos>,
    /// Puntos del pedido que comprueba cada criterio de esta fase.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cubre: Vec<Cita>,
    /// Solo para leer planes guardados por el método de varias consultas.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requisitos: Vec<String>,
}

/// `criterio` es la posición, desde 1, dentro de los criterios de la fase.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Cita {
    pub punto: String,
    pub criterio: usize,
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
    crate::objetivo_fases::validar_lotes(fases)?;
    let continuaciones = fases.iter()
        .filter(|f| f.lote_datos.as_ref().is_some_and(|l| l.desde > 1))
        .count();
    if !(1..=6).contains(&(fases.len() - continuaciones)) || fases.len() > crate::objetivo_fases::MAX_FASES {
        if continuaciones > 0 {
            return Err(format!("El plan admite hasta seis fases contando cada serie una sola vez y hasta {} fases en total.", crate::objetivo_fases::MAX_FASES));
        }
        return Err("El plan debe tener entre una y seis fases.".into());
    }
    if fases.len() == 1 && !fases[0].motivo_fase_unica.as_deref().is_some_and(|m| !m.trim().is_empty()) {
        return Err("Una sola fase requiere una justificación del planificador.".into());
    }
    Ok(())
}

/// El manifiesto y sus acompañantes son de todo el proyecto: ambas áreas pueden tocarlos.
fn es_configuracion_compartida(ruta: &str) -> bool {
    matches!(ruta.rsplit('/').next(), Some("package.json" | "bun.lock" | "tsconfig.json" | ".gitignore" | "README.md"))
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
    let compartido = frontend.iter().flat_map(|f| &f.archivos)
        .find(|a| !es_configuracion_compartida(a) && backend.iter().any(|b| b.archivos.iter().any(|p| solapan(a, p))));
    if let Some(archivo) = compartido {
        // El nombre permite que el reintento del planificador sepa qué mover.
        return Err(format!("Frontend y backend deben tener alcances de escritura separados. Ambos incluyen «{archivo}»: déjalo solo en una fase inicial de area otro o en la de integracion."));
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

fn carpeta_configuracion(archivos: &[String]) -> Option<&str> {
    let (carpeta, _) = archivos.first()?.split_once('/')?;
    // Las carpetas convencionales de código y pruebas pertenecen al paquete raíz.
    (!matches!(carpeta, "src" | "test" | "tests" | "examples" | "benches")
        && archivos.iter().all(|p| p.split_once('/').is_some_and(|(dir, _)| dir == carpeta)))
        .then_some(carpeta)
}

fn ruta_configuracion(carpeta: Option<&str>, nombre: &str) -> String {
    carpeta.map_or_else(|| nombre.to_owned(), |dir| format!("{dir}/{nombre}"))
}

/// Añade rutas exactas, empezando por las fases de las que dependen otras.
pub(crate) fn reparar_configuracion(
    fases: &mut [FasePrevista],
    repo: &std::path::Path,
    paquete_raiz_provisionado: bool,
) -> Result<Vec<String>, String> {
    use crate::scope_audit::{patron_valido, ruta_segura};

    let requeridos: Vec<_> = fases.iter().map(|f| {
        f.comando_pruebas.as_deref().map_or(&[][..], |cmd| {
            crate::trusted_runner::archivos_config_requeridos(cmd.trim())
        })
    }).collect();
    let cargo_en_fase = crate::dependencias_stack::instalacion_en_fase();
    let crates: Vec<_> = fases.iter().zip(&requeridos).map(|(fase, req)| {
        if cargo_en_fase && req.contains(&"Cargo.toml") {
            instalador_rs::manifiestos_rust(&fase.archivos.iter().map(String::as_str).collect::<Vec<_>>())
        } else {
            Default::default()
        }
    }).collect();
    let usa_workspace = crates.iter().flatten().collect::<HashSet<_>>().len() > 1;
    let ancestros = ancestros_fases(fases);
    let mut orden: Vec<_> = (0..fases.len()).collect();
    orden.sort_by_key(|&i| ancestros[i].len());
    let mut crates_vistos = HashSet::new();
    let mut reparaciones = Vec::new();
    for i in orden {
        let carpeta = carpeta_configuracion(&fases[i].archivos);
        let mut candidatas = crates[i].clone();
        let es_bun = fases[i].comando_pruebas.as_deref()
            .is_some_and(|cmd| cmd.split_ascii_whitespace().next() == Some("bun"));
        for &req in requeridos[i] {
            if req == "Cargo.toml" && (!cargo_en_fase || !crates[i].is_empty()) {
                continue;
            }
            let provisionado = req == "package.json" && paquete_raiz_provisionado;
            if es_bun || (!provisionado && !archivo_config_disponible(req, i, fases, &ancestros, Some(repo))) {
                candidatas.insert(ruta_configuracion(carpeta, req));
            }
        }
        let mut actualiza_workspace = false;
        if usa_workspace {
            for manifiesto in &crates[i] {
                if crates_vistos.insert(manifiesto) && !repo.join(manifiesto).is_file()
                    && (manifiesto == "Cargo.toml"
                        || !ancestros[i].iter().any(|&dep| fases[dep].archivos.contains(manifiesto)))
                {
                    actualiza_workspace = true;
                }
            }
        }
        if actualiza_workspace {
            candidatas.insert("Cargo.toml".into());
        }
        for ruta in candidatas {
            if fases[i].archivos.contains(&ruta) {
                continue;
            }
            let destino = ruta_segura(repo, &ruta).ok().filter(|_| patron_valido(&ruta))
                .filter(|p| !p.exists() || p.is_file())
                .ok_or_else(|| format!("No se pudo elegir una ruta segura para {ruta} en la fase {}.", fases[i].id))?;
            let es_workspace = actualiza_workspace && ruta == "Cargo.toml";
            if !es_workspace && (destino.is_file()
                || ruta == "package.json" && paquete_raiz_provisionado
                || ancestros[i].iter().any(|&dep| fases[dep].archivos.contains(&ruta)))
            {
                continue;
            }
            reparaciones.push(format!("Quimera agregó {ruta} a la fase {}.", fases[i].id));
            fases[i].archivos.push(ruta);
        }
    }
    Ok(reparaciones)
}

/// Valida el detalle del plan y exige un `comando_pruebas` ejecutable (y sus archivos de configuración)
/// cuando ni el repositorio ni la plantilla tienen ya un comando de pruebas detectado.
pub fn validar_detalle_con_contexto(
    fases: &[FasePrevista],
    repo: Option<&std::path::Path>,
    comando_base: Option<&str>,
) -> Result<(), String> {
    validar_detalle_con_provision(fases, repo, comando_base, false, false)
}

pub(crate) fn validar_detalle_con_provision(
    fases: &[FasePrevista],
    repo: Option<&std::path::Path>,
    comando_base: Option<&str>,
    paquete_provisionado: bool,
    cargo_provisionado: bool,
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
            for &req in crate::trusted_runner::archivos_config_requeridos(cmd) {
                let provisionado = req == "Cargo.toml" && cargo_provisionado
                    || req == "package.json" && paquete_provisionado;
                if !provisionado && !archivo_config_disponible(req, i, fases, &ancestros, repo) {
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
    crate::objetivo_fases::validar_lotes(&fases)?;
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
                .filter(|a| !es_configuracion_compartida(a) && fases[j].archivos.iter().any(|b| solapan(a, b)))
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
#[path = "planificacion_fases/pruebas.rs"]
mod tests;
