//! Comprobación local optativa del cambio real, sin red ni modelos.
use super::directorio;
use crate::contratos::{Hallazgo, Nivel, Tarea};
use serde::Serialize;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::Path, time::Instant};
mod lectura;
mod simbolos;
#[cfg(test)] mod tests;

const LIMITES: &[&str] = &[
    "Análisis léxico aproximado de TypeScript, Svelte, Rust y Python; no garantiza ausencia de usos ni compatibilidad.",
    "No resuelve despacho de métodos, macros, reflexión, imports calculados, aliases configurados, exportaciones por defecto con otro nombre, consumidores externos ni otros lenguajes.",
    "Las referencias se atribuyen por nombre y relación local de A4; homónimos, reexportaciones y usos indirectos pueden requerir revisión. No comprueba tipos inferidos complejos ni compatibilidad de clases.",
];

#[derive(Serialize)]
pub struct Cambio {
    archivo: String, simbolo: Option<String>, tipo: &'static str,
    usuarios: Vec<String>, nivel: Nivel,
}
#[derive(Serialize)]
pub struct Informe {
    base: String, archivos_antes: usize, archivos_despues: usize,
    referencias_sin_resolver: usize,
    cambios: Vec<Cambio>, hallazgos: Vec<Hallazgo>, limitaciones: Vec<String>,
}
fn hallazgo(nivel: Nivel, mensaje: String, archivo: Option<String>, linea: Option<u32>) -> Hallazgo {
    Hallazgo { origen: "cerebro.impacto".into(), nivel, mensaje: crate::secretos::redactar(&mensaje),
        archivo: archivo.map(|p| crate::secretos::redactar(&p)), linea }
}
pub fn habilitado(data: &Path, repo: &Path) -> Result<bool, String> { directorio::activo(data, repo) }
pub fn comprobar(data: &Path, t: &Tarea) -> Vec<Hallazgo> {
    let ejecutar = || {
        if !habilitado(data, &t.repo)? { return Ok(vec![]); }
        Ok::<_, String>(analizar(t)?.hallazgos)
    };
    ejecutar().unwrap_or_else(|e| vec![hallazgo(Nivel::Revisar, format!("No se pudo comprobar el impacto: {e}"), None, None)])
}
pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let repo = v["repo"].as_str().filter(|s| !s.is_empty() && s.len() <= 4096).ok_or("Falta el proyecto")?;
    if accion == "impacto_analizar" {
        let inicio = Instant::now();
        let base = match v.get("base_commit") {
            None | Some(Value::Null) => directorio::lectura::head(Path::new(repo), inicio)?,
            Some(Value::String(s)) if crate::safe_git::es_sha_git(s) => s.clone(),
            _ => return Err("Impacto: base_commit debe ser un SHA Git completo".into()),
        };
        let t = Tarea { repo: repo.into(), copia: repo.into(), base_commit: base, tarea_id: String::new(),
            objetivo: String::new(), archivos: vec![] };
        return serde_json::to_value(analizar(&t)?).map_err(|e| e.to_string());
    }
    let a = match accion {
        "impacto_estado" => "directorio_estado",
        "impacto_activar" => "directorio_impacto_activar",
        "impacto_desactivar" => "directorio_impacto_desactivar",
        _ => return Err("Acción de impacto desconocida".into()),
    };
    let d = directorio::comando(data, a, json!({"repo":repo}))?;
    Ok(json!({"activo":d["activo"] == true && d["impacto"] == true,"directorio_activo":d["activo"]}))
}

