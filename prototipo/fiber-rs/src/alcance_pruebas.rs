//! Ampliación controlada de alcance exclusivamente a archivos de prueba que fallan
//! y detección de pruebas relacionadas en la planificación de fases.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::planificacion_fases::FasePrevista;
use crate::scope_audit::{ruta_autorizada, ruta_relativa_valida, ruta_segura};

const MAX_ARCHIVOS_ESCANEO: usize = 400;
const MAX_BYTES_PRUEBA: u64 = 128 * 1024;

/// Comprueba si una ruta relativa corresponde a un archivo de prueba reconocido:
/// `tests/`, `__tests__/`, `test_*.py`, `*_test.*`, `*.test.*`, `*.spec.*`.
pub fn es_archivo_prueba(ruta: &str) -> bool {
    let normalizada = ruta.replace('\\', "/");
    if !ruta_relativa_valida(&normalizada) || normalizada.contains('*') || normalizada.contains('?') {
        return false;
    }
    if normalizada.ends_with('/') {
        return false;
    }
    let segmentos: Vec<&str> = normalizada.split('/').collect();
    if segmentos.iter().take(segmentos.len().saturating_sub(1)).any(|s| matches!(*s, "tests" | "__tests__")) {
        return true;
    }
    let Some(nombre) = segmentos.last().copied() else {
        return false;
    };
    let lower = nombre.to_ascii_lowercase();
    if lower.starts_with("test_") && lower.ends_with(".py") && lower.len() > "test_.py".len() {
        return true;
    }
    if let Some((stem, ext)) = lower.rsplit_once('.') {
        if !ext.is_empty() && stem.ends_with("_test") && stem.len() > "_test".len() {
            return true;
        }
    }
    for marca in [".test.", ".spec."] {
        if let Some(pos) = lower.find(marca) {
            if pos > 0 && pos + marca.len() < lower.len() {
                return true;
            }
        }
    }
    false
}

/// Mensaje estándar para historial y evidencia al autorizar actualizar una prueba fallida.
pub fn mensaje_autorizacion(ruta: &str) -> String {
    format!("Se autorizó actualizar {ruta} porque contradice el objetivo de la fase")
}

/// Devuelve los archivos de prueba presentes en `archivos`.
pub fn pruebas_modificadas(archivos: &[String]) -> Vec<String> {
    archivos.iter().filter(|r| es_archivo_prueba(r)).cloned().collect()
}

/// Extrae rutas de archivos de prueba existentes dentro de `repo` que aparecen en la salida
/// de pruebas fallidas y que todavía no están cubiertas por `alcance_actual` ni protegidas.
pub fn extraer_pruebas_fallidas(
    salida: &str,
    repo: &Path,
    alcance_actual: &[String],
    protegidos: &[String],
) -> Vec<String> {
    let repo_canon = fs::canonicalize(repo).ok();
    let mut encontradas = BTreeSet::new();
    for linea in salida.lines() {
        for token in linea.split(|c: char| c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | '"' | '\'' | ',' | ';')) {
            let Some(rel) = normalizar_candidato(token, repo, repo_canon.as_deref()) else {
                continue;
            };
            if !es_archivo_prueba(&rel) {
                continue;
            }
            if protegidos.iter().any(|p| p == &rel) || ruta_autorizada(&rel, alcance_actual) {
                continue;
            }
            if ruta_segura(repo, &rel).is_ok_and(|abs| abs.is_file()) {
                encontradas.insert(rel);
            }
        }
    }
    encontradas.into_iter().collect()
}

