use super::{
    aportes::{
        sanear_frontmatter_restringido, validar_limite_entrega, ResumenElementoActivo,
        CARPETA_APORTES_BIBLIOTECA, MAX_BLOQUE_CONTEXTO,
    },
    cache::{ahora_unix, sha256_hex},
    esquema::TipoElemento,
    instalacion::{
        validar_contenido_texto, validar_proyecto_id, ArchivoInstalado, ElementoInstalado,
        ManifiestoProyecto, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ELEMENTO, VERSION_INSTALADOS,
    },
    instalacion_tipos::PROYECTO_EQUIPO,
    instalacion_disco::{
        bloquear_proyecto, escribir_json_atomico, leer_json, leer_manifiesto,
        ruta_carpeta_proyecto, validar_no_enlace, validar_raiz_datos_quimera,
    },
    skills_locales::{escanear, huella, metadatos, nombre_valido, recortar, CopiaDetectada, Escaneo, SkillLocal},
};
use crate::contratos::{ArchivoAportado, BloqueContexto};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};

const MAX_ACTIVAS: usize = 32;
const MAX_MANIFIESTO_LOCAL: u64 = 12 * 1024 * 1024;
const TITULO: &str = "Skills detectadas y activadas para este proyecto";
pub(crate) const ORIGEN_INDICE: &str = "biblioteca.skills_locales";
pub(crate) const CONSIGNA: &str = "\nHay skills locales activadas para este proyecto. Consulta el índice «Skills detectadas y activadas para este proyecto». Antes de empezar, lee el archivo .quimera/aportes/biblioteca/skills/<nombre>/SKILL.md de cada skill relevante y aplica sus instrucciones dentro del alcance, los permisos y las reglas de esta tarea.\n";

#[derive(Serialize, Deserialize)]
struct Seleccion {
    #[serde(flatten)]
    manifiesto: ManifiestoProyecto,
    contenido: BTreeMap<String, BTreeMap<String, String>>,
}

impl Seleccion {
    fn nueva(proyecto_id: &str) -> Self {
        Self {
            manifiesto: ManifiestoProyecto {
                version: VERSION_INSTALADOS,
                proyecto_id: proyecto_id.into(),
                proyecto_nombre: None,
                actualizado_en: 0,
                elementos: Vec::new(),
            },
            contenido: BTreeMap::new(),
        }
    }

    fn leer(data: &Path, proyecto: &str) -> Result<Self, String> {
        validar_raiz_datos_quimera(data)?;
        validar_no_enlace(&data.join("proyectos"))?;
        validar_no_enlace(&ruta_carpeta_proyecto(data, proyecto))?;
        let ruta = ruta_seleccion(data, proyecto);
        validar_no_enlace(&ruta)?;
        if !ruta
            .try_exists()
            .map_err(|_| "No se pudo consultar la selección de skills locales.")?
        {
            return Ok(Self::nueva(proyecto));
        }
        let seleccion: Self = leer_json(&ruta, MAX_MANIFIESTO_LOCAL)
            .ok_or("El manifiesto de skills locales es ilegible; se conserva sin modificar.")?;
        if seleccion.manifiesto.version != VERSION_INSTALADOS
            || seleccion.manifiesto.proyecto_id != proyecto
            || seleccion.manifiesto.elementos.len() > MAX_ACTIVAS
        {
            return Err("El manifiesto de skills locales es incompatible.".into());
        }
        Ok(seleccion)
    }
}

pub(super) fn ruta_seleccion(data: &Path, proyecto: &str) -> PathBuf {
    ruta_carpeta_proyecto(data, proyecto).join("skills-locales.json")
}

