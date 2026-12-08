//! Descubrimiento de skills de escritorio. Todas las aperturas son de solo lectura.
use super::{
    aportes::sanear_frontmatter_restringido,
    cache::sha256_hex,
    esquema::TipoElemento,
    instalacion::{
        calcular_sha256_conjunto, validar_contenido_texto, validar_ruta_instalacion,
        MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO, MAX_BYTES_ELEMENTO,
    },
};
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

const MAX_ENTRADAS_RAIZ: usize = 512;
const MAX_ENTRADAS_SKILL: usize = 128;
const MAX_PROFUNDIDAD: usize = 6;
const MAX_BYTES_ESCANEO: usize = 32 * 1024 * 1024;
pub(super) const MAX_NOMBRE: usize = 64;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct SkillLocal {
    pub name: String,
    pub description: String,
    pub origenes: Vec<String>,
    pub bytes_totales: usize,
    pub sha256_total: String,
    pub conflicto: bool,
    #[serde(skip)]
    pub archivos: BTreeMap<String, String>,
    #[serde(skip)]
    pub copias: Vec<CopiaDetectada>,
}

#[derive(Debug)]
pub(super) struct CopiaDetectada {
    pub tipo: TipoElemento,
    pub nombre: String,
    pub relativa: String,
    pub ruta: PathBuf,
    pub origen: String,
    pub hashes: BTreeMap<String, String>,
}

impl CopiaDetectada {
    pub fn clave(&self) -> String {
        let datos = (&self.ruta, &self.hashes, self.tipo);
        sha256_hex(&serde_json::to_vec(&datos).expect("la ruta detectada es UTF-8"))
    }
}

#[derive(Default)]
pub(super) struct Escaneo {
    pub skills: BTreeMap<String, SkillLocal>,
    pub problemas: Vec<String>,
}

struct Raiz {
    etiqueta: String,
    ruta: PathBuf,
}

