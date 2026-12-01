use super::super::directorio::lectura::{codigo, git};
use std::{fs, path::Path, time::Instant};

pub fn candidato(repo: &Path, inicio: Instant) -> Result<(Vec<(String, String)>, usize), String> {
    let rutas = git(repo, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"], 2 * 1024 * 1024, inicio)?;
    let rutas = std::str::from_utf8(&rutas).map_err(|_| "Impacto: rutas no UTF-8")?;
    let mut fuentes = vec![];
    let mut total = 0;
    let mut omitidos = 0;
    let rutas: std::collections::BTreeSet<_> = rutas.split_terminator('\0').filter(|p| codigo(p)).collect();
    for p in rutas {
        if inicio.elapsed() >= std::time::Duration::from_secs(8) { return Err("Impacto: se agotaron los 8 segundos".into()); }
        if p.len() > 512 || crate::secretos::redactar(p) != p { omitidos += 1; continue; }
        let ruta = crate::scope_audit::ruta_segura(repo, p)?;
        let meta = match fs::symlink_metadata(&ruta) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("Impacto: no se pudo leer archivo: {e}")),
        };
        if !meta.is_file() || meta.file_type().is_symlink() { return Err("Impacto: el candidato contiene un archivo no regular".into()); }
        if fuentes.len() >= 256 || meta.len() > 64 * 1024 || total + meta.len() > 4 * 1024 * 1024 {
            omitidos += 1; continue;
        }
        let bytes = super::super::almacen::leer_limitado(&ruta, 64 * 1024)?;
        total += bytes.len() as u64;
        let Ok(texto) = String::from_utf8(bytes) else { omitidos += 1; continue; };
        if texto.contains('\0') { omitidos += 1; continue; }
        fuentes.push((p.into(), texto));
    }
    Ok((fuentes, omitidos))
}