fn analizar(t: &Tarea) -> Result<Informe, String> {
    let inicio = Instant::now();
    let (antes, omitidos) = directorio::lectura::fuentes(&t.repo, &t.base_commit, inicio)?;
    let (despues, omitidos_despues) = lectura::candidato(&t.copia, inicio)?;
    let mut universo: Vec<_> = antes.iter().map(|(p, _)| p.clone()).collect();
    universo.extend(despues.iter().map(|(p, _)| p.clone())); universo.sort(); universo.dedup();
    let mut parcial = omitidos > 0 || omitidos_despues > 0;
    let mut sin_resolver = 0;
    let mut cantidad_relaciones = 0;
    let mut actuales = BTreeMap::new();
    let mut referencias: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut cantidad = 0;
    for (p, s) in &despues {
        let f = simbolos::analizar(p, s);
        cantidad += f.simbolos.len();
        if cantidad > 8192 { return Err("Impacto: más de 8192 símbolos; reduce el proyecto analizado".into()); }
        parcial |= f.parcial;
        // Resolver contra la unión permite ver imports a archivos recién borrados.
        let (relaciones, faltantes, limitado) = directorio::relaciones::extraer(p, s, &universo);
        sin_resolver += faltantes;
        parcial |= limitado;
        for (destino, _) in relaciones {
            if cantidad_relaciones >= 2048 { parcial = true; break; }
            cantidad_relaciones += 1;
            referencias.entry(destino).or_default().insert(p.clone());
        }
        actuales.insert(p.clone(), f);
    }
    let mut informe = Informe { base: t.base_commit.clone(), archivos_antes: antes.len(), archivos_despues: despues.len(),
        referencias_sin_resolver: sin_resolver,
        cambios: vec![], hallazgos: vec![], limitaciones: LIMITES.iter().map(|s| (*s).into()).collect() };
    for (p, s) in &antes {
        if inicio.elapsed() >= std::time::Duration::from_secs(8) { return Err("Impacto: se agotaron los 8 segundos".into()); }
        if informe.cambios.len() >= 256 { parcial = true; break; }
        let Some(actual) = actuales.get(p) else {
            // Un archivo omitido por límite no es evidencia de borrado.
            let ruta = crate::scope_audit::ruta_segura(&t.copia, p)?;
            if ruta.try_exists().map_err(|e| e.to_string())? { parcial = true; continue; }
            let usuarios = referencias.get(p).cloned().unwrap_or_default().into_iter().collect();
            agregar(&mut informe, p, None, "archivo_borrado", usuarios, None);
            continue;
        };
        let viejo = simbolos::analizar(p, s);
        parcial |= viejo.parcial;
        for (nombre, simbolo) in viejo.simbolos {
            if informe.cambios.len() >= 256 { parcial = true; break; }
            let tipo = match actual.simbolos.get(&nombre) {
                None => "simbolo_borrado",
                Some(nuevo) if nuevo.firma != simbolo.firma => "firma_modificada",
                _ => continue,
            };
            let mut usuarios: Vec<_> = referencias.get(p).into_iter().flatten()
                .filter(|u| actuales.get(*u).is_some_and(|f| f.nombres.contains_key(&nombre))).cloned().collect();
            let declaraciones = usize::from(actual.simbolos.contains_key(&nombre));
            if actual.nombres.get(&nombre).copied().unwrap_or(0) > declaraciones { usuarios.push(p.clone()); }
            agregar(&mut informe, p, Some(nombre), tipo, usuarios, Some(simbolo.linea));
        }
    }
    if parcial || sin_resolver > 0 {
        informe.hallazgos.push(hallazgo(Nivel::Revisar, "Impacto parcial: hay archivos, firmas o relaciones omitidos por límites o ambigüedad; revisa los usos no resueltos, incluidas las dependencias externas que el análisis local no puede distinguir.".into(), None, None));
    }
    Ok(informe)
}
fn agregar(i: &mut Informe, p: &str, nombre: Option<String>, tipo: &'static str, mut usuarios: Vec<String>, linea: Option<u32>) {
    usuarios.sort(); usuarios.dedup();
    let nivel = if tipo == "firma_modificada" { Nivel::Revisar } else if usuarios.is_empty() { Nivel::Bien } else { Nivel::Rompe };
    let total = usuarios.len(); usuarios.truncate(16);
    let accion = match tipo { "firma_modificada" => "Cambió la firma o estructura", _ => "Se borró" };
    let mensaje = format!("{accion}: {} en {p}. {}", nombre.as_deref().unwrap_or("archivo"),
        if total == 0 { "Sin usos locales identificados; esto no demuestra ausencia de usos.".into() }
        else { format!("Usado por: {} ({} archivos en total).", usuarios.join(", "), total) });
    i.hallazgos.push(hallazgo(nivel, mensaje, Some(p.into()), linea));
    i.cambios.push(Cambio { archivo: crate::secretos::redactar(p), simbolo: nombre.map(|n| crate::secretos::redactar(&n)),
        tipo, usuarios: usuarios.into_iter().map(|p| crate::secretos::redactar(&p)).collect(), nivel });
}
