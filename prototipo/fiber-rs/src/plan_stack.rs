use crate::{dependencias_stack::{Dependencia, validar_dependencias}, planificacion_fases::{FasePrevista, validar_fases_del_planificador}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanProyecto {
    pub fases: Vec<FasePrevista>,
    pub dependencias: Vec<Dependencia>,
}

pub const FORMATO: &str = "Devuelve un objeto JSON con fases y dependencias. dependencias es la lista COMPLETA de paquetes runtime y desarrollo según el stack elegido y todas las fases; cada entrada contiene nombre, version (versión o rango numérico), desarrollo (booleano) y ecosistema (\"npm\" para paquetes de JavaScript/TypeScript, que instala Bun, o \"cargo\" para crates de Rust). Usa [] si no hay dependencias. Solo paquetes de registro; nunca URLs, git+, rutas locales ni scripts. Antes de la fase 1 Quimera crea package.json y los scripts base de Bun cuando corresponda, crea los Cargo.toml de las crates y del workspace Rust e instala los paquetes y crates del plan. Ninguna fase edita manifiestos ni lockfiles ni exige generarlos o versionarlos.";

pub fn leer_json(texto: &str) -> Result<Value, String> {
    if texto.len() > 64 * 1024 { return Err("El plan supera 64 KiB.".into()); }
    let texto = texto.trim().strip_prefix("```json").and_then(|s| s.trim_end().strip_suffix("```" )).unwrap_or(texto).trim();
    serde_json::from_str(texto).map_err(|e| format!("Plan inválido: {e}"))
}

pub fn leer(texto: &str) -> Result<PlanProyecto, String> {
    let valor = leer_json(texto)?;
    let dependencias: Vec<Dependencia> = serde_json::from_value(valor.get("dependencias").cloned().ok_or("El plan debe declarar dependencias (o una lista vacía)")?).map_err(|e| format!("Dependencias inválidas: {e}"))?;
    validar_dependencias(&dependencias)?;
    let mut fases = validar_fases_del_planificador(&valor.get("fases").ok_or("El plan debe declarar fases")?.to_string())?;
    quitar_criterios_de_instalacion(&mut fases);
    Ok(PlanProyecto { fases, dependencias })
}

pub fn es_respuesta_con_fases(texto: &str) -> bool {
    leer_json(texto).is_ok_and(|v| v["fases"].is_array() && v["dependencias"].is_array())
}

/// Une un arreglo parcial sin normalizar sus fases ni las del plan rechazado.
/// El formato con `dependencias` sigue representando un plan completo.
pub fn unir_reintento(rechazada: &str, respuesta: &str) -> Option<String> {
    fn id(fase: &Value) -> Option<String> {
        let id = fase.get("id")?;
        id.as_str().map(str::to_owned).or_else(|| id.as_i64().map(|n| n.to_string()))
    }

    let mut plan = leer_json(rechazada).ok()?;
    plan.get("dependencias")?.as_array()?;
    let arreglo = leer_json(respuesta).ok()?;
    let campos = arreglo.as_object()?;
    if campos.keys().any(|k| !matches!(k.as_str(), "fases" | "dependencias_nuevas" | "cobertura" | "fuera")) {
        return None;
    }
    let cambios = arreglo["fases"].as_array()?;
    let fases = plan.get_mut("fases")?.as_array_mut()?;
    let mut indices = HashMap::new();
    for (i, fase) in fases.iter().enumerate() {
        if indices.insert(id(fase)?, i).is_some() { return None; }
    }
    for fase in cambios {
        let indice = indices.remove(&id(fase)?)?;
        fases[indice] = fase.clone();
    }
    if let Some(nuevas) = arreglo.get("dependencias_nuevas") {
        plan.get_mut("dependencias")?.as_array_mut()?.extend(nuevas.as_array()?.iter().cloned());
    }
    // En un pedido largo, las citas viajan con el plan: las fases que no cambian conservan las suyas.
    if let Some(cobertura) = arreglo.get("cobertura") {
        match plan.get_mut("cobertura").and_then(Value::as_object_mut) {
            Some(actual) => actual.extend(cobertura.as_object()?.clone()),
            None => plan["cobertura"] = cobertura.clone(),
        }
    }
    if let Some(fuera) = arreglo.get("fuera") {
        plan["fuera"] = fuera.clone();
    }
    Some(plan.to_string())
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

fn paquete_raiz_provisionado(plan: &PlanProyecto) -> bool {
    !crate::dependencias_stack::instalacion_en_fase() && plan.dependencias.iter().any(|d| !d.es_cargo())
}

impl PlanProyecto {
    pub fn proyecto_cargo(&self) -> Option<instalador_rs::ProyectoCargo> {
        let usa_cargo = self.dependencias.iter().any(Dependencia::es_cargo)
            || self.fases.iter().filter_map(|f| f.comando_pruebas.as_deref())
                .any(|cmd| crate::trusted_runner::archivos_config_requeridos(cmd.trim()).contains(&"Cargo.toml"));
        usa_cargo.then(|| instalador_rs::ProyectoCargo::desde_fases(
            self.fases.iter().map(|f| f.archivos.iter().map(String::as_str)),
        ))
    }
}

pub fn validar_con_contexto(plan: &PlanProyecto, repo: &std::path::Path, comando_base: Option<&str>) -> Result<(), String> {
    let cargo_provisionado = !crate::dependencias_stack::instalacion_en_fase()
        && match plan.proyecto_cargo() {
            Some(cargo) => cargo.necesita_manifiestos(repo)?,
            None => false,
        };
    crate::planificacion_fases::validar_detalle_con_provision(
        &plan.fases, Some(repo), comando_base, paquete_raiz_provisionado(plan), cargo_provisionado,
    )
}

pub fn validar_o_reparar_con_contexto(
    plan: &mut PlanProyecto,
    repo: &std::path::Path,
    comando_base: Option<&str>,
) -> Result<Vec<String>, String> {
    use crate::planificacion_fases::{reparar_configuracion, validar_detalle, validar_fases};

    validar_detalle(&plan.fases)?;
    let mut reparado = plan.clone();
    let reparaciones = reparar_configuracion(
        &mut reparado.fases,
        repo,
        paquete_raiz_provisionado(plan),
    ).map_err(|error| validar_con_contexto(plan, repo, comando_base).err().unwrap_or(error))?;
    validar_con_contexto(&reparado, repo, comando_base)?;
    if !reparaciones.is_empty() {
        // Comprueba también lotes y solapamientos entre fases independientes.
        validar_fases(&serde_json::to_string(&reparado.fases).map_err(|e| e.to_string())?)?;
        plan.fases = reparado.fases;
    }
    Ok(reparaciones)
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
    fn instala_manifiestos_de_rust_sin_agregarlos_a_las_fases() {
        let repo = repo_vacio();
        let mut inicial = fase("1", "datos",
            &["src-tauri/src/lib.rs", "src-tauri/tests/x.rs", "libros/a.json", "docs/guia.md"], &[]);
        let mut servidor = fase("2", "backend", &["servidor/src/lib.rs"], &["1"]);
        let mut cambios = fase("3", "backend", &["servidor/src/rutas.rs"], &["2"]);
        for fase in [&mut inicial, &mut servidor, &mut cambios] {
            fase["comando_pruebas"] = "cargo test --offline".into();
        }
        let mut plan = leer(&serde_json::json!({"fases": [inicial, servidor, cambios], "dependencias": []}).to_string()).unwrap();
        let originales = plan.fases.clone();

        validar_con_contexto(&plan, &repo, None).unwrap();
        assert!(validar_o_reparar_con_contexto(&mut plan, &repo, None).unwrap().is_empty());
        assert_eq!(plan.fases, originales);
        std::fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn usa_el_cargo_toml_existente_sin_agregar_alcance_a_la_fase() {
        let repo = repo_vacio();
        std::fs::write(repo.join("Cargo.toml"), "").unwrap();
        let mut fase = fase("1", "backend", &["servidor/src/lib.rs"], &[]);
        fase["comando_pruebas"] = "cargo test --offline".into();
        fase["motivo_fase_unica"] = "Crear el servidor".into();
        let mut plan = leer(&serde_json::json!({"fases": [fase], "dependencias": []}).to_string()).unwrap();

        validar_con_contexto(&plan, &repo, None).unwrap();
        validar_o_reparar_con_contexto(&mut plan, &repo, None).unwrap();
        assert_eq!(plan.fases[0].archivos, ["servidor/src/lib.rs"]);
        std::fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn une_fases_por_id_y_anexa_solo_las_dependencias_nuevas() {
        let original = serde_json::json!({
            "fases": [{"id": 1, "detalle": "dato original"}, {"id": "dos", "datos": ["conservar"]}],
            "dependencias": [{"nombre": "zod", "version": "3"}]
        });
        let reemplazo = serde_json::json!({"id": "1", "detalle": "dato corregido"});
        let arreglo = serde_json::json!({
            "fases": [reemplazo],
            "dependencias_nuevas": [{"nombre": "vite", "version": "6"}]
        });
        let unido = unir_reintento(&original.to_string(), &arreglo.to_string()).unwrap();
        let unido = leer_json(&unido).unwrap();
        assert_eq!(unido["fases"][0], reemplazo);
        assert_eq!(unido["fases"][1], original["fases"][1]);
        assert_eq!(unido["dependencias"][0], original["dependencias"][0]);
        assert_eq!(unido["dependencias"][1], arreglo["dependencias_nuevas"][0]);
        for respuesta in [
            serde_json::json!({"fases": [{"id": 9}]}),
            serde_json::json!({"fases": [{"id": 1}, {"id": "1"}]}),
            original.clone(),
        ] {
            assert!(unir_reintento(&original.to_string(), &respuesta.to_string()).is_none());
        }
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