fn normalizar_candidato(token: &str, repo: &Path, repo_canon: Option<&Path>) -> Option<String> {
    let mut s = token.trim();
    if s.is_empty() {
        return None;
    }
    // Quitar sufijo pytest `::test_name`
    if let Some((antes, _)) = s.split_once("::") {
        s = antes;
    }
    // Quitar sufijos `:linea` o `:linea:col`
    while let Some((antes, despues)) = s.rsplit_once(':') {
        if !despues.is_empty() && despues.bytes().all(|b| b.is_ascii_digit()) {
            s = antes;
        } else {
            break;
        }
    }
    s = s.trim_end_matches(':');
    if let Some(sin_prefijo) = s.strip_prefix("./") {
        s = sin_prefijo;
    }
    if s.is_empty() {
        return None;
    }
    if s.starts_with('/') {
        let ruta = Path::new(s);
        let rel = ruta
            .strip_prefix(repo)
            .ok()
            .or_else(|| repo_canon.and_then(|canon| ruta.strip_prefix(canon).ok()))
            .or_else(|| {
                let canon = fs::canonicalize(ruta).ok()?;
                let base = repo_canon?;
                canon.strip_prefix(base).ok().map(Path::to_path_buf)
            }.as_deref().map(|_| Path::new("")));
        if let Some(rel) = rel {
            if !rel.as_os_str().is_empty() {
                return Some(rel.to_string_lossy().replace('\\', "/"));
            }
        }
        // Segundo intento seguro si el path original era un alias (ej. /var vs /private/var en macOS)
        if let (Some(base), Ok(canon)) = (repo_canon, fs::canonicalize(ruta)) {
            if let Ok(rel) = canon.strip_prefix(base) {
                return Some(rel.to_string_lossy().replace('\\', "/"));
            }
        }
        return None;
    }
    Some(s.replace('\\', "/"))
}

/// Cuando una fase reemplaza o integra archivos que una fase previa ya probó (o que pruebas
/// existentes en `repo` cubren), añade esas pruebas relacionadas a su alcance si no chocan
/// con fases paralelas ni con la separación frontend/backend.
pub fn incluir_pruebas_relacionadas(fases: &mut [FasePrevista], repo: Option<&Path>) {
    if fases.is_empty() {
        return;
    }
    let indices: HashMap<String, usize> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| (f.id.clone(), i))
        .collect();
    let deps: Vec<Vec<usize>> = fases
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let ids: Vec<&str> = f
                .depende_de
                .as_ref()
                .map(|d| d.iter().map(String::as_str).collect())
                .unwrap_or_else(|| if i == 0 { vec![] } else { vec![fases[i - 1].id.as_str()] });
            ids.into_iter().filter_map(|id| indices.get(id).copied()).collect()
        })
        .collect();
    let mut ancestros = vec![HashSet::new(); fases.len()];
    fn rec(i: usize, deps: &[Vec<usize>], cache: &mut [HashSet<usize>], visitando: &mut HashSet<usize>) {
        if !visitando.insert(i) { return; }
        for &d in &deps[i] {
            if cache[i].insert(d) {
                rec(d, deps, cache, visitando);
                let sub: Vec<usize> = cache[d].iter().copied().collect();
                cache[i].extend(sub);
            }
        }
        visitando.remove(&i);
    }
    let mut visitando = HashSet::new();
    for i in 0..fases.len() {
        rec(i, &deps, &mut ancestros, &mut visitando);
    }

    let pruebas_repo = repo.map(recolectar_pruebas_repo).unwrap_or_default();
    let originales: Vec<Vec<String>> = fases.iter().map(|f| f.archivos.clone()).collect();

    for i in 0..fases.len() {
        let mut candidatas = BTreeSet::new();
        let no_pruebas_i: Vec<&str> = originales[i]
            .iter()
            .map(String::as_str)
            .filter(|r| !es_archivo_prueba(r))
            .collect();

        // 1. Pruebas declaradas en fases ancestras cuyos archivos son tocados/reemplazados por esta fase
        for &dep in &ancestros[i] {
            let toca_mismo = fases[i].area == "integracion"
                || originales[dep]
                    .iter()
                    .filter(|r| !es_archivo_prueba(r))
                    .any(|prev| no_pruebas_i.iter().any(|act| solapan(prev, act)));
            if toca_mismo {
                for ruta in &originales[dep] {
                    if es_archivo_prueba(ruta) {
                        candidatas.insert(ruta.clone());
                    }
                }
            }
        }

        // 2. Pruebas existentes en el repositorio que referencian los archivos modificados por esta fase
        if !pruebas_repo.is_empty() && !no_pruebas_i.is_empty() {
            let marcas: Vec<String> = no_pruebas_i
                .iter()
                .filter_map(|r| {
                    let nombre = Path::new(r).file_name()?.to_str()?;
                    (nombre.len() >= 5).then(|| nombre.to_string())
                })
                .collect();
            if !marcas.is_empty() {
                for (ruta, contenido) in &pruebas_repo {
                    if marcas.iter().any(|m| contenido.contains(m.as_str())) {
                        candidatas.insert(ruta.clone());
                    }
                }
            }
        }

        for ruta in candidatas {
            if !es_archivo_prueba(&ruta) || !ruta_relativa_valida(&ruta) {
                continue;
            }
            if fases[i].archivos.iter().any(|a| solapan(a, &ruta)) {
                continue;
            }
            if viola_area(&fases[i].area, &ruta) {
                continue;
            }
            // Tanto las fases paralelas como los lotes de datos necesitan archivos propios.
            let choca_alcance = fases.iter().enumerate().any(|(j, otra)| {
                if j == i { return false; }
                if fases[i].lote_datos.is_some() && otra.lote_datos.is_some() {
                    return ruta_autorizada(&ruta, &otra.archivos);
                }
                !ancestros[i].contains(&j) && !ancestros[j].contains(&i)
                    && otra.archivos.iter().any(|a| solapan(a, &ruta))
            });
            if choca_alcance {
                continue;
            }
            fases[i].archivos.push(ruta);
        }
        fases[i].archivos.sort();
        fases[i].archivos.dedup();
    }
}

