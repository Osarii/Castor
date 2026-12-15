use crate::{dependencias_stack::{Dependencia, validar_dependencias}, planificacion_fases::{FasePrevista, validar_fases_del_planificador}};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProyecto {
    pub fases: Vec<FasePrevista>,
    pub dependencias: Vec<Dependencia>,
}

pub const FORMATO: &str = "Devuelve un objeto JSON con fases y dependencias. dependencias es la lista COMPLETA de paquetes runtime y desarrollo según el stack elegido y todas las fases; cada entrada contiene nombre, version (versión o rango numérico), desarrollo (booleano) y ecosistema (\"npm\" para paquetes de JavaScript/TypeScript, que instala Bun, o \"cargo\" para crates de Rust). Usa [] si no hay dependencias. Solo paquetes de registro; nunca URLs, git+, rutas locales ni scripts. Quimera crea el manifiesto, los scripts base e instala antes de la fase 1. Ninguna fase edita manifiestos ni lockfiles ni exige generarlos o versionarlos.";

pub fn leer(texto: &str) -> Result<PlanProyecto, String> {
    if texto.len() > 64 * 1024 { return Err("El plan supera 64 KiB.".into()); }
    let texto = texto.trim().strip_prefix("```json").and_then(|s| s.trim_end().strip_suffix("```" )).unwrap_or(texto).trim();
    let valor: serde_json::Value = serde_json::from_str(texto).map_err(|e| format!("Plan inválido: {e}"))?;
    let dependencias: Vec<Dependencia> = serde_json::from_value(valor.get("dependencias").cloned().ok_or("El plan debe declarar dependencias (o una lista vacía)")?).map_err(|e| format!("Dependencias inválidas: {e}"))?;
    validar_dependencias(&dependencias)?;
    let mut fases = validar_fases_del_planificador(&valor.get("fases").ok_or("El plan debe declarar fases")?.to_string())?;
    quitar_criterios_de_instalacion(&mut fases);
    Ok(PlanProyecto { fases, dependencias })
}

const SIN_RUNNER: &[&str] = &[
    "swift", "swiftui", "xctest", "kotlin", "java", "c#", ".net", "asp.net", "dotnet", "flutter", "dart",
    "php", "laravel", "ruby", "rails", "elixir",
];

/// Lenguaje sin ejecutor de pruebas admitido que el pedido exige, si lo hay.
fn lenguaje_sin_runner(prompt: &str, tecnologias: &[&str], repo: &std::path::Path) -> Option<String> {
    let palabras = |texto: &str| -> Vec<String> {
        texto.to_lowercase()
            .split(|c: char| !(c.is_alphanumeric() || matches!(c, '#' | '.')))
            .map(|p| p.trim_end_matches('.').to_owned())
            .filter(|p| !p.is_empty())
            .collect()
    };
    if !tecnologias.is_empty() {
        return tecnologias.iter().flat_map(|t| palabras(t)).find(|p| SIN_RUNNER.contains(&p.as_str()));
    }
    let es_swift = std::fs::read_dir(repo).ok()?.flatten().any(|e| {
        let nombre = e.file_name().to_string_lossy().into_owned();
        nombre == "Package.swift" || nombre.ends_with(".xcodeproj") || nombre.ends_with(".xcworkspace")
    });
    if es_swift {
        return Some("swift".into());
    }
    // Sin stack elegido solo se mira Swift en el texto, y se respeta un «sin Swift».
    let palabras = palabras(prompt);
    palabras.iter().enumerate()
        .find(|(i, p)| matches!(p.as_str(), "swift" | "swiftui")
            && !palabras[i.saturating_sub(2)..*i].iter().any(|a| matches!(a.as_str(), "no" | "sin")))
        .map(|(_, p)| p.clone())
}

