use crate::{dependencias_stack::{Dependencia, validar_dependencias}, planificacion_fases::{FasePrevista, validar_fases}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProyecto {
    pub fases: Vec<FasePrevista>,
    pub dependencias: Vec<Dependencia>,
}

pub const FORMATO: &str = "Devuelve un objeto JSON con fases y dependencias. dependencias es la lista COMPLETA de paquetes runtime y desarrollo según el stack elegido y todas las fases; cada entrada contiene nombre, version (versión o rango numérico) y desarrollo (booleano). Usa [] si no hay dependencias. Solo paquetes de registro; nunca URLs, git+, rutas locales ni scripts. Quimera crea el manifiesto, los scripts base e instala antes de la fase 1. Ninguna fase edita manifiestos ni lockfiles ni exige generarlos o versionarlos.";

pub fn leer(texto: &str) -> Result<PlanProyecto, String> {
    if texto.len() > 64 * 1024 { return Err("El plan supera 64 KiB.".into()); }
    let texto = texto.trim().strip_prefix("```json").and_then(|s| s.trim_end().strip_suffix("```" )).unwrap_or(texto).trim();
    let valor: serde_json::Value = serde_json::from_str(texto).map_err(|e| format!("Plan inválido: {e}"))?;
    let dependencias: Vec<Dependencia> = serde_json::from_value(valor.get("dependencias").cloned().ok_or("El plan debe declarar dependencias (o una lista vacía)")?).map_err(|e| format!("Dependencias inválidas: {e}"))?;
    validar_dependencias(&dependencias)?;
    let mut fases = validar_fases(&valor.get("fases").ok_or("El plan debe declarar fases")?.to_string())?;
    quitar_criterios_de_instalacion(&mut fases);
    Ok(PlanProyecto { fases, dependencias })
}

pub fn quitar_criterios_de_instalacion(fases: &mut [FasePrevista]) {
    if crate::dependencias_stack::instalacion_en_fase() { return; }
    for f in fases {
        f.archivos.retain(|p| !crate::dependencias_stack::es_dependencia(p));
        for texto in f.criterios.iter_mut().chain(&mut f.pasos).chain(&mut f.pruebas).chain(std::iter::once(&mut f.detalle)).chain(std::iter::once(&mut f.objetivo)).chain(std::iter::once(&mut f.titulo)) {
            let t = texto.to_lowercase();
            if ["bun.lock", "package-lock.json", "pnpm-lock.yaml", "yarn.lock"].iter().any(|p| t.contains(p))
                || t.contains("bloqueo") && (t.contains("versiona") || t.contains("genera")) {
                *texto = "El código funciona con las dependencias ya instaladas por Quimera.".into();
            }
        }
    }
}

pub fn validar_con_contexto(plan: &PlanProyecto, repo: &std::path::Path, comando_base: Option<&str>) -> Result<(), String> {
    let mut configuracion = plan.fases.clone();
    if !plan.dependencias.is_empty() && !crate::dependencias_stack::instalacion_en_fase() {
        // El instalador provisiona este archivo antes de la fase, sin concederlo al agente.
        for fase in &mut configuracion { fase.archivos.push("package.json".into()); }
    }
    crate::planificacion_fases::validar_detalle_con_contexto(&configuracion, Some(repo), comando_base)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valida_dependencias_antes_de_admitir_fases_y_quita_criterios_de_locks() {
        let texto = serde_json::json!({"dependencias":[{"nombre":"zod","version":"^3"}],"fases":[{
            "id":"1","titulo":"Tickets","area":"otro","detalle":"Genera bun.lock versionado",
            "archivos":["package.json","bun.lock","src/tickets.ts"],"criterios":["bun.lock versionado"]}]});
        let p = leer(&texto.to_string()).unwrap();
        if !crate::dependencias_stack::instalacion_en_fase() {
            assert_eq!(p.fases[0].archivos, ["src/tickets.ts"]);
            assert!(!p.fases[0].criterios[0].contains("bun.lock"));
        }
        let mut invalido = texto;
        invalido["dependencias"][0]["version"] = serde_json::json!("git+https://invalido");
        assert!(leer(&invalido.to_string()).unwrap_err().contains("Dependencia inválida"));
        assert!(leer(r#"{"fases":[]}"#).is_err());
    }
}
