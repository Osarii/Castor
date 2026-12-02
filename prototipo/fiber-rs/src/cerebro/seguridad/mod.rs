//! A6: análisis optativo; la red pertenece al adaptador nativo, nunca al motor.
use crate::contratos::{Hallazgo, Nivel, Tarea};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::Path, time::Instant};
mod lectura;
mod paquetes;
mod bloqueos;
mod almacen;
#[cfg(test)] mod tests;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Paquete { pub ecosistema: String, pub nombre: String, pub version: String }
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Respuesta { pub paquete: Paquete, pub vulnerable: bool, pub consultado: u64 }
#[derive(Serialize)]
pub struct Informe { pub base: String, pub paquetes: Vec<Paquete>, pub hallazgos: Vec<Hallazgo> }
pub(super) fn hallazgo(nivel: Nivel, mensaje: &str, archivo: Option<&str>, linea: Option<u32>) -> Hallazgo {
    // No incluir nunca el contenido de la línea ni nombres extraídos del código.
    Hallazgo { origen: "cerebro.seguridad".into(), nivel, mensaje: mensaje.into(),
        archivo: archivo.filter(|p| seguro(p)).map(str::to_owned), linea }
}
fn seguro(s: &str) -> bool {
    !crate::secretos::contiene(s) && crate::proveedor_real::diagnostico_sin_secretos(s, usize::MAX) == s
        && !s.lines().any(credencial_literal)
}
fn credencial_literal(s: &str) -> bool {
    if s.as_bytes().windows(20).any(|b| (b.starts_with(b"AKIA") || b.starts_with(b"ASIA")) && b[4..].iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())) { return true; }
    let Some((clave, valor)) = s.split_once(['=', ':']) else { return false; };
    let clave = clave.trim().trim_matches(['"','\'']).split_whitespace().last().unwrap_or("").to_ascii_lowercase();
    if !["password", "passwd", "secret", "token", "api_key", "apikey", "access_token", "client_secret"].contains(&clave.as_str()) { return false; }
    let valor = valor.trim();
    let Some(q) = valor.chars().next().filter(|c| *c == '"' || *c == '\'') else {
        return valor.len() >= 8 && valor.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-/+=".contains(&b));
    };
    let literal = valor[1..].split(q).next().unwrap_or("");
    literal.len() >= 8 && !literal.contains(['$', '{', '<'])
}
pub fn habilitado(data: &Path, repo: &Path) -> Result<bool, String> {
    Ok(almacen::leer(data, repo)?.activo)
}
pub fn comprobar(data: &Path, t: &Tarea) -> Vec<Hallazgo> {
    let comprobar = || {
        if !habilitado(data, &t.repo)? { return Ok(vec![]); }
        Ok::<_, String>(analizar(data, t)?.hallazgos)
    };
    comprobar().unwrap_or_else(|_| vec![hallazgo(Nivel::Revisar, "No se pudo completar la comprobación de secretos y dependencias.", None, None)])
}
pub fn analizar(data: &Path, t: &Tarea) -> Result<Informe, String> {
    if !crate::safe_git::es_sha_git(&t.base_commit) { return Err("Base de seguridad inválida".into()); }
    let cambios = lectura::cambios(t, Instant::now())?;
    let mut informe = Informe { base: t.base_commit.clone(), paquetes: vec![], hallazgos: vec![] };
    for c in cambios {
        let agregado = c.agregadas.iter().map(|(_,s)| s.as_str()).collect::<Vec<_>>().join("\n");
        if !seguro(&agregado) { for (linea, texto) in &c.agregadas {
            if !seguro(texto) {
                informe.hallazgos.push(hallazgo(Nivel::Rompe, "Posible secreto en una línea agregada. Retíralo y vuelve a comprobar; su valor no se muestra.", Some(&c.ruta), Some(*linea)));
                break; // Una ubicación por archivo basta para bloquear sin multiplicar datos sensibles.
            }
        } }
        if paquetes::manifiesto(&c.ruta) {
            let (antes, parcial_antes) = paquetes::extraer(&c.ruta, &c.antes);
            let (despues, parcial) = paquetes::extraer(&c.ruta, &c.despues);
            if parcial || parcial_antes { informe.hallazgos.push(hallazgo(Nivel::Revisar, "Manifiesto o archivo de bloqueo con formato o versiones no resolubles: revisa sus dependencias manualmente.", Some(&c.ruta), None)); }
            for p in despues.into_iter().filter(|p| !antes.contains(p)) {
                if !seguro(&p.nombre) || !seguro(&p.version) {
                    informe.hallazgos.push(hallazgo(Nivel::Rompe, "Posible secreto en los datos de una dependencia; no se enviaron a OSV.", Some(&c.ruta), None));
                    continue;
                }
                if paquetes::parecido(&p) { informe.hallazgos.push(hallazgo(Nivel::Rompe, "Nombre parecido a un paquete popular: comprueba que no sea una suplantación.", Some(&c.ruta), None)); }
                if !informe.paquetes.contains(&p) { informe.paquetes.push(p); }
            }
        }
    }
    if informe.paquetes.len() > 100 { return Err("Más de 100 dependencias nuevas; reduce el cambio".into()); }
    let d = almacen::leer(data, &t.repo)?;
    for p in &informe.paquetes {
        let respuesta = d.respuestas.iter().find(|r| &r.paquete == p && r.consultado <= super::lecciones::ahora()
            && super::lecciones::ahora() - r.consultado < 86400);
        let (nivel, mensaje) = match respuesta {
            Some(r) if r.vulnerable => (Nivel::Rompe, "OSV informa vulnerabilidades para una dependencia nueva."),
            Some(_) => (Nivel::Bien, "OSV no informa vulnerabilidades para la versión consultada; no garantiza su seguridad."),
            None => (Nivel::Revisar, "Dependencia nueva sin respuesta OSV reciente. Consulta desde Cerebro; sin red o con error requiere revisión."),
        };
        informe.hallazgos.push(hallazgo(nivel, &format!("{} {} ({}): {mensaje}", p.nombre, p.version, p.ecosistema), None, None));
    }
    Ok(informe)
}
pub fn tarea_local(repo: &Path) -> Result<Tarea, String> {
    Ok(Tarea { repo: repo.into(), copia: repo.into(), base_commit: super::directorio::lectura::head(repo, Instant::now())?,
        tarea_id: String::new(), objetivo: String::new(), archivos: vec![] })
}
/// Solo el adaptador nativo proporciona resultados; no existe acción IPC para inyectarlos.
pub fn guardar_respuestas(data: &Path, repo: &Path, respuestas: Vec<Respuesta>) -> Result<(), String> {
    almacen::cambiar(data, repo, |d| { d.respuestas = respuestas; Ok(()) }).map(|_| ())
}
pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let repo = v["repo"].as_str().filter(|r| !r.is_empty() && r.len() <= 4096).ok_or("Falta el proyecto")?;
    let repo = Path::new(repo);
    match accion {
        "seguridad_estado" => Ok(json!({"activo":habilitado(data, repo)?})),
        "seguridad_activar" | "seguridad_desactivar" => {
            let d = almacen::cambiar(data, repo, |d| { d.activo = accion == "seguridad_activar"; Ok(()) })?;
            Ok(json!({"activo":d.activo}))
        }
        "seguridad_analizar" => serde_json::to_value(analizar(data, &tarea_local(repo)?)?).map_err(|_| "No se pudo preparar el informe".into()),
        _ => Err("Acción de seguridad desconocida".into()),
    }
}
