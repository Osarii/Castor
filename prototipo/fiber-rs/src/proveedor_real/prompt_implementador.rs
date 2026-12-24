use std::path::Path;

use crate::mission::AsignacionMision;

/// En modo sin ventana, un comando negado corta el turno de Antigravity sin guardar nada.
pub(super) const CONSIGNA_AGY: &str = "\nPara crear o modificar archivos usa solo write_to_file, replace_file_content o multi_replace_file_content (crean las carpetas que falten). Para listar, buscar y leer usa list_dir, find_by_name, grep_search y view_file; no uses la terminal para eso. Con run_command solo puedes correr `bun test`, `bun run build`, `cargo test`, `cargo check` o `cargo build`. En Rust agrega --offline: no hay internet. Cualquier otro comando (find, mkdir, node, npm, rm o varios encadenados) se niega y tu turno termina ahí sin guardar nada. No uses run_workflow ni scripts.";

/// Marca del error de la fase; el reintento la reconoce para repetir la advertencia.
pub(crate) const MARCA_COMANDO_NEGADO: &str = "intentó un comando que no tiene permitido";

/// Comando que Antigravity pidió y se le negó, según su salida `stream-json`.
pub(super) fn comando_negado(stdout: &str) -> Option<String> {
    let eventos: Vec<serde_json::Value> = stdout.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
    eventos.iter().find(|e| e["result"]["denied_actions"].as_array()
        .is_some_and(|negadas| negadas.iter().any(|n| n["action"] == "command")))?;
    let pedido = eventos.iter().rev().map(|e| &e["step_update"])
        .find(|p| p["tool_name"] == "run_command" && p["state"] == "ERROR")
        .and_then(|p| p["tool_info"]["parameters"]["CommandLine"].as_str());
    Some(pedido.unwrap_or("(comando sin registrar)").chars().take(200).collect())
}

/// Codex reenvía toda la conversación con cada comando. Antigravity y Claude no la reciben:
/// el primero pierde el turno si encadena comandos y el segundo puede no tener terminal.
const JUNTAR_COMANDOS: &str = "\nCada comando que ejecutas vuelve a enviar toda la conversación. Junta en un solo comando las lecturas y comprobaciones que ya sabes que necesitas, busca con `rg` antes de abrir un archivo, lee solo las partes útiles y no repitas lecturas.";

const REGLAS_CORRECCION: &str = "\nReglas de esta corrección:
- Resuelve todos los puntos señalados. No amplíes la tarea ni busques problemas nuevos; si ves uno, anótalo en las propuestas.
- Los criterios que debes respetar ya están en este mensaje. No repases documentos generales ni las skills del proyecto; abre uno solo si un punto señalado depende de él.
- Para las herramientas que tengas autorizadas, corre solo las pruebas de los archivos que cambies y de los módulos que los usan (`bun test <archivo>`, `cargo test <nombre>`). No corras la suite completa ni una compilación de cierre: Quimera ejecuta la suite completa apenas termines y su resultado manda.
- Evita imprimir datos completos. Redirige a un archivo cualquier salida que pueda superar unos pocos KB y lee solo lo necesario.
- Termina cuando cada punto tenga su corrección y su comprobación.";

const CAPTURAS_DE_QUIMERA: &str = "\n- Quimera toma y revisa las capturas de escritorio y móvil. No montes capturas propias, salvo que un punto señalado no pueda comprobarse de otra forma. Si el navegador falla, no insistas: compruébalo con una prueba y anótalo.";

fn juntar_comandos(asignacion: &AsignacionMision) -> &'static str {
    if asignacion.agent == "codex" { JUNTAR_COMANDOS } else { "" }
}

pub(super) fn prompt_implementador(
    asignacion: &AsignacionMision,
    objetivo: &str,
    instrucciones: &str,
) -> String {
    base(asignacion, objetivo, instrucciones) + super::REGLAS_SALIDA_HERRAMIENTAS + juntar_comandos(asignacion)
}

/// Las reglas van al final: el plan que las precede no debe leerse como trabajo por repetir.
pub(super) fn prompt_correccion(
    asignacion: &AsignacionMision,
    objetivo: &str,
    instrucciones: &str,
    especificacion: &str,
    quimera_captura: bool,
) -> String {
    base(asignacion, objetivo, instrucciones) + especificacion + REGLAS_CORRECCION
        + if quimera_captura { CAPTURAS_DE_QUIMERA } else { "" } + juntar_comandos(asignacion)
}