fn raices(home: Option<&Path>, repo: Option<&Path>, tipo: TipoElemento, problemas: &mut Vec<String>) -> Vec<Raiz> {
    let mut raices = Vec::new();
    let mut enlaces = Vec::new();
    for (base, carpeta, etiqueta) in [
        (repo, ".claude", "Proyecto · .claude/skills"),
        (repo, ".agents", "Proyecto · .agents/skills"),
        (home, ".claude", "Claude · ~/.claude/skills"),
        (home, ".codex", "Codex · ~/.codex/skills"),
        (home, ".agents", "Compartidas · ~/.agents/skills"),
        (home, ".gemini", "Gemini · ~/.gemini/skills"),
    ] {
        let Some(base) = base else { continue };
        let etiqueta = etiqueta.replace("/skills", &format!("/{}", tipo.clave()));
        let candidata = base.join(carpeta).join(tipo.clave());
        match candidata.canonicalize() {
            Ok(ruta) if ruta.is_dir() => {
                if base
                    .canonicalize()
                    .is_ok_and(|base| ruta == base.join(carpeta).join(tipo.clave()))
                {
                    raices.push(Raiz { etiqueta, ruta });
                } else {
                    enlaces.push(Raiz { etiqueta, ruta });
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if fs::symlink_metadata(&candidata).is_ok() {
                    problemas.push(format!("{etiqueta}: raíz sin destino."));
                }
            }
            _ => problemas.push(format!("{etiqueta}: raíz ilegible o inválida.")),
        }
    }
    for enlace in enlaces {
        if raices.iter().any(|r| enlace.ruta.starts_with(&r.ruta)) {
            raices.push(enlace);
        } else {
            problemas.push(format!(
                "{}: enlace fuera de las raíces permitidas.",
                enlace.etiqueta
            ));
        }
    }
    raices
}

fn resolver(ruta: &Path, raices: &[Raiz]) -> Result<PathBuf, String> {
    let destino = ruta
        .canonicalize()
        .map_err(|_| "ruta ilegible o enlace sin destino")?;
    if !raices.iter().any(|r| destino.starts_with(&r.ruta)) {
        return Err("enlace fuera de las raíces permitidas".into());
    }
    Ok(destino)
}

// Abrir cada componente sin seguir enlaces evita que un cambio entre la
// resolución y la apertura redirija la lectura fuera de la raíz.
#[cfg(unix)]
fn abrir_regular(ruta: &Path) -> std::io::Result<File> {
    use std::os::{
        fd::{AsRawFd, FromRawFd},
        unix::ffi::OsStrExt,
    };
    let mut actual = File::open("/")?;
    let mut partes = ruta.iter().skip(1).peekable();
    while let Some(parte) = partes.next() {
        let nombre = std::ffi::CString::new(parte.as_bytes())?;
        let mut flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_NONBLOCK;
        if partes.peek().is_some() {
            flags |= libc::O_DIRECTORY;
        }
        // SAFETY: el descriptor padre y la cadena C están vivos durante openat.
        let fd = unsafe { libc::openat(actual.as_raw_fd(), nombre.as_ptr(), flags) };
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        // SAFETY: openat devolvió un descriptor nuevo, propiedad de este File.
        actual = unsafe { File::from_raw_fd(fd) };
    }
    Ok(actual)
}

#[cfg(not(unix))]
fn abrir_regular(ruta: &Path) -> std::io::Result<File> {
    if ruta.canonicalize()? != ruta {
        return Err(std::io::Error::other("ruta modificada durante el escaneo"));
    }
    File::open(ruta)
}

fn entradas(ruta: &Path, restantes: &mut usize) -> Result<Vec<PathBuf>, String> {
    let mut rutas = Vec::new();
    for entrada in fs::read_dir(ruta).map_err(|_| "directorio ilegible")? {
        if *restantes == 0 {
            return Err("límite de entradas alcanzado".into());
        }
        *restantes -= 1;
        rutas.push(entrada.map_err(|_| "entrada ilegible")?.path());
    }
    rutas.sort();
    Ok(rutas)
}

pub(super) fn leer_texto(ruta: &Path, relativa: &str, presupuesto: &mut usize) -> Result<String, String> {
    let meta = fs::symlink_metadata(ruta).map_err(|_| "archivo ilegible")?;
    if !meta.is_file() {
        return Err("se requiere un archivo regular".into());
    }
    if meta.len() > MAX_BYTES_ARCHIVO as u64 {
        return Err("archivo demasiado grande".into());
    }
    let f = abrir_regular(ruta).map_err(|_| "archivo ilegible")?;
    let meta = f.metadata().map_err(|_| "archivo ilegible")?;
    if !meta.is_file() {
        return Err("se requiere un archivo regular".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.nlink() != 1 {
            return Err("no se permiten enlaces físicos".into());
        }
    }
    let limite = MAX_BYTES_ARCHIVO.min(*presupuesto);
    let mut bytes = Vec::new();
    f.take(limite as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "archivo ilegible")?;
    *presupuesto = presupuesto.saturating_sub(bytes.len());
    if bytes.len() > limite {
        return Err("límite de bytes alcanzado".into());
    }
    validar_contenido_texto(relativa, &bytes)
}

fn linea(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(super) fn nombre_valido(nombre: &str) -> bool {
    !nombre.is_empty()
        && nombre.len() <= MAX_NOMBRE
        && nombre
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
        && crate::scope_audit::ruta_relativa_valida(nombre)
        && !crate::secretos::contiene(nombre)
}

pub(super) fn recortar(texto: &str, bytes: usize) -> &str {
    let mut fin = texto.len().min(bytes);
    while !texto.is_char_boundary(fin) {
        fin -= 1;
    }
    &texto[..fin]
}

fn valor_cabecera(texto: &str) -> String {
    let texto = texto.trim();
    if texto.starts_with('"') {
        if let Ok(valor) = serde_json::from_str::<String>(texto) {
            return valor;
        }
    }
    texto.trim_matches(['\'', '"']).replace("''", "'")
}

pub(super) fn metadatos(texto: &str) -> Result<(String, String), String> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto).trim_start();
    let mut lineas = texto.split_inclusive('\n');
    let inicio = lineas
        .next()
        .filter(|l| l.trim() == "---")
        .ok_or("SKILL.md sin frontmatter válido")?;
    let mut fin = inicio.len();
    for linea in lineas {
        fin += linea.len();
        if matches!(linea.trim(), "---" | "...") {
            break;
        }
    }
    let limpio = sanear_frontmatter_restringido(&texto[..fin]);
    let mut lineas = limpio.archivo_completo.lines();
    if lineas.next() != Some("---") {
        return Err("SKILL.md sin frontmatter válido".into());
    }
    let mut nombre = String::new();
    let mut descripcion = String::new();
    let mut continuacion = false;
    let mut cerrado = false;
    for l in lineas {
        if l == "---" {
            cerrado = true;
            break;
        }
        if l.starts_with([' ', '\t']) {
            if continuacion && !l.trim().starts_with('#') {
                descripcion.push(' ');
                descripcion.push_str(l.trim());
            }
            continue;
        }
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        continuacion = false;
        if let Some((clave, valor)) = l.split_once(':') {
            match clave.trim() {
                "name" => nombre = valor_cabecera(valor),
                "description" => {
                    let valor = valor.trim();
                    descripcion = if valor.starts_with(['|', '>']) {
                        String::new()
                    } else {
                        valor_cabecera(valor)
                    };
                    continuacion = true;
                }
                _ => {}
            }
        }
    }
    if !cerrado || !nombre_valido(&nombre) {
        return Err("SKILL.md sin frontmatter cerrado o con nombre de skill inválido".into());
    }
    Ok((nombre, recortar(&linea(&descripcion), 320).to_string()))
}

pub(super) fn huella(archivos: &BTreeMap<String, String>) -> String {
    let hashes: Vec<_> = archivos
        .iter()
        .map(|(r, t)| (r.clone(), sha256_hex(t.as_bytes()), t.len()))
        .collect();
    calcular_sha256_conjunto("", &hashes)
}

struct Lectura<'a> {
    raices: &'a [Raiz],
    presupuesto: usize,
    escaneo: Escaneo,
}

