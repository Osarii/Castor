use crate::mission::AsignacionMision;

pub(super) fn prompt_implementador(
    asignacion: &AsignacionMision,
    objetivo: &str,
    instrucciones: &str,
) -> String {
    let restriccion = if matches!(asignacion.agent.as_str(), "agy" | "antigravity") {
        "\nPara crear o modificar archivos usa solo write_file/edit_file. No ejecutes comandos ni uses run_workflow ni scripts."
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