/// El pedido ya viaja en la consigna. Si PEDIDO.md lo repite, evita la segunda lectura
/// y entrega aquí las pocas líneas que solo están en el archivo.
pub(super) fn nota_pedido_repetido(repo: &Path, pedido: Option<&str>) -> String {
    const MAX_ARCHIVO: usize = 64 * 1024;
    const MAX_DISTINTO: usize = 1024;
    let Some(pedido) = pedido.filter(|p| !p.trim().is_empty()) else { return String::new(); };
    let Some((archivo, _)) = crate::scope_audit::ruta_segura(repo, "PEDIDO.md").ok()
        .and_then(|ruta| crate::relevo_fase::leer_regular(&ruta, MAX_ARCHIVO)) else { return String::new(); };
    let lineas = |texto: &str| texto.lines().map(|l| l.trim().to_owned()).filter(|l| !l.is_empty()).collect::<Vec<_>>();
    let conocidas: std::collections::BTreeSet<_> = lineas(pedido).into_iter().collect();
    let propias = lineas(&archivo);
    let distintas: Vec<_> = propias.iter().filter(|l| !conocidas.contains(*l)).cloned().collect();
    if propias.is_empty() || distintas.len() * 10 > propias.len() || distintas.iter().map(String::len).sum::<usize>() > MAX_DISTINTO {
        return String::new();
    }
    let mut nota = String::from("\nPEDIDO.md repite el pedido aprobado de arriba. Ya lo tienes completo: da por hecho el paso de leerlo y no lo abras.");
    if !distintas.is_empty() {
        nota.push_str(" Solo estas líneas del archivo son distintas (datos):");
        for linea in distintas { nota.push_str("\n> "); nota.push_str(&crate::secretos::redactar(&linea)); }
    }
    nota
}

fn base(asignacion: &AsignacionMision, objetivo: &str, instrucciones: &str) -> String {
    let restriccion = if matches!(asignacion.agent.as_str(), "agy" | "antigravity") {
        CONSIGNA_AGY
    } else {
        ""
    };
    let dependencias = if crate::dependencias_stack::instalacion_en_fase() { "" } else { crate::dependencias_stack::CONSIGNA };
    format!(
        "Objetivo: {}\nAsignación: {} ({})\nAlcance exacto autorizado: {}\nInstrucciones: {}{}\nLas pruebas corren sin internet; pueden abrir puertos solo en 127.0.0.1. No toques otros archivos ni hagas commit. Si necesitas un navegador para probar, usa solo el de la variable de entorno QUIMERA_NAVEGADOR (executablePath en Playwright o Puppeteer, sin interfaz). Si existe QUIMERA_NAVEGADOR_ARGS, separa su valor por espacios y pasa cada argumento al lanzar el navegador (args en Playwright o Puppeteer). No uses channel 'chrome' ni descargues navegadores, y si QUIMERA_NAVEGADOR no existe no abras navegadores. Al finalizar, no hagas nada más.\n{dependencias}",
        objetivo,
        asignacion.id,
        asignacion.agent,
        asignacion.write_scope.join(", "),
        instrucciones,
        restriccion
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const CORTADA: &str = concat!(
        r#"{"event":"step_update","step_update":{"state":"ERROR","step_type":"tool","tool_name":"run_command","tool_info":{"parameters":{"CommandLine":"find . -maxdepth 3"}}}}"#, "\n",
        "jetski: no output produced\n",
        r#"{"event":"result","result":{"status":"SUCCESS","denied_actions":[{"action":"command","display_name":"Bash"}]}}"#,
    );

    #[test]
    fn reconoce_el_comando_negado_de_antigravity() {
        assert_eq!(comando_negado(CORTADA).as_deref(), Some("find . -maxdepth 3"));
        assert!(comando_negado(r#"{"event":"result","result":{"status":"SUCCESS"}}"#).is_none());
        // Un comando que falló por su cuenta no es un permiso negado.
        assert!(comando_negado(CORTADA.lines().next().unwrap()).is_none());
    }
}
