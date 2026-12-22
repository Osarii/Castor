//! Ediciones directas: un texto o un estilo elegido en la página, escrito en su archivo fuente.
//! Solo escribe cuando hay un único lugar posible; en la duda no toca nada.
use crate::{
    history::{Operation, read_text, write},
    inspection::Element,
    source::{explore, project_root},
    store::Store,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use serde::Deserialize;
use std::{collections::BTreeMap, ops::Range, path::Path};

const ESTILOS: [&str; 22] = [
    "color", "background-color", "font-family", "font-size", "font-weight", "line-height",
    "padding", "margin", "gap", "width", "max-width", "height", "border", "border-radius",
    "box-shadow", "display", "flex-direction", "justify-content", "align-items",
    "grid-template-columns", "text-align", "opacity",
];

#[derive(Debug, Default, Deserialize)]
pub struct Cambio {
    /// Texto nuevo; el anterior sale del elemento inspeccionado.
    #[serde(default)]
    pub texto: Option<String>,
    #[serde(default)]
    pub estilos: BTreeMap<String, Estilo>,
}
#[derive(Debug, Deserialize)]
pub struct Estilo {
    pub valor: String,
    /// Selector de la regla que gobierna el elemento, según el navegador.
    #[serde(default)]
    pub regla: Option<String>,
}

struct Fuente {
    ruta: String,
    texto: String,
}

fn extension(ruta: &str) -> &str {
    ruta.rsplit('.').next().unwrap_or("")
}
fn es_prueba(ruta: &str) -> bool {
    ruta.split('/').any(|p| matches!(p, "tests" | "test" | "pruebas" | "docs" | "__tests__" | "scripts"))
        || ruta.contains(".test.")
        || ruta.contains(".spec.")
}

fn fuentes(root: &Path) -> Result<Vec<Fuente>, String> {
    Ok(explore(root)?
        .into_iter()
        .filter(|f| f.bytes <= 512_000 && !es_prueba(&f.path))
        .filter(|f| matches!(extension(&f.path), "svelte" | "vue" | "html" | "css" | "scss" | "js" | "ts" | "jsx" | "tsx"))
        .filter_map(|f| {
            let texto = read_text(root, &f.path).ok().flatten()?;
            Some(Fuente { ruta: f.path, texto })
        })
        .collect())
}

/// Cómo está escrito el texto: suelto en la página o entre comillas.
#[derive(Clone, Copy, PartialEq)]
enum Forma {
    Pagina,
    Comillas(char),
}

fn escapar(texto: &str, forma: Forma) -> String {
    match forma {
        Forma::Pagina => texto
            .chars()
            .map(|c| match c {
                '&' => "&amp;".into(),
                '<' => "&lt;".into(),
                '>' => "&gt;".into(),
                '{' => "&#123;".into(),
                '}' => "&#125;".into(),
                c => c.to_string(),
            })
            .collect(),
        Forma::Comillas(q) => {
            let mut salida = String::new();
            for c in texto.chars() {
                if c == '\\' || c == q {
                    salida.push('\\');
                }
                salida.push(c);
            }
            if q == '`' { salida.replace("${", "\\${") } else { salida }
        }
    }
}

fn buscar_texto(f: &Fuente, texto: &str) -> Vec<(Range<usize>, Forma)> {
    let marcado = matches!(extension(&f.ruta), "svelte" | "vue" | "html" | "jsx" | "tsx");
    let guion = extension(&f.ruta) != "html" && !matches!(extension(&f.ruta), "css" | "scss");
    let mut halladas: Vec<(Range<usize>, Forma)> = Vec::new();
    let mut probar = |busca: &str, pagina: bool| {
        for (inicio, _) in f.texto.match_indices(busca) {
            let fin = inicio + busca.len();
            let antes = f.texto[..inicio].trim_end().chars().last();
            let despues = f.texto[fin..].trim_start().chars().next();
            let forma = if pagina && marcado
                && matches!(antes, Some('>' | '}'))
                && matches!(despues, Some('<' | '{'))
            {
                Forma::Pagina
            } else if guion
                && let Some(q @ ('\'' | '"' | '`')) = f.texto[..inicio].chars().last()
                && f.texto[fin..].starts_with(q)
            {
                Forma::Comillas(q)
            } else {
                continue;
            };
            if !halladas.iter().any(|(r, _)| *r == (inicio..fin)) {
                halladas.push((inicio..fin, forma));
            }
        }
    };
    probar(texto, true);
    let escapado = escapar(texto, Forma::Pagina);
    if escapado != texto {
        probar(&escapado, true);
    }
    halladas
}

/// Etiqueta que abre justo antes del texto, para distinguir textos repetidos.
fn abre_con(texto: &str, inicio: usize, element: &Element) -> bool {
    let antes = texto[..inicio].trim_end();
    let Some(apertura) = antes.rfind('<') else { return false };
    let etiqueta = &antes[apertura..];
    let nombre = etiqueta[1..].split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("");
    nombre.eq_ignore_ascii_case(&element.tag)
        && element.attributes.get("class").is_none_or(|clases| {
            clases
                .split_whitespace()
                .filter(|c| !c.starts_with("svelte-") && !c.starts_with("css-"))
                .all(|c| etiqueta.contains(c))
        })
}

/// Selector sin lo que agregan Svelte y Vue ni diferencias de espacios.
fn normalizar(selector: &str) -> String {
    let mut limpio = String::new();
    let mut resto = selector;
    while let Some(i) = resto.find(".svelte-") {
        let (antes, despues) = resto.split_at(i);
        let largo = despues[8..]
            .find(|c: char| !c.is_ascii_alphanumeric())
            .map_or(despues.len(), |n| n + 8);
        limpio.push_str(antes);
        resto = &despues[largo..];
    }
    limpio.push_str(resto);
    let limpio = limpio.replace(":where()", "").replace(":global(", "").replace('"', "'");
    // El paréntesis de :global(…) se quita solo si quedó sin pareja.
    let mut nivel = 0;
    let mut salida = String::new();
    for c in limpio.chars() {
        match c {
            '(' => nivel += 1,
            ')' if nivel == 0 => continue,
            ')' => nivel -= 1,
            _ => {}
        }
        if c.is_whitespace() {
            if !salida.ends_with([' ', '>', '+', '~', ',']) {
                salida.push(' ');
            }
        } else {
            if matches!(c, '>' | '+' | '~' | ',') && salida.ends_with(' ') {
                salida.pop();
            }
            salida.push(c);
        }
    }
    salida.trim().to_owned()
}

/// Bloques de estilo del archivo: todo un `.css`, o lo que haya dentro de `<style>`.
fn zonas_css(f: &Fuente) -> Vec<Range<usize>> {
    if matches!(extension(&f.ruta), "css" | "scss") {
        return vec![0..f.texto.len()];
    }
    if !matches!(extension(&f.ruta), "svelte" | "vue" | "html") {
        return vec![];
    }
    let mut zonas = Vec::new();
    let mut desde = 0;
    while let Some(i) = f.texto[desde..].find("<style") {
        let Some(abre) = f.texto[desde + i..].find('>') else { break };
        let inicio = desde + i + abre + 1;
        let Some(largo) = f.texto[inicio..].find("</style") else { break };
        zonas.push(inicio..inicio + largo);
        desde = inicio + largo;
    }
    zonas
}

/// Cuerpos de las reglas sueltas (fuera de @media) con ese selector.
fn buscar_regla(css: &str, selector: &str) -> Vec<Range<usize>> {
    let busca = normalizar(selector);
    let bytes = css.as_bytes();
    let (mut i, mut desde, mut nivel) = (0, 0, 0usize);
    let mut abierta: Option<usize> = None;
    let mut halladas = Vec::new();
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let fin = css[i + 2..].find("*/").map_or(bytes.len(), |n| i + n + 4);
                if css[desde..i].trim().is_empty() {
                    desde = fin;
                }
                i = fin;
                continue;
            }
            q @ (b'"' | b'\'') => {
                i += 1;
                while i < bytes.len() && bytes[i] != q {
                    i += if bytes[i] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' => {
                if nivel == 0 && normalizar(&css[desde..i]) == busca {
                    abierta = Some(i + 1);
                }
                nivel += 1;
            }
            b'}' => {
                nivel = nivel.saturating_sub(1);
                if nivel == 0 {
                    if let Some(inicio) = abierta.take() {
                        halladas.push(inicio..i);
                    }
                    desde = i + 1;
                }
            }
            b';' if nivel == 0 => desde = i + 1,
            _ => {}
        }
        i += 1;
    }
    halladas
}

