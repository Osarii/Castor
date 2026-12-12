use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Culpa { Ia, Motor, Entorno, Indeterminado }
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Subcausa {
    CriterioImposiblePorAlcance, Alcance, Snapshot, InstalacionDependencias, GitWorktree,
    Integracion, Manifiesto, Checkpoint, Sandbox, PresupuestoInvocaciones, ReparacionSinSalida,
    PerdidaEstado, NoCompila, PruebasFallan, CriterioIncumplido, SeRindio, SilencioAgente,
    FueraDeAlcance, Cuota, Red, Disco, PermisoSistema, SinRegla, MotivoVacio, CanceladaPorOperador,
    ProcesosSobrantesPruebas, ContratoArranqueAmbiguo,
}
pub type Decision = (Culpa, Subcausa, &'static str);
#[derive(Default)]
pub struct Entrada<'a> {
    pub motivo: &'a str,
    /// El motor resuelve sus permisos antes de llamar a la función pura.
    pub archivos_exigidos_bloqueados: &'a [String],
    pub criterio_cumplible: bool,
    pub manual: bool,
    /// Misma causa consecutiva sin cambios de contenido, no solo mismos nombres.
    pub repeticiones_sin_cambios: u32,
}
struct Regla { id: &'static str, culpa: Culpa, subcausa: Subcausa, textos: &'static [&'static str] }
use Culpa::*;
use Subcausa::*;
// La misma fuerza significa señales textuales independientes; no adivinar entre culpables.
const REGLAS: &[Regla] = &[
    Regla { id:"M01", culpa:Motor, subcausa:PerdidaEstado, textos:&["worktree de la fase se perdió", "fase perdida", "sin hilo", "sin worktree"] },
    Regla { id:"M02", culpa:Motor, subcausa:Alcance, textos:&["manifest_scope_empty", "manifest_scope_overlap", "alcance insuficiente", "scope_invalid", "write_scope inválido"] },
    Regla { id:"M03", culpa:Motor, subcausa:Snapshot, textos:&["snapshot", "árbol auditado", "árbol preparado"] },
    Regla { id:"M04", culpa:Motor, subcausa:InstalacionDependencias, textos:&["preparacion_", "necesita_dependencia:", "no se instalaron las dependencias", "falló la preparación aislada"] },
    Regla { id:"M05", culpa:Motor, subcausa:GitWorktree, textos:&["worktree", "git_error", "base git", "git falló"] },
    Regla { id:"M06", culpa:Motor, subcausa:Integracion, textos:&["conflicto_integracion", "no se pudo integrar", "confirmar_integracion", "merge conflict"] },
    Regla { id:"M07", culpa:Motor, subcausa:Manifiesto, textos:&["manifiesto", "manifest_invalid"] },
    Regla { id:"M08", culpa:Motor, subcausa:Checkpoint, textos:&["checkpoint", "punto de control inválido"] },
    Regla { id:"M09", culpa:Motor, subcausa:Sandbox, textos:&["test_sandbox_canary_failed", "sandbox-exec", "sandbox_apply", "sandbox"] },
    Regla { id:"M10", culpa:Motor, subcausa:PresupuestoInvocaciones, textos:&["presupuesto de invocaciones agotado", "se agotó el presupuesto de invocaciones", "budget_exhausted", "presupuesto de llamadas", "invocaciones disponibles"] },
    Regla { id:"I01", culpa:Ia, subcausa:NoCompila, textos:&["no compila", "could not compile", "compilation failed", "error ts"] },
    Regla { id:"I02", culpa:Ia, subcausa:PruebasFallan, textos:&["tests_required_for_pass", "las pruebas del candidato fallaron", "tests_failed", "(fail)", " ... failed"] },
    Regla { id:"I03", culpa:Ia, subcausa:SeRindio, textos:&["implementer_no_changes", "no puedo completar", "i cannot complete", "terminó sin cambios"] },
    Regla { id:"I04", culpa:Ia, subcausa:SilencioAgente, textos:&["silencio:"] },
    Regla { id:"I05", culpa:Ia, subcausa:FueraDeAlcance, textos:&["scope_violation", "out_of_scope", "protected_path", "path_escape"] },
    Regla { id:"E02", culpa:Entorno, subcausa:Red, textos:&["enetunreach", "enotfound", "eai_again", "econnrefused", "could not resolve", "network is unreachable", "sin conexión"] },
    Regla { id:"E03", culpa:Entorno, subcausa:Disco, textos:&["enospc", "no space left on device", "disco lleno"] },
    Regla { id:"E04", culpa:Entorno, subcausa:PermisoSistema, textos:&["permission denied", "operation not permitted", "eacces", "eperm", "permiso denegado"] },
];

pub fn clasificar(e: &Entrada<'_>) -> Decision {
    let t = e.motivo.to_lowercase();
    if e.manual || t.contains("por el operador") && (t.contains("cancelad") || t.contains("descartad") || t.contains("reinicio")) {
        return (Indeterminado, CanceladaPorOperador, "D01");
    }
    if t.trim().is_empty() { return (Indeterminado, MotivoVacio, "D02"); }
    if crate::arranque_proyecto::fallo_arranque_motor(e.motivo) {
        return (Motor, Sandbox, "M09");
    }
    // Reutilizar el detector del proveedor, sin otra lista de señales de cuota.
    if t.contains("cerebro_cupos_espera") || crate::proveedor_real::evento_terminal::es_texto_cuota(&t) {
        return (Entorno, Cuota, "E01");
    }
    if !e.archivos_exigidos_bloqueados.is_empty() {
        return (Motor, CriterioImposiblePorAlcance, "M00");
    }
    if t.contains("pruebas") && (t.contains("termination_leak") || t.contains("termination_unconfirmed") || t.contains("las pruebas dejaron procesos abiertos")) {
        return (Motor, ProcesosSobrantesPruebas, "M12");
    }
    if t.contains("quimera.arranque.json") && (t.contains("unknown field") || t.contains("campos desconocidos en la raíz") || t.contains("campo comando en la raíz")) {
        return (Motor, ContratoArranqueAmbiguo, "M13");
    }
    if e.repeticiones_sin_cambios >= 3 { return (Motor, ReparacionSinSalida, "M11"); }
    let mut candidatas: Vec<_> = REGLAS.iter().filter(|r| {
        // FINDING_OUT_OF_SCOPE describe una exigencia del auditor, no una escritura del agente.
        if r.subcausa == FueraDeAlcance { t.split(|c: char| !c.is_alphanumeric() && c != '_').any(|token| r.textos.contains(&token)) }
        else { r.textos.iter().any(|s| t.contains(s)) }
    }).map(|r| (r.culpa, r.subcausa, r.id)).collect();
    if e.criterio_cumplible && ["auditor_repair", "auditor_block", "auditor rechaza", "criterio incumplido"].iter().any(|s| t.contains(s)) {
        candidatas.push((Ia, CriterioIncumplido, "I06"));
    }
    if let Some(&primera) = candidatas.first() {
        if candidatas.iter().any(|c| c.0 != primera.0) { return (Indeterminado, SinRegla, "D03"); }
        return primera;
    }
    (Indeterminado, SinRegla, "D04")
}

/// Extrae solo rutas concretas del criterio/hallazgo; no interpreta palabras como archivos.
pub(crate) fn archivos_exigidos(texto: &str) -> Vec<String> {
    texto.split(|c: char| c.is_whitespace() || "`\"'()[]{}:,;<>".contains(c))
        .map(|s| s.trim_end_matches('.'))
        .filter(|s| (s.contains('.') || s.contains('/')) && crate::scope_audit::ruta_relativa_valida(s))
        .map(str::to_owned).collect()
}