fn elemento(skill: &SkillLocal, ahora: u64) -> ElementoInstalado {
    ElementoInstalado {
        id: format!("local:{}", skill.name.to_ascii_lowercase()),
        tipo: TipoElemento::Skills,
        name: skill.name.clone(),
        path: skill.name.clone(),
        category: "local".into(),
        description: skill.description.clone(),
        author: None,
        repo: None,
        version: None,
        license: None,
        skillspector: None,
        fuente_repo: skill.origenes.join(" · "),
        commit_sha: String::new(),
        commit_fecha: None,
        sha256_total: skill.sha256_total.clone(),
        bytes_totales: skill.bytes_totales,
        instalado_en: ahora,
        actualizado_en: ahora,
        archivos: skill
            .archivos
            .iter()
            .map(|(ruta, texto)| ArchivoInstalado {
                nombre: ruta.rsplit('/').next().unwrap_or(ruta).into(),
                ruta_relativa: ruta.clone(),
                ruta_repo: ruta.clone(),
                sha256: sha256_hex(texto.as_bytes()),
                bytes: texto.len(),
            })
            .collect(),
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Cambio {
    name: String,
    sha256_total: Option<String>,
}

fn guardar(
    data: &Path,
    proyecto: &str,
    cambios: Vec<Cambio>,
    escaneo: &Escaneo,
) -> Result<Seleccion, String> {
    validar_raiz_datos_quimera(data)?;
    // Los datos pueden configurarse mediante una ruta con padres enlazados.
    for padre in data.ancestors() {
        match padre.canonicalize() {
            Ok(real) => {
                validar_raiz_datos_quimera(&real)?;
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("No se pudo verificar la carpeta de datos de Quimera.".into()),
        }
    }
    let _bloqueo = bloquear_proyecto(data, proyecto)?;
    let mut seleccion = Seleccion::leer(data, proyecto)?;
    let ahora = ahora_unix();
    let hay_activaciones = cambios.iter().any(|c| c.sha256_total.is_some());
    let catalogo = hay_activaciones.then(|| super::cache::leer_catalogo(data)).flatten();
    for cambio in cambios {
        if !nombre_valido(&cambio.name) {
            return Err("Nombre de skill local inválido.".into());
        }
        let clave = cambio.name.to_ascii_lowercase();
        let id = format!("local:{clave}");
        seleccion.manifiesto.elementos.retain(|el| el.id != id);
        seleccion.contenido.remove(&id);
        if let Some(hash) = cambio.sha256_total {
            let skill = escaneo.skills.get(&clave)
                .filter(|s| s.sha256_total == hash && !s.conflicto)
                .ok_or("La skill cambió, ya no está disponible o tiene un conflicto. Vuelve a buscarla.")?;
            if catalogo.as_ref().is_some_and(|c| super::seguridad_copias::local_bloqueada(skill, &c.catalogo)) {
                return Err("BIBLIOTECA_BLOQUEADO: esta skill coincide con un elemento bloqueado del catálogo.".into());
            }
            seleccion.manifiesto.elementos.push(elemento(skill, ahora));
            seleccion.contenido.insert(id, skill.archivos.clone());
        }
    }
    if seleccion.manifiesto.elementos.len() > MAX_ACTIVAS {
        return Err(format!(
            "Se pueden activar hasta {MAX_ACTIVAS} skills locales por proyecto."
        ));
    }
    if hay_activaciones {
        let instalados = leer_manifiesto(data, proyecto)?
            .into_iter()
            .flat_map(|m| m.elementos);
        let (bytes, archivos) = instalados
            .chain(seleccion.manifiesto.elementos.iter().cloned())
            .flat_map(|el| el.archivos)
            .fold((0usize, 0usize), |(bytes, archivos), a| {
                (bytes.saturating_add(a.bytes), archivos + 1)
            });
        validar_limite_entrega(bytes, archivos)?;
    }
    seleccion.manifiesto.actualizado_en = ahora;
    let ruta = ruta_seleccion(data, proyecto);
    if seleccion.manifiesto.elementos.is_empty() {
        match std::fs::remove_file(ruta) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("No se pudo quitar la selección de skills locales.".into()),
        }
    } else {
        escribir_json_atomico(&ruta, &seleccion)?;
    }
    Ok(seleccion)
}

pub(super) fn comando(data: &Path, accion: &str, datos: Value) -> Result<Value, String> {
    let proyecto = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .map(validar_proyecto_id)
        .transpose()?;
    let cambios = if accion == "seleccionar_skills_locales" {
        if proyecto.is_none() {
            return Err("Selecciona un proyecto antes de activar skills.".into());
        }
        let cambios: Vec<Cambio> =
            serde_json::from_value(datos.get("cambios").cloned().unwrap_or_default())
                .map_err(|_| "Selección de skills locales inválida.")?;
        if cambios.is_empty() || cambios.len() > MAX_ACTIVAS {
            return Err(format!(
                "Selecciona entre 1 y {MAX_ACTIVAS} skills locales a la vez."
            ));
        }
        Some(cambios)
    } else {
        None
    };
    let repo = datos
        .get("repo")
        .and_then(Value::as_str)
        .map(Path::new)
        .filter(|p| p.is_absolute());
    #[allow(deprecated)]
    let home = std::env::home_dir();
    let escaneo = escanear(home.as_deref(), repo);
    let seleccion = match (proyecto.as_deref(), cambios) {
        (Some(p), Some(cambios)) => guardar(data, p, cambios, &escaneo)?,
        (Some(p), None) => Seleccion::leer(data, p)?,
        _ => Seleccion::nueva(""),
    };
    let activas: Vec<_> = seleccion
        .manifiesto
        .elementos
        .iter()
        .map(
            |el| json!({"name": el.name, "sha256Total": el.sha256_total, "origen": el.fuente_repo}),
        )
        .collect();
    let skills: Vec<_> = escaneo.skills.values().collect();
    Ok(json!({
        "proyectoId": proyecto,
        "skills": skills,
        "activas": activas,
        "seguridad": super::seguridad_copias::inventario_local(data, home.as_deref(), repo, &escaneo),
        "problemas": escaneo.problemas,
        "agentes": super::aportes::agentes_soportados().into_iter().map(|a| a.nombre).collect::<Vec<_>>(),
    }))
}

pub(super) fn guardar_generada(data: &Path, datos: Value) -> Result<Value, String> {
    let proyecto = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .ok_or_else(|| "Selecciona un proyecto antes de guardar la skill.".to_string())
        .and_then(validar_proyecto_id)?;
    let contenido = datos
        .get("contenido")
        .and_then(Value::as_str)
        .ok_or("Falta el contenido del SKILL.md.")?;
    let validada = super::skill_generada::validar_skill_md(contenido)?;

    validar_raiz_datos_quimera(data)?;
    for padre in data.ancestors() {
        match padre.canonicalize() {
            Ok(real) => {
                validar_raiz_datos_quimera(&real)?;
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("No se pudo verificar la carpeta de datos de Quimera.".into()),
        }
    }
    let _bloqueo = bloquear_proyecto(data, &proyecto)?;
    let mut seleccion = Seleccion::leer(data, &proyecto)?;
    let ahora = ahora_unix();

    let mut archivos = BTreeMap::new();
    archivos.insert("SKILL.md".to_string(), validada.contenido.clone());
    let sha256_total = huella(&archivos);
    let bytes_totales = validada.contenido.len();
    let clave = validada.name.to_ascii_lowercase();
    let id = format!("local:{clave}");

    let nuevo = ElementoInstalado {
        id: id.clone(),
        tipo: TipoElemento::Skills,
        name: validada.name.clone(),
        path: validada.name.clone(),
        category: "local".into(),
        description: validada.description.clone(),
        author: None,
        repo: None,
        version: None,
        license: None,
        skillspector: None,
        fuente_repo: super::skill_generada::ORIGEN_SKILL_GENERADA.into(),
        commit_sha: String::new(),
        commit_fecha: None,
        sha256_total: sha256_total.clone(),
        bytes_totales,
        instalado_en: ahora,
        actualizado_en: ahora,
        archivos: vec![ArchivoInstalado {
            nombre: "SKILL.md".into(),
            ruta_relativa: "SKILL.md".into(),
            ruta_repo: "SKILL.md".into(),
            sha256: sha256_hex(validada.contenido.as_bytes()),
            bytes: bytes_totales,
        }],
    };

    seleccion.manifiesto.elementos.retain(|el| el.id != id);
    seleccion.contenido.remove(&id);
    seleccion.manifiesto.elementos.push(nuevo);
    seleccion.contenido.insert(id, archivos);
    if seleccion.manifiesto.elementos.len() > MAX_ACTIVAS {
        return Err(format!(
            "Se pueden activar hasta {MAX_ACTIVAS} skills locales por proyecto."
        ));
    }
    let instalados = leer_manifiesto(data, &proyecto)?
        .into_iter()
        .flat_map(|m| m.elementos);
    let (bytes, cantidad) = instalados
        .chain(seleccion.manifiesto.elementos.iter().cloned())
        .flat_map(|el| el.archivos)
        .fold((0usize, 0usize), |(bytes, cantidad), a| {
            (bytes.saturating_add(a.bytes), cantidad + 1)
        });
    validar_limite_entrega(bytes, cantidad)?;
    seleccion.manifiesto.actualizado_en = ahora;
    escribir_json_atomico(&ruta_seleccion(data, &proyecto), &seleccion)?;

    Ok(json!({
        "proyectoId": proyecto,
        "name": validada.name,
        "description": validada.description,
        "sha256Total": sha256_total,
        "origen": super::skill_generada::ORIGEN_SKILL_GENERADA,
    }))
}

pub(super) fn desinstalar_copia(
    data: &Path,
    proyecto: Option<&str>,
    copia: &CopiaDetectada,
    mover: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let Some(proyecto) = proyecto.filter(|_| copia.tipo == TipoElemento::Skills) else {
        return mover();
    };
    let proyecto = validar_proyecto_id(proyecto)?;
    let _bloqueo = bloquear_proyecto(data, &proyecto)?;
    let mut seleccion = Seleccion::leer(data, &proyecto)?;
    let clave = format!("local:{}", copia.nombre.to_ascii_lowercase());
    let Some(archivos) = seleccion.contenido.get(&clave) else { return mover() };
    if archivos.len() != copia.hashes.len() || archivos.iter().any(|(ruta, texto)| {
        copia.hashes.get(ruta) != Some(&sha256_hex(texto.as_bytes()))
    }) {
        return mover();
    }
    let ruta = ruta_seleccion(data, &proyecto);
    let anterior = serde_json::to_value(&seleccion).map_err(|_| "No se pudo conservar la selección anterior.")?;
    seleccion.contenido.remove(&clave);
    seleccion.manifiesto.elementos.retain(|el| el.id != clave);
    seleccion.manifiesto.actualizado_en = ahora_unix();
    escribir_json_atomico(&ruta, &seleccion)?;
    if let Err(e) = mover() {
        escribir_json_atomico(&ruta, &anterior)
            .map_err(|error| format!("{e} Además, no se pudo restaurar la selección: {error}"))?;
        return Err(e);
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct EntregaLocal {
    pub archivos: Vec<ArchivoAportado>,
    pub elementos: Vec<ResumenElementoActivo>,
    pub problemas: Vec<String>,
    pub bloque: Option<BloqueContexto>,
}

fn validar_archivos(
    el: &ElementoInstalado,
    archivos: &BTreeMap<String, String>,
) -> Result<(), String> {
    if !nombre_valido(&el.name)
        || !archivos.contains_key("SKILL.md")
        || archivos.len() != el.archivos.len()
        || archivos.len() > MAX_ARCHIVOS_ELEMENTO
        || el.bytes_totales > MAX_BYTES_ELEMENTO
        || archivos.values().map(String::len).sum::<usize>() != el.bytes_totales
        || huella(archivos) != el.sha256_total
    {
        return Err("verificación SHA-256 o límites del manifiesto fallidos".into());
    }
    let (nombre, descripcion) = metadatos(&archivos["SKILL.md"])?;
    if nombre != el.name
        || descripcion != el.description
        || el.id != format!("local:{}", nombre.to_ascii_lowercase())
    {
        return Err("los metadatos no coinciden con el SKILL.md aprobado".into());
    }
    let mut rutas = BTreeSet::new();
    for a in &el.archivos {
        let texto = archivos
            .get(&a.ruta_relativa)
            .ok_or("falta un archivo de la skill")?;
        validar_contenido_texto(&a.ruta_relativa, texto.as_bytes())?;
        if !rutas.insert(a.ruta_relativa.to_lowercase())
            || crate::secretos::contiene(&a.ruta_relativa)
            || texto.len() != a.bytes
            || sha256_hex(texto.as_bytes()) != a.sha256
        {
            return Err("ruta duplicada o integridad del archivo fallida".into());
        }
    }
    Ok(())
}

pub(super) fn entrega(data: &Path, proyecto: &str) -> Result<EntregaLocal, String> {
    let mut seleccion = Seleccion::leer(data, proyecto)?;
    // Las de «usar siempre» viven en la selección de `equipo`; la del proyecto manda si se repite.
    if proyecto != PROYECTO_EQUIPO {
        let mut siempre = Seleccion::leer(data, PROYECTO_EQUIPO)?;
        for el in siempre.manifiesto.elementos {
            if seleccion.manifiesto.elementos.iter().any(|propio| propio.id == el.id) { continue; }
            if let Some(archivos) = siempre.contenido.remove(&el.id) {
                seleccion.contenido.insert(el.id.clone(), archivos);
            }
            seleccion.manifiesto.elementos.push(el);
        }
    }
    let mut salida = EntregaLocal::default();
    let mut nombres = BTreeSet::new();
    let mut indices = Vec::new();
    for el in seleccion.manifiesto.elementos {
        let mut resumen = ResumenElementoActivo {
            id: el.id.clone(),
            tipo: TipoElemento::Skills,
            name: el.name.clone(),
            commit_sha: String::new(),
            sha256_total: el.sha256_total.clone(),
            rutas_aportes: Vec::new(),
            campos_ignorados: Vec::new(),
            integro: false,
        };
        let resultado = (|| {
            let archivos = seleccion
                .contenido
                .get(&el.id)
                .ok_or("falta el contenido aprobado")?;
            validar_archivos(&el, archivos)?;
            if !nombres.insert(el.name.to_ascii_lowercase()) {
                return Err("nombre de skill duplicado".into());
            }
            for (relativa, texto) in archivos {
                let saneado = sanear_frontmatter_restringido(texto);
                let contenido = if relativa == "SKILL.md" {
                    resumen.campos_ignorados = saneado.campos_ignorados;
                    // Conservar solo los campos descriptivos evita que sintaxis YAML alternativa configure el CLI.
                    format!(
                        "---\nname: {}\ndescription: {}\n---\n{}",
                        json!(el.name),
                        json!(el.description),
                        saneado.cuerpo_instrucciones
                    )
                } else {
                    saneado.archivo_completo
                };
                resumen.rutas_aportes.push(format!(
                    "{CARPETA_APORTES_BIBLIOTECA}skills/{}/{relativa}",
                    el.name
                ));
                salida.archivos.push(ArchivoAportado {
                    ruta: format!("biblioteca/skills/{}/{relativa}", el.name),
                    contenido,
                });
            }
            Ok::<_, String>(())
        })();
        match resultado {
            Ok(()) => {
                resumen.integro = true;
                indices.push((el.name, el.description));
            }
            Err(e) => salida.problemas.push(format!("{}: {e}", el.name)),
        }
        salida.elementos.push(resumen);
    }
    if !indices.is_empty() {
        indices.sort();
        let fijo = ORIGEN_INDICE.len()
            + TITULO.len()
            + indices.iter().map(|(n, _)| n.len() + 5).sum::<usize>();
        let cuota = (MAX_BLOQUE_CONTEXTO - fijo) / indices.len();
        let texto = indices
            .into_iter()
            .map(|(nombre, descripcion)| {
                let limpia = crate::secretos::redactar(&descripcion);
                let limpia = limpia.split_whitespace().collect::<Vec<_>>().join(" ");
                format!("- {nombre}: {}\n", recortar(&limpia, cuota))
            })
            .collect::<String>();
        salida.bloque = Some(BloqueContexto {
            origen: ORIGEN_INDICE.into(),
            titulo: TITULO.into(),
            texto,
        });
    }
    Ok(salida)
}

#[cfg(test)]
mod pruebas_skill_generada {
    use super::*;

    #[test]
    fn guarda_skill_generada_y_la_entrega_con_origen_quimera() {
        let dir = std::env::temp_dir().join(format!("quimera-skill-gen-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let md = "---\nname: crm-clientes\ndescription: Reglas para CRM de clientes y reportes.\n---\n\n## Convenciones\nUsa tablas paginadas y permisos por rol.\n";
        let res = guardar_generada(
            &dir,
            json!({ "proyectoId": "proy-crm", "contenido": md }),
        )
        .unwrap();
        assert_eq!(res["name"], "crm-clientes");
        assert_eq!(res["origen"], super::super::skill_generada::ORIGEN_SKILL_GENERADA);

        let ent = entrega(&dir, "proy-crm").unwrap();
        assert!(ent.problemas.is_empty(), "{:?}", ent.problemas);
        assert_eq!(ent.elementos.len(), 1);
        assert!(ent.elementos[0].integro);
        assert!(ent
            .archivos
            .iter()
            .any(|a| a.ruta == "biblioteca/skills/crm-clientes/SKILL.md"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