/// Cambia la última declaración de la propiedad o la agrega al final de la regla.
fn poner_estilo(cuerpo: &str, nombre: &str, valor: &str) -> Result<String, String> {
    if cuerpo.contains(['{', '/']) && (cuerpo.contains('{') || cuerpo.contains("/*")) {
        return Err("La regla de ese estilo es muy compleja para cambiarla directo".into());
    }
    let mut desde = 0;
    let mut ultima = None;
    let mut parentesis = 0;
    let mut cortes: Vec<usize> = Vec::new();
    for (i, c) in cuerpo.char_indices() {
        match c {
            '(' => parentesis += 1,
            ')' => parentesis -= 1,
            ';' if parentesis == 0 => cortes.push(i),
            _ => {}
        }
    }
    cortes.push(cuerpo.len());
    for corte in cortes {
        let declaracion = &cuerpo[desde..corte];
        if let Some((propiedad, _)) = declaracion.split_once(':')
            && propiedad.trim().eq_ignore_ascii_case(nombre)
        {
            let valor_desde = desde + propiedad.len() + 1;
            ultima = Some(valor_desde..corte);
        }
        desde = corte + 1;
    }
    if let Some(rango) = ultima {
        let actual = &cuerpo[rango.clone()];
        let inicio = rango.start + (actual.len() - actual.trim_start().len());
        let fin = inicio + actual.trim().len();
        return Ok(format!("{}{valor}{}", &cuerpo[..inicio], &cuerpo[fin..]));
    }
    let contenido = cuerpo.trim_end();
    let cola = &cuerpo[contenido.len()..];
    let separador = if contenido.trim().is_empty() || contenido.ends_with(';') { "" } else { ";" };
    // Se copia la sangría de la última declaración para respetar el formato del archivo.
    let sangria = contenido.rfind('\n').map_or(" ".to_owned(), |i| {
        let linea = &contenido[i..];
        linea[..linea.len() - linea[1..].trim_start().len()].to_owned()
    });
    Ok(format!("{contenido}{separador}{sangria}{nombre}: {valor};{cola}"))
}