fn solapan(a: &str, b: &str) -> bool {
    a == b || (a.ends_with('/') && b.starts_with(a)) || (b.ends_with('/') && a.starts_with(b))
}

fn viola_area(area_fase: &str, ruta: &str) -> bool {
    let primera = ruta.split('/').next().unwrap_or("");
    let ext = Path::new(ruta).extension().and_then(|s| s.to_str());
    let es_backend = matches!(primera, "api" | "backend" | "server" | "migrations") || ruta.ends_with(".sql");
    let es_frontend = matches!(primera, "frontend") || matches!(ext, Some("html" | "css" | "svelte" | "vue" | "jsx" | "tsx"));
    (area_fase == "backend" && es_frontend) || (area_fase == "frontend" && es_backend)
}

fn recolectar_pruebas_repo(repo: &Path) -> Vec<(String, String)> {
    let mut salida = Vec::new();
    let mut pendientes = vec![repo.to_path_buf()];
    let mut visitados = 0usize;
    while let Some(dir) = pendientes.pop() {
        let Ok(entradas) = fs::read_dir(&dir) else { continue };
        for entrada in entradas.flatten() {
            if visitados >= MAX_ARCHIVOS_ESCANEO {
                return salida;
            }
            let ruta = entrada.path();
            let Ok(tipo) = entrada.file_type() else { continue };
            if tipo.is_symlink() {
                continue;
            }
            let nombre = entrada.file_name();
            let nombre = nombre.to_string_lossy();
            if tipo.is_dir() {
                if matches!(nombre.as_ref(), ".git" | "node_modules" | "target" | ".venv" | "venv" | "dist" | "build" | "__pycache__") {
                    continue;
                }
                pendientes.push(ruta);
            } else if tipo.is_file() {
                visitados += 1;
                let Ok(rel) = ruta.strip_prefix(repo) else { continue };
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                if !es_archivo_prueba(&rel_str) {
                    continue;
                }
                if fs::metadata(&ruta).is_ok_and(|m| m.len() <= MAX_BYTES_PRUEBA) {
                    if let Ok(contenido) = fs::read_to_string(&ruta) {
                        salida.push((rel_str, contenido));
                    }
                }
            }
        }
    }
    salida
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clasifica_archivos_de_prueba_y_rechaza_produccion() {
        for ok in [
            "tests/test_frontend_contract.py",
            "backend/tests/api.py",
            "src/__tests__/app.ts",
            "test_campaign.py",
            "pkg/handler_test.go",
            "frontend/src/App.test.tsx",
            "frontend/src/App.spec.ts",
        ] {
            assert!(es_archivo_prueba(ok), "debió ser prueba: {ok}");
        }
        for no in [
            "frontend/src/main.tsx",
            "backend/app.py",
            "package.json",
            "../tests/test_escape.py",
            "/etc/passwd",
            "tests/",
            "tests/*.py",
        ] {
            assert!(!es_archivo_prueba(no), "no debió ser prueba: {no}");
        }
    }

    #[test]
    fn extrae_solo_pruebas_existentes_dentro_del_repo() {
        let dir = std::env::temp_dir().join(format!("alcance-pruebas-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("tests")).unwrap();
        fs::create_dir_all(dir.join("frontend/src")).unwrap();
        fs::write(dir.join("tests/test_frontend_contract.py"), "assert True").unwrap();
        fs::write(dir.join("frontend/src/main.tsx"), "export {}").unwrap();

        let salida = format!(
            "FAILED tests/test_frontend_contract.py::test_entry_point_mounts_app_with_port\n\
             ERROR frontend/src/main.tsx:10:5\n\
             FAILED ../fuera/tests/test_otro.py::test_x\n\
             FAILED /etc/passwd:1\n\
             FAILED tests/no_existe_test.py::test_y"
        );
        let encontradas = extraer_pruebas_fallidas(&salida, &dir, &["frontend/src/main.tsx".into()], &[]);
        assert_eq!(encontradas, vec!["tests/test_frontend_contract.py"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn amplia_alcance_en_reparacion_y_la_fase_se_verifica_e_integra() {
        use crate::autonomia::paso;
        use crate::evidence::EvidenciaCorrida;
        use crate::misiones_activas::MisionesActivas;
        use crate::mission::{ManifiestoMision, VeredictoAuditoria};
        use crate::mission_orchestration::{
            ejecutar_mision_s0, PlanSupervisor, ProveedorMision, RespuestaAuditor,
            ResultadoPruebasAisladas, SalidaImplementador,
        };
        use crate::objetivos::{EstadoTarea, Modo, NuevoObjetivo, Politica, TareaInput, Variante};
        use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
        use crate::runner::EjecutorMision;
        use serde_json::json;
        use std::collections::BTreeMap;
        use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering}, Arc, Mutex};

        let raiz = std::env::temp_dir().join(format!("alcance-e2e-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo");
        let data = raiz.join("data");
        fs::create_dir_all(repo.join("frontend/src")).unwrap();
        fs::create_dir_all(repo.join("tests")).unwrap();
        fs::write(repo.join("frontend/src/main.tsx"), "createInMemoryCampaignPort()\n").unwrap();
        fs::write(repo.join("tests/test_frontend_contract.py"), "assert 'createInMemoryCampaignPort(' in main_tsx\n").unwrap();
        crate::safe_git::git_seguro(&repo, &["init", "-b", "main"]).unwrap();
        crate::safe_git::git_seguro(&repo, &["config", "user.email", "test@local"]).unwrap();
        crate::safe_git::git_seguro(&repo, &["config", "user.name", "Test"]).unwrap();
        crate::safe_git::git_seguro(&repo, &["add", "-A"]).unwrap();
        crate::safe_git::git_seguro(&repo, &["commit", "-m", "base"]).unwrap();
        let base = crate::safe_git::head_sha(&repo).unwrap();

        struct ProveedorSimulado {
            repo: std::path::PathBuf,
            ciclos_impl: AtomicU32,
            ampliados: Mutex<Vec<String>>,
            instrucciones_recibidas: Mutex<Vec<String>>,
        }
        impl ProveedorMision for ProveedorSimulado {
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
                let mut m = BTreeMap::new();
                m.insert("impl".into(), "Cambiar main.tsx a createHttpCampaignPort()".into());
                Ok(PlanSupervisor { instrucciones_por_agente: m })
            }
            fn implementar(&self, asig: &crate::mission::AsignacionMision, _: &str, instr: &str, _: u32) -> Result<SalidaImplementador, String> {
                let vez = self.ciclos_impl.fetch_add(1, Ordering::SeqCst);
                self.instrucciones_recibidas.lock().unwrap().push(instr.to_string());
                if vez == 0 {
                    fs::write(self.repo.join("frontend/src/main.tsx"), "createHttpCampaignPort()\n").unwrap();
                    Ok(SalidaImplementador { archivos_modificados: vec!["frontend/src/main.tsx".into()], exit_code: 0 })
                } else {
                    assert!(asig.write_scope.contains(&"tests/test_frontend_contract.py".to_string()));
                    fs::write(self.repo.join("tests/test_frontend_contract.py"), "assert 'createHttpCampaignPort(' in main_tsx\n").unwrap();
                    Ok(SalidaImplementador { archivos_modificados: vec!["tests/test_frontend_contract.py".into()], exit_code: 0 })
                }
            }
            fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
                let main = fs::read_to_string(self.repo.join("frontend/src/main.tsx")).unwrap();
                let test = fs::read_to_string(self.repo.join("tests/test_frontend_contract.py")).unwrap();
                let ok = main.contains("createHttpCampaignPort(") && test.contains("createHttpCampaignPort(");
                if ok {
                    Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 passed".into() })
                } else {
                    Ok(ResultadoPruebasAisladas {
                        ok: false,
                        passed: 0,
                        failed: 1,
                        output: "FAILED tests/test_frontend_contract.py::test_entry_point_mounts_app_with_port\nAssertionError: expected createInMemoryCampaignPort(".into(),
                    })
                }
            }
            fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
                Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
            }
            fn ampliar_alcance_pruebas(&self, archivos: &[String]) {
                self.ampliados.lock().unwrap().extend(archivos.iter().cloned());
            }
        }

        struct EjecutorSimulado;
        impl EjecutorMision for EjecutorSimulado {
            fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
                Err("usar manifiesto".into())
            }
            fn ejecutar_manifiesto(&self, manifiesto: &ManifiestoMision, run_id: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
                let prov = ProveedorSimulado {
                    repo: std::path::PathBuf::from(&manifiesto.project.repo),
                    ciclos_impl: AtomicU32::new(0),
                    ampliados: Mutex::new(vec![]),
                    instrucciones_recibidas: Mutex::new(vec![]),
                };
                let res = ejecutar_mision_s0(manifiesto, &prov);
                assert_eq!(prov.ampliados.lock().unwrap().as_slice(), &["tests/test_frontend_contract.py"]);
                let segunda_instr = &prov.instrucciones_recibidas.lock().unwrap()[1];
                assert!(segunda_instr.contains("tests/test_frontend_contract.py"));
                assert!(segunda_instr.contains("sin borrarlos ni debilitarlos"));
                Ok(EvidenciaCorrida {
                    run_id: run_id.into(),
                    project_id: manifiesto.project.id.clone(),
                    mode: "mission".into(),
                    status: res.status,
                    objective: manifiesto.objective.clone(),
                    changed_files: res.changed_files,
                    provider_invocations: res.provider_invocations,
                    receipts: vec![],
                    audit_verdict: res.audit_verdict.map(|v| format!("{v:?}").to_ascii_uppercase()),
                    reason: Some(res.reason),
                    error: res.error,
                    extra: json!({
                        "alcance_pruebas_ampliado": res.pruebas_autorizadas,
                        "test_output": res.test_output,
                    }),
                    file_diffs: vec![],
                    before_capture_id: None,
                    after_capture_id: None,
                })
            }
        }

        let mut store = JsonObjetivosStore::abrir(&data).unwrap();
        let mut objetivo = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: uuid::Uuid::new_v4().to_string(),
            titulo: "Conectar frontend".into(),
            politica: Politica {
                permisos: Some(crate::permisos::ModoPermisos::Medio),
                modo: Modo::AutonomoControlado,
                intentos_por_agente: 2,
                intentos_totales: 2,
                sustituciones: 0,
                estancamiento: 2,
                ..Politica::default()
            },
            tareas: vec![TareaInput {
                id: "fase-4".into(),
                criterio: "Conectar React con FastAPI".into(),
                depende_de: vec![],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: json!({
                        "schema": "orchestor.mission/v1",
                        "project": { "id": "p1", "repo": repo, "base_commit": base, "test_command": "pytest" },
                        "objective": "Conectar React con FastAPI",
                        "assignments": [{ "id": "impl", "agent": "codex", "write_scope": ["frontend/src/main.tsx"] }],
                        "authorized_files": ["frontend/src/main.tsx"],
                        "budget": { "max_provider_invocations": 10, "max_repairs": 3 }
                    }),
                }],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        }
        .construir();
        objetivo.pausado = false;
        store.crear(&objetivo).unwrap();

        let misiones = MisionesActivas::nueva(1);
        paso(&mut store, &EjecutorSimulado, &data, &misiones).unwrap();
        // Segundo paso para que integrar_pendientes integre la rama verificada
        paso(&mut store, &EjecutorSimulado, &data, &misiones).unwrap();

        let final_obj = store.obtener(&objetivo.id).unwrap();
        assert_eq!(final_obj.tareas[0].estado, EstadoTarea::Verificada);
        assert!(final_obj.tareas[0].integrada_en.is_some(), "La fase debe quedar integrada");
        assert!(final_obj.avisos.contains(&mensaje_autorizacion("tests/test_frontend_contract.py")));
        assert!(fs::read_to_string(repo.join("tests/test_frontend_contract.py")).unwrap().contains("createHttpCampaignPort("));

        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn planificacion_incluye_pruebas_relacionadas_de_fase_previa() {
        let mut fases = crate::planificacion_fases::validar_fases(r#"[
            {"id":"f3","titulo":"Frontend","area":"frontend","detalle":"UI","archivos":["frontend/src/main.tsx","tests/test_frontend_contract.py"]},
            {"id":"f4","titulo":"Integración","area":"integracion","detalle":"Conectar","depende_de":["f3"],"archivos":["frontend/src/main.tsx"]}
        ]"#).unwrap();
        assert!(fases[1].archivos.contains(&"tests/test_frontend_contract.py".to_string()));
        incluir_pruebas_relacionadas(&mut fases, None);
        assert_eq!(fases[1].archivos.iter().filter(|a| a.as_str() == "tests/test_frontend_contract.py").count(), 1);
    }

    #[test]
    fn planificacion_no_reparte_una_prueba_compartida_entre_lotes() {
        let repo = std::env::temp_dir().join(format!("lotes-pruebas-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(repo.join("tests")).unwrap();
        let prueba = "tests/lotes.test.ts";
        fs::write(repo.join(prueba), "// Revisa lote-1.json y lote-2.json").unwrap();
        let mut fases = crate::planificacion_fases::validar_fases(r#"[
            {"id":"l1","titulo":"Lote 1","area":"datos","detalle":"Fichas","archivos":["datos/lote-1.json"],
             "lote_datos":{"serie":"fichas","desde":1,"hasta":8,"total":10,"bytes_estimados":80000}},
            {"id":"l2","titulo":"Lote 2","area":"datos","detalle":"Fichas","archivos":["datos/lote-2.json"],
             "lote_datos":{"serie":"fichas","desde":9,"hasta":10,"total":10,"bytes_estimados":20000}}
        ]"#).unwrap();
        incluir_pruebas_relacionadas(&mut fases, Some(&repo));
        fs::remove_dir_all(repo).unwrap();
        assert!(fases[0].archivos.iter().any(|ruta| ruta == prueba));
        assert!(fases[1].archivos.iter().all(|ruta| ruta != prueba));
        crate::objetivo_fases::validar_lotes(&fases).unwrap();
    }

    #[test]
    fn estricto_amplia_solo_prueba_fallida_para_el_siguiente_intento() {
        use crate::evidence::EvidenciaCorrida;
        use crate::objetivos::{EstadoTarea, Modo, NuevoObjetivo, Politica, TareaInput, Variante};
        use serde_json::json;

        let dir = std::env::temp_dir().join(format!("estricto-pruebas-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("tests")).unwrap();
        fs::create_dir_all(dir.join("frontend/src")).unwrap();
        fs::write(dir.join("tests/test_frontend_contract.py"), "assert False\n").unwrap();
        fs::write(dir.join("frontend/src/main.tsx"), "export {}\n").unwrap();
        fs::write(dir.join("frontend/src/otro.tsx"), "export {}\n").unwrap();

        let mut o = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: uuid::Uuid::new_v4().to_string(),
            titulo: "Estricto".into(),
            politica: Politica {
                permisos: Some(crate::permisos::ModoPermisos::Estricto),
                modo: Modo::Supervisado,
                intentos_por_agente: 2,
                intentos_totales: 2,
                sustituciones: 0,
                estancamiento: 2,
                ..Politica::default()
            },
            tareas: vec![TareaInput {
                id: "fase-4".into(),
                criterio: "Conectar".into(),
                depende_de: vec![],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: json!({
                        "schema": "orchestor.mission/v1",
                        "project": { "id": "p1", "repo": dir, "base_commit": "a".repeat(40), "test_command": "pytest" },
                        "objective": "Conectar",
                        "assignments": [{ "id": "impl", "agent": "codex", "write_scope": ["frontend/src/main.tsx"] }],
                        "authorized_files": ["frontend/src/main.tsx"],
                        "budget": { "max_provider_invocations": 3, "max_repairs": 0 }
                    }),
                }],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        }
        .construir();
        o.pausado = false;
        o.tareas[0].estado = EstadoTarea::EnCurso;
        o.tareas[0].intentos = 1;
        o.tareas[0].intentos_agente = 1;

        let ev = EvidenciaCorrida {
            run_id: "r1".into(),
            project_id: "p1".into(),
            mode: "mission".into(),
            status: "FAILED".into(),
            objective: "Conectar".into(),
            changed_files: vec!["frontend/src/main.tsx".into()],
            provider_invocations: 2,
            receipts: vec![],
            audit_verdict: None,
            reason: Some(crate::mission_orchestration::FALLO_PRUEBAS.into()),
            error: Some(crate::mission_orchestration::MOTIVO_FALLO_PRUEBAS.into()),
            extra: json!({
                "test_output": "FAILED tests/test_frontend_contract.py::test_entry\nERROR frontend/src/otro.tsx:1\nFAILED ../fuera/test_x.py::test_y"
            }),
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
        };

        assert!(crate::autonomia::intento::resolver_fallo_pruebas(&mut o, 0, &ev));
        assert_eq!(o.tareas[0].estado, EstadoTarea::Pendiente);
        let m: crate::mission::ManifiestoMision =
            serde_json::from_value(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
        assert_eq!(m.authorized_files, vec!["frontend/src/main.tsx", "tests/test_frontend_contract.py"]);
        assert_eq!(m.assignments[0].write_scope, vec!["frontend/src/main.tsx", "tests/test_frontend_contract.py"]);
        assert!(o.avisos.contains(&mensaje_autorizacion("tests/test_frontend_contract.py")));

        let _ = fs::remove_dir_all(&dir);
    }
}
