use super::*;
use std::collections::BTreeSet;
use super::super::directorio::lectura::git;
pub struct Cambio { pub ruta: String, pub antes: String, pub despues: String, pub agregadas: Vec<(u32, String)> }
fn rutas(bytes: &[u8]) -> Result<BTreeSet<String>, String> {
    let texto = std::str::from_utf8(bytes).map_err(|_| "Rutas no UTF-8 en seguridad")?;
    Ok(texto.split_terminator('\0').map(str::to_owned).collect())
}
pub fn cambios(t: &Tarea, inicio: Instant) -> Result<Vec<Cambio>, String> {
    let mut paths = rutas(&git(&t.copia, &["diff", "--no-ext-diff", "--no-textconv", "--name-only", "-z", &t.base_commit, "--"], 256 * 1024, inicio)?)?;
    let nuevos = rutas(&git(&t.copia, &["ls-files", "--others", "--exclude-standard", "-z"], 256 * 1024, inicio)?)?;
    paths.extend(nuevos.iter().cloned());
    if paths.len() > 256 { return Err("Más de 256 archivos cambiados; seguridad incompleta".into()); }
    let mut salida = vec![];
    let mut total = 0;
    for p in paths {
        if p.split('/').any(|s| [".git", ".quimera"].contains(&s)) { continue; }
        let ruta = crate::scope_audit::ruta_segura(&t.copia, &p)?;
        let despues = match std::fs::symlink_metadata(&ruta) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(_) => return Err("No se pudo leer un cambio".into()),
            Ok(m) if !m.is_file() || m.file_type().is_symlink() => return Err("Seguridad requiere archivos regulares, sin enlaces".into()),
            Ok(_) => {
                let b = super::super::almacen::leer_limitado(&ruta, 256 * 1024)?;
                total += b.len();
                if total > 4 * 1024 * 1024 { return Err("Los cambios superan 4 MiB".into()); }
                String::from_utf8(b).map_err(|_| "Cambio binario: revisión manual necesaria")?
            }
        };
        if despues.contains('\0') { return Err("Cambio binario: revisión manual necesaria".into()); }
        let (antes, agregadas) = if nuevos.contains(&p) {
            (String::new(), despues.lines().enumerate().map(|(n,s)| ((n+1) as u32,s.into())).collect())
        } else {
            let patch = git(&t.copia, &["diff", "--text", "--no-ext-diff", "--no-textconv", "--no-renames", "--unified=0", &t.base_commit, "--", &p], 1024 * 1024, inicio)?;
            let patch = std::str::from_utf8(&patch).map_err(|_| "Parche no UTF-8")?;
            let mut agregadas = vec![];
            let mut linea = None;
            for s in patch.lines() {
                if s.starts_with("@@ ") {
                    linea = s.split_whitespace().nth(2).and_then(|s| s.strip_prefix('+')).and_then(|s| s.split(',').next()).and_then(|s| s.parse::<u32>().ok());
                    if linea.is_none() { return Err("Parche inválido".into()); }
                } else if let Some(n) = linea.as_mut() {
                    if let Some(s) = s.strip_prefix('+') { agregadas.push((*n, s.into())); *n += 1; }
                    else if s.starts_with(' ') { *n += 1; }
                }
            }
            let antes = if paquetes::manifiesto(&p) {
                // Un archivo recién agregado al índice no tiene blob en la base.
                let existe = git(&t.copia, &["ls-tree", "-z", &t.base_commit, "--", &p], 8192, inicio)?;
                if existe.is_empty() { String::new() } else {
                    String::from_utf8(git(&t.copia, &["show", &format!("{}:{p}", t.base_commit)], 256 * 1024, inicio)?).map_err(|_| "Manifiesto no UTF-8")?
                }
            } else { String::new() };
            (antes, agregadas)
        };
        salida.push(Cambio { ruta: p, antes, despues, agregadas });
    }
    Ok(salida)
}