fn valor_seguro(nombre: &str, valor: &str) -> Result<(), String> {
    if !ESTILOS.contains(&nombre) {
        return Err("Ese estilo no se puede cambiar desde acá".into());
    }
    if valor.trim().is_empty() || valor.len() > 200 || valor.contains([';', '{', '}', '<', '\n', '\\'])
        || valor.contains("/*") || valor.to_ascii_lowercase().contains("url(")
    {
        return Err(format!("Ese valor no sirve para {nombre}"));
    }
    Ok(())
}

/// Calcula los archivos cambiados sin escribirlos.
fn preparar(root: &Path, element: &Element, cambio: &Cambio) -> Result<Vec<Fuente>, String> {
    let mut archivos = fuentes(root)?;
    let mut cambiados: Vec<usize> = Vec::new();
    if let Some(nuevo) = &cambio.texto {
        let nuevo = nuevo.trim();
        if nuevo.is_empty() || nuevo.len() > 2000 || nuevo.contains(['\n', '\r']) {
            return Err("Escribí el texto nuevo en una sola línea".into());
        }
        let actual = element.details["own_text"].as_str().unwrap_or("").trim();
        if actual.is_empty() {
            return Err("Ese texto no se puede cambiar directo".into());
        }
        let mut lugares: Vec<(usize, Range<usize>, Forma)> = archivos
            .iter()
            .enumerate()
            .flat_map(|(i, f)| buscar_texto(f, actual).into_iter().map(move |(r, forma)| (i, r, forma)))
            .collect();
        if lugares.len() > 1 {
            lugares.retain(|(i, r, _)| abre_con(&archivos[*i].texto, r.start, element));
        }
        match lugares.as_slice() {
            [(i, rango, forma)] => {
                let (i, texto) = (*i, escapar(nuevo, *forma));
                archivos[i].texto.replace_range(rango.clone(), &texto);
                cambiados.push(i);
            }
            [] => return Err("Ese texto se arma en el código o sale de tus datos: no hay un solo lugar donde cambiarlo".into()),
            varios => return Err(format!("Ese texto está en {} lugares del código", varios.len())),
        }
    }
    for (nombre, estilo) in &cambio.estilos {
        valor_seguro(nombre, &estilo.valor)?;
        let regla = estilo.regla.as_deref().filter(|r| !r.is_empty() && r.len() <= 1000)
            .ok_or("Ese elemento no tiene un estilo propio en el código")?;
        let lugares: Vec<(usize, Range<usize>)> = archivos
            .iter()
            .enumerate()
            .flat_map(|(i, f)| {
                zonas_css(f).into_iter().flat_map(move |zona| {
                    buscar_regla(&f.texto[zona.clone()], regla)
                        .into_iter()
                        .map(move |r| (i, zona.start + r.start..zona.start + r.end))
                })
            })
            .collect();
        let (i, rango) = match lugares.as_slice() {
            [(i, rango)] => (*i, rango.clone()),
            [] => return Err("No encontré dónde se define ese estilo en el código".into()),
            varios => return Err(format!("Ese estilo se define en {} lugares del código", varios.len())),
        };
        let cuerpo = poner_estilo(&archivos[i].texto[rango.clone()], nombre, estilo.valor.trim())?;
        archivos[i].texto.replace_range(rango, &cuerpo);
        if !cambiados.contains(&i) {
            cambiados.push(i);
        }
    }
    if cambiados.is_empty() {
        return Err("No hay cambios para guardar".into());
    }
    cambiados.sort_unstable();
    Ok(archivos.into_iter().enumerate().filter(|(i, _)| cambiados.contains(i)).map(|(_, f)| f).collect())
}