impl Lectura<'_> {
    fn archivos(
        &mut self,
        carpeta: &Path,
        prefijo: &str,
        restantes: &mut usize,
        archivos: &mut BTreeMap<String, String>,
        bytes: &mut usize,
        profundidad: usize,
    ) -> Result<(), String> {
        if profundidad > MAX_PROFUNDIDAD {
            return Err("límite de profundidad de la skill alcanzado".into());
        }
        for entrada in entradas(carpeta, restantes)? {
            let nombre = entrada
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or("nombre de archivo inválido")?;
            if nombre.starts_with('.') {
                continue;
            }
            let relativa = format!("{prefijo}{nombre}");
            validar_ruta_instalacion(&relativa)?;
            if crate::secretos::contiene(&relativa) {
                return Err("ruta de archivo no permitida".into());
            }
            let ruta = resolver(&entrada, self.raices).map_err(|e| format!("{relativa}: {e}"))?;
            if ruta.is_dir() {
                self.archivos(
                    &ruta,
                    &format!("{relativa}/"),
                    restantes,
                    archivos,
                    bytes,
                    profundidad + 1,
                )?;
            } else {
                if archivos.len() >= MAX_ARCHIVOS_ELEMENTO {
                    return Err("límite de archivos de la skill alcanzado".into());
                }
                let texto = leer_texto(&ruta, &relativa, &mut self.presupuesto)?;
                *bytes += texto.len();
                if *bytes > MAX_BYTES_ELEMENTO {
                    return Err("tamaño total de la skill excedido".into());
                }
                archivos.insert(relativa, texto);
            }
        }
        Ok(())
    }

    fn skill(&mut self, carpeta: &Path, origen: &Raiz) -> Result<(), String> {
        let principal = resolver(&carpeta.join("SKILL.md"), self.raices)?;
        let texto = leer_texto(&principal, "SKILL.md", &mut self.presupuesto)?;
        let (name, description) = metadatos(&texto)?;
        let mut archivos = BTreeMap::new();
        let mut bytes = 0;
        let mut restantes = MAX_ENTRADAS_SKILL;
        self.archivos(carpeta, "", &mut restantes, &mut archivos, &mut bytes, 0)?;
        if archivos.get("SKILL.md") != Some(&texto) {
            return Err("SKILL.md cambió durante la lectura".into());
        }
        if archivos
            .keys()
            .map(|r| r.to_lowercase())
            .collect::<BTreeSet<_>>()
            .len()
            != archivos.len()
        {
            return Err("hay rutas que solo se distinguen por mayúsculas".into());
        }
        let sha256_total = huella(&archivos);
        let copia = (carpeta != origen.ruta && carpeta.starts_with(&origen.ruta) && carpeta.to_str().is_some()).then(|| CopiaDetectada {
            tipo: TipoElemento::Skills,
            nombre: name.clone(),
            relativa: carpeta.strip_prefix(&origen.ruta).unwrap_or(carpeta).to_string_lossy().replace('\\', "/"),
            ruta: carpeta.to_owned(),
            origen: origen.etiqueta.clone(),
            hashes: archivos.iter().map(|(ruta, texto)| (ruta.clone(), sha256_hex(texto.as_bytes()))).collect(),
        });
        let clave = name.to_ascii_lowercase();
        if let Some(previa) = self.escaneo.skills.get_mut(&clave) {
            previa.conflicto |= previa.sha256_total != sha256_total;
            if !previa.origenes.contains(&origen.etiqueta) {
                previa.origenes.push(origen.etiqueta.clone());
            }
            if let Some(copia) = copia.filter(|c| !previa.copias.iter().any(|p| p.ruta == c.ruta)) {
                previa.copias.push(copia);
            }
        } else {
            self.escaneo.skills.insert(
                clave,
                SkillLocal {
                    name,
                    description,
                    origenes: vec![origen.etiqueta.clone()],
                    bytes_totales: bytes,
                    sha256_total,
                    conflicto: false,
                    archivos,
                    copias: copia.into_iter().collect(),
                },
            );
        }
        Ok(())
    }

    fn buscar(
        &mut self,
        ruta: &Path,
        origen: &Raiz,
        restantes: &mut usize,
        visitadas: &mut BTreeSet<PathBuf>,
        profundidad: usize,
    ) -> Result<(), String> {
        let ruta = resolver(ruta, self.raices)?;
        if !ruta.is_dir() || !visitadas.insert(ruta.clone()) {
            return Ok(());
        }
        match fs::symlink_metadata(ruta.join("SKILL.md")) {
            Ok(_) => return self.skill(&ruta, origen),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("SKILL.md ilegible".into()),
        }
        if profundidad >= MAX_PROFUNDIDAD {
            return Err("límite de profundidad de búsqueda alcanzado".into());
        }
        for hija in entradas(&ruta, restantes)? {
            if self.presupuesto == 0 {
                return Err("límite del escaneo alcanzado".into());
            }
            let etiqueta = hija.file_name().unwrap_or_default().to_string_lossy();
            if etiqueta.starts_with('.') && etiqueta != ".system" {
                continue;
            }
            if let Err(e) = self.buscar(&hija, origen, restantes, visitadas, profundidad + 1) {
                self.escaneo
                    .problemas
                    .push(format!("{} · {}: {e}", origen.etiqueta, linea(&etiqueta)));
            }
        }
        Ok(())
    }
}