/// Avisa antes de gastar cuota si el plan no podría tener pruebas que Quimera sepa ejecutar.
pub fn exigir_runner(prompt: &str, tecnologias: &[&str], repo: &std::path::Path) -> Result<(), String> {
    // Un repositorio con comando propio ya puede verificarse.
    if crate::contexto_proyecto::comando_pruebas(repo).is_some() {
        return Ok(());
    }
    match lenguaje_sin_runner(prompt, tecnologias, repo) {
        None => Ok(()),
        Some(lenguaje) => Err(format!(
            "Quimera todavía no puede ejecutar pruebas de «{lenguaje}», así que no se planificó y no se gastó cuota. Elige un stack con pruebas admitidas: Rust (cargo test), TypeScript con Bun (bun test), Python (pytest) o Go (go test)."
        )),
    }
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
    fn fase(id: &str, area: &str, archivos: &[&str], deps: &[&str]) -> serde_json::Value {
        serde_json::json!({"id": id, "titulo": id, "area": area, "detalle": "d", "objetivo": "o",
            "pasos": ["p"], "criterios": ["c"], "pruebas": ["t"], "archivos": archivos,
            "depende_de": deps, "comando_pruebas": "bun test"})
    }

    fn leer_fases(fases: Vec<serde_json::Value>) -> Vec<FasePrevista> {
        leer(&serde_json::json!({"dependencias": [], "fases": fases}).to_string()).unwrap().fases
    }

    #[test]
    fn corrige_fase_que_mezcla_frontend_y_backend() {
        for (area, archivos) in [("backend", ["server/db.ts", "index.html"]), ("frontend", ["src/App.svelte", "api/tickets.ts"])] {
            let mut mezclada = fase("1", area, &archivos, &[]);
            mezclada["titulo"] = "Base nativa, clasificación y almacenamiento local".into();
            mezclada["ruta_captura"] = "/".into();
            mezclada["motivo_fase_unica"] = "Cambio puntual".into();
            let fases = leer_fases(vec![mezclada]);
            assert_eq!(fases[0].area, "otro");
            assert_eq!(fases[0].ruta_captura, None);
            crate::planificacion_fases::validar_detalle(&fases).unwrap();
        }
    }

    #[test]
    fn completa_dependencias_de_integracion_sin_quitar_las_que_habia() {
        let mut ui = fase("ui", "frontend", &["src/App.svelte"], &[]);
        ui["ruta_captura"] = "/".into();
        let mut union = fase("union", "integracion", &["src/conexion.ts", "server/rutas.ts"], &[]);
        union.as_object_mut().unwrap().remove("depende_de");
        let fases = leer_fases(vec![ui, fase("api", "backend", &["server/rutas.ts"], &[]), union]);
        assert_eq!(fases[2].depende_de.as_deref().unwrap(), ["api", "ui"]);
        crate::planificacion_fases::validar_detalle(&fases).unwrap();
    }

    #[test]
    fn no_crea_ciclos_al_completar_la_integracion() {
        let mut ui = fase("ui", "frontend", &["src/App.svelte"], &[]);
        ui["ruta_captura"] = "/".into();
        let fases = leer_fases(vec![ui, fase("union", "integracion", &["src/conexion.ts"], &[]),
            fase("api", "backend", &["server/a.ts"], &["union"])]);
        assert_eq!(fases[1].depende_de.as_deref().unwrap(), ["ui"]);
        assert!(crate::planificacion_fases::validar_detalle(&fases).is_err());
    }

    fn repo_vacio() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("plan-stack-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn avisa_stack_sin_runner_y_no_confunde_los_admitidos() {
        let repo = repo_vacio();
        for techs in [&["Swift"][..], &["SwiftUI + SwiftData"], &["Kotlin"], &["Java 21"], &["ASP.NET"], &["C#"]] {
            assert!(exigir_runner("app", techs, &repo).is_err(), "{techs:?}");
        }
        for techs in [&["Tauri + Svelte", "Rust"][..], &["JavaScript"], &["React + Vite + TypeScript"], &["Go"]] {
            assert!(exigir_runner("app", techs, &repo).is_ok(), "{techs:?}");
        }
        assert!(exigir_runner("Haz una app nativa en Swift.", &[], &repo).is_err());
        assert!(exigir_runner("Una app de notas, sin Swift", &[], &repo).is_ok());
        std::fs::write(repo.join("Package.swift"), "").unwrap();
        assert!(exigir_runner("Agrega filtros", &[], &repo).is_err());
        std::fs::write(repo.join("Cargo.toml"), "").unwrap();
        assert!(exigir_runner("Agrega filtros", &["Swift"], &repo).is_ok());
        let _ = std::fs::remove_dir_all(repo);
    }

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