impl Store {
    /// Escribe el cambio y lo deja en el historial, listo para deshacer.
    pub fn edit_directly(
        &self,
        project: &str,
        root: &Path,
        element: &Element,
        cambio: &Cambio,
    ) -> Result<Operation, String> {
        let root = project_root(root)?;
        let archivos = preparar(&root, element, cambio)?;
        let rutas: Vec<String> = archivos.iter().map(|f| f.ruta.clone()).collect();
        let operacion = self.begin_operation(project, &root, &rutas, vec![])?;
        let mut fallo = None;
        for f in &archivos {
            if let Err(e) = write(&root, &f.ruta, &Some(STANDARD.encode(&f.texto))) {
                fallo = Some(e);
                break;
            }
        }
        let cerrada = self.finish_operation(
            project,
            &operacion.id,
            serde_json::json!({"status": if fallo.is_some() { "failed" } else { "direct_edit" }, "selector": element.selector}),
        )?;
        if let Some(e) = fallo {
            self.revert_operation(project, &cerrada.id, &root)?;
            return Err(format!("No se pudo guardar el cambio: {e}"));
        }
        Ok(cerrada)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn elemento(tag: &str, clase: &str, texto: &str) -> Element {
        serde_json::from_value(serde_json::json!({
            "node":1,"parent":null,"tag":tag,"selector":format!("{tag}.{clase}"),"attributes":{"class":format!("{clase} svelte-1ab2c")},
            "text":texto,"html":"","rect":{"x":0,"y":0,"width":1,"height":1},"computed":{},"inline":"{}","details":{"own_text":texto}
        })).unwrap()
    }
    fn proyecto(archivos: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        for (ruta, texto) in archivos {
            let ruta = dir.path().join(ruta);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, texto).unwrap();
        }
        dir
    }
    fn texto(nuevo: &str) -> Cambio {
        Cambio { texto: Some(nuevo.into()), estilos: BTreeMap::new() }
    }
    fn estilo(nombre: &str, valor: &str, regla: &str) -> Cambio {
        Cambio { texto: None, estilos: [(nombre.to_owned(), Estilo { valor: valor.into(), regla: Some(regla.into()) })].into() }
    }

