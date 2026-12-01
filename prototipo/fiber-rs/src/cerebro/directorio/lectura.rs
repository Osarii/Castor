use super::*;
use std::process::Command;
const MAX_FUENTE: usize = 64 * 1024;
const MAX_FUENTES: usize = 4 * 1024 * 1024;
pub(crate) fn git(repo: &Path, args: &[&str], max: usize, inicio: Instant) -> Result<Vec<u8>, String> {
    git_entrada(repo, args, max, inicio, None)
}
fn git_entrada(repo: &Path, args: &[&str], max: usize, inicio: Instant, entrada: Option<Vec<u8>>) -> Result<Vec<u8>, String> {
    let restante = PLAZO.checked_sub(inicio.elapsed()).filter(|d| !d.is_zero()).ok_or("Directorio: se agotaron los 8 segundos")?;
    let mut cmd = Command::new("git");
    cmd.current_dir(repo).env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_NO_LAZY_FETCH", "1").env("GIT_ALLOW_PROTOCOL", "")
        .args(["--no-replace-objects", "-c", "core.fsmonitor=false", "-c", "core.hooksPath=/dev/null"])
        .args(args);
    let s = crate::proceso::ejecutar_con_entrada(&mut cmd, max, Some(restante), entrada).map_err(|e| format!("Directorio: Git no pudo completar la lectura: {e}"))?;
    if !s.status.success() || s.truncada { return Err("Directorio: Git falló o superó el límite de lectura".into()); }
    Ok(s.stdout)
}
pub(crate) fn head(repo: &Path, inicio: Instant) -> Result<String, String> {
    let sha = String::from_utf8(git(repo, &["rev-parse", "HEAD"], 128, inicio)?).map_err(|_| "Commit inválido")?.trim().to_owned();
    if !crate::safe_git::es_sha_git(&sha) { return Err("Commit inválido".into()); }
    Ok(sha)
}
pub(super) fn comun(repo: &Path) -> Result<PathBuf, String> {
    let bytes = git(repo, &["rev-parse", "--path-format=absolute", "--git-common-dir"], 8192, Instant::now())?;
    let p = std::str::from_utf8(&bytes).map_err(|_| "Ruta Git inválida")?;
    fs::canonicalize(p.trim()).map_err(|_| "No se pudo identificar el proyecto".into())
}
pub(crate) fn codigo(p: &str) -> bool {
    [".ts", ".tsx", ".svelte", ".rs", ".py"].iter().any(|e| p.ends_with(e))
        && !p.split('/').any(|c| ["node_modules", "target", "dist", ".git", ".quimera", ".svelte-kit", "vendor", "__pycache__"].contains(&c))
}
pub(super) fn calcular(repo: &Path, commit: &str, inicio: Instant) -> Result<Indice, String> {
    let (fuentes, omitidos) = fuentes(repo, commit, inicio)?;
    Ok(indexar(commit, &fuentes, omitidos, inicio))
}
pub(crate) fn fuentes(repo: &Path, commit: &str, inicio: Instant) -> Result<(Vec<(String, String)>, usize), String> {
    if !crate::safe_git::es_sha_git(commit) { return Err("Commit inválido".into()); }
    let arbol = git(repo, &["ls-tree", "-r", "-l", "-z", commit], 2 * 1024 * 1024, inicio)?;
    let arbol = std::str::from_utf8(&arbol).map_err(|_| "El árbol contiene rutas que no son UTF-8")?;
    let mut elegidos = Vec::new();
    let mut omitidos = 0;
    let mut total = 0;
    for registro in arbol.split_terminator('\0') {
        let Some((meta, p)) = registro.split_once('\t') else { return Err("Árbol Git inválido".into()); };
        if !codigo(p) { continue; }
        let campos: Vec<_> = meta.split_whitespace().collect();
        if campos.len() != 4 { return Err("Metadatos Git inválidos".into()); }
        let tamano = campos[3].parse::<usize>().unwrap_or(usize::MAX);
        if !matches!(campos[0], "100644" | "100755") || campos[1] != "blob"
            || !crate::safe_git::es_sha_git(campos[2]) || !crate::scope_audit::ruta_relativa_valida(p)
            || p.len() > 512 || crate::secretos::redactar(p) != p || elegidos.len() >= MAX_ARCHIVOS
            || tamano > MAX_FUENTE || total + tamano > MAX_FUENTES || inicio.elapsed() >= PLAZO {
            omitidos += 1; continue;
        }
        total += tamano;
        elegidos.push((p, campos[2], tamano));
    }
    let entrada = elegidos.iter().map(|(_, oid, _)| format!("{oid}\n")).collect::<String>();
    let bytes = git_entrada(repo, &["cat-file", "--batch"], MAX_FUENTES + MAX_ARCHIVOS * 128, inicio, Some(entrada.into_bytes()))?;
    let mut resto = bytes.as_slice();
    let mut fuentes = vec![];
    for (p, oid, tamano) in elegidos {
        let fin = resto.iter().position(|b| *b == b'\n').ok_or("Respuesta Git incompleta")?;
        let cabecera = std::str::from_utf8(&resto[..fin]).map_err(|_| "Cabecera Git inválida")?;
        if cabecera != format!("{oid} blob {tamano}") { return Err("Git devolvió un objeto inesperado".into()); }
        resto = &resto[fin + 1..];
        if resto.len() <= tamano || resto[tamano] != b'\n' { return Err("Objeto Git incompleto".into()); }
        let texto = std::str::from_utf8(&resto[..tamano]);
        resto = &resto[tamano + 1..];
        let Ok(texto) = texto else { omitidos += 1; continue; };
        if texto.contains('\0') { omitidos += 1; continue; }
        fuentes.push((p.to_owned(), texto.to_owned()));
    }
    fuentes.sort_by(|a, b| a.0.cmp(&b.0));
    Ok((fuentes, omitidos))
}
pub(crate) fn indexar(commit: &str, fuentes: &[(String, String)], omitidos: usize, inicio: Instant) -> Indice {
    let archivos: Vec<_> = fuentes.iter().map(|(p, _)| p.clone()).collect();
    let mut relaciones = Vec::new();
    let mut sin_resolver = 0;
    let mut parcial = omitidos > 0;
    let mut peso = archivos.iter().map(|p| p.len() * 2 + 8).sum::<usize>() + 512;
    for (p, texto) in fuentes {
        if inicio.elapsed() >= PLAZO { parcial = true; break; }
        let (enlaces, faltantes, limitado) = relaciones::extraer(p, texto, &archivos);
        parcial |= limitado;
        sin_resolver += faltantes;
        for (hacia, tipo) in enlaces {
            peso += (p.len() + hacia.len()) * 2 + 128;
            if relaciones.len() == MAX_RELACIONES || peso > MAX_INDICE { parcial = true; break; }
            relaciones.push(Relacion { desde: p.clone(), hacia, tipo });
        }
    }
    relaciones.sort_by(|a, b| (&a.desde, &a.hacia, &a.tipo).cmp(&(&b.desde, &b.hacia, &b.tipo)));
    relaciones.dedup_by(|a, b| a.desde == b.desde && a.hacia == b.hacia && a.tipo == b.tipo);
    Indice { commit: commit.into(), archivos, relaciones, parcial, omitidos, sin_resolver }
}