pub(super) fn escanear(home: Option<&Path>, repo: Option<&Path>) -> Escaneo {
    let mut escaneo = Escaneo::default();
    let raices = raices(home, repo, TipoElemento::Skills, &mut escaneo.problemas);
    let mut lectura = Lectura {
        raices: &raices,
        presupuesto: MAX_BYTES_ESCANEO,
        escaneo,
    };
    for raiz in &raices {
        let mut restantes = MAX_ENTRADAS_RAIZ;
        if let Err(e) = lectura.buscar(
            &raiz.ruta,
            raiz,
            &mut restantes,
            &mut BTreeSet::new(),
            0,
        ) {
            lectura
                .escaneo
                .problemas
                .push(format!("{}: {e}", raiz.etiqueta));
        }
    }
    for problema in &mut lectura.escaneo.problemas {
        *problema = crate::secretos::redactar(problema);
    }
    lectura.escaneo
}

pub(super) fn detectar_texto(home: Option<&Path>, repo: Option<&Path>) -> Vec<CopiaDetectada> {
    let mut copias = Vec::new();
    let mut presupuesto = MAX_BYTES_ESCANEO;
    for tipo in [TipoElemento::Agents, TipoElemento::Commands] {
        let raices = raices(home, repo, tipo, &mut Vec::new());
        let mut vistas = BTreeSet::new();
        for raiz in &raices {
            let mut pendientes = vec![(raiz.ruta.clone(), 0)];
            let mut restantes = MAX_ENTRADAS_RAIZ;
            while let Some((carpeta, profundidad)) = pendientes.pop() {
                let Ok(hijas) = entradas(&carpeta, &mut restantes) else { break };
                for hija in hijas {
                    let Some(nombre) = hija.file_name().and_then(|n| n.to_str()) else { continue };
                    if nombre.starts_with('.') { continue }
                    let Ok(meta) = fs::symlink_metadata(&hija) else { continue };
                    if meta.is_dir() && profundidad < MAX_PROFUNDIDAD {
                        pendientes.push((hija, profundidad + 1));
                    } else if meta.is_file() && [".md", ".toml"].iter().any(|ext| nombre.ends_with(ext)) && vistas.insert(hija.clone()) {
                        let Ok(ruta) = hija.strip_prefix(&raiz.ruta) else { continue };
                        if hija.to_str().is_none() { continue }
                        let Some(relativa) = ruta.to_str().map(|r| r.replace('\\', "/")) else { continue };
                        if validar_ruta_instalacion(&relativa).is_err() { continue }
                        let Ok(texto) = leer_texto(&hija, &relativa, &mut presupuesto) else { continue };
                        let titulo = metadatos(&texto).map_or_else(|_| nombre.rsplit_once('.').map_or(nombre, |(base, _)| base).into(), |(titulo, _)| titulo);
                        copias.push(CopiaDetectada {
                            tipo,
                            nombre: titulo,
                            relativa,
                            hashes: BTreeMap::from([(nombre.into(), sha256_hex(texto.as_bytes()))]),
                            ruta: hija,
                            origen: raiz.etiqueta.clone(),
                        });
                    }
                }
            }
        }
    }
    copias
}