    #[test]
    fn cambia_un_texto_y_lo_deshace() {
        let original = "<h1 class=\"titulo\">\n  Tu biblioteca\n</h1>";
        let dir = proyecto(&[("src/App.svelte", original), ("tests/app.test.ts", "'Tu biblioteca'")]);
        let store = Store::open(&dir.path().join("d.sqlite")).unwrap();
        let op = store.edit_directly("p", dir.path(), &elemento("h1", "titulo", "Tu biblioteca"), &texto("Libros & {más}")).unwrap();
        let ruta = dir.path().join("src/App.svelte");
        assert_eq!(fs::read_to_string(&ruta).unwrap(), "<h1 class=\"titulo\">\n  Libros &amp; &#123;más&#125;\n</h1>");
        assert_eq!(op.files.len(), 1);
        store.revert_operation("p", &op.id, dir.path()).unwrap();
        assert_eq!(fs::read_to_string(&ruta).unwrap(), original);
    }

    #[test]
    fn escribe_entre_comillas_sin_romper_el_codigo() {
        let dir = proyecto(&[("src/textos.ts", "export const t = 'Seguir';")]);
        let root = project_root(dir.path()).unwrap();
        let r = preparar(&root, &elemento("button", "b", "Seguir"), &texto("L'app \\ ya")).unwrap();
        assert_eq!(r[0].texto, "export const t = 'L\\'app \\\\ ya';");
    }

    #[test]
    fn con_textos_repetidos_usa_la_etiqueta_o_no_toca_nada() {
        let dir = proyecto(&[("src/A.svelte", "<a class=\"uno\">Abrir</a><button class=\"dos\">Abrir</button>")]);
        let root = project_root(dir.path()).unwrap();
        let r = preparar(&root, &elemento("button", "dos", "Abrir"), &texto("Ver")).unwrap();
        assert_eq!(r[0].texto, "<a class=\"uno\">Abrir</a><button class=\"dos\">Ver</button>");
        fs::write(root.join("src/B.svelte"), "<button class=\"dos\">Abrir</button>").unwrap();
        assert!(preparar(&root, &elemento("button", "dos", "Abrir"), &texto("Ver")).err().unwrap().contains("2 lugares"));
        assert!(preparar(&root, &elemento("p", "x", "No existe"), &texto("Ver")).is_err());
    }

    #[test]
    fn cambia_el_estilo_en_su_regla_y_no_en_la_de_media() {
        let css = "<style>\n  /* .lista > .libro { color: red } */\n  .lista > .libro {\n    color: var(--tinta);\n    background: rgb(1, 2, 3)\n  }\n  @media (max-width: 9px) { .lista > .libro { color: blue } }\n</style>";
        let dir = proyecto(&[("src/A.svelte", css)]);
        let root = project_root(dir.path()).unwrap();
        let e = elemento("div", "libro", "x");
        let regla = ".lista.svelte-1ab2c > .libro:where(.svelte-1ab2c)";
        let r = preparar(&root, &e, &estilo("color", "#112233", regla)).unwrap();
        assert_eq!(r[0].texto, css.replace("var(--tinta)", "#112233"));
        let r = preparar(&root, &e, &estilo("padding", "4px 8px", regla)).unwrap();
        assert_eq!(r[0].texto, css.replace("rgb(1, 2, 3)", "rgb(1, 2, 3);\n    padding: 4px 8px;"));
    }

    #[test]
    fn rechaza_valores_y_estilos_que_podrian_colar_codigo() {
        for (nombre, valor) in [("color", "red; } body { display:none"), ("color", "url(http://x)"), ("behavior", "x"), ("color", " ")] {
            assert!(valor_seguro(nombre, valor).is_err(), "{nombre}: {valor}");
        }
        assert_eq!(normalizar(".a :global(.b)  >  .c"), ".a .b>.c");
        assert_eq!(normalizar(".a:not(.b)"), ".a:not(.b)");
    }
}
