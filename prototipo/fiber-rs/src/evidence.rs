//! Lectura y escritura de evidencia por corrida (`evidence/<run_id>.json`).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub fn es_basura_del_sistema(ruta: &str) -> bool {
    crate::contratos::es_reservado(ruta)
        || Path::new(ruta).file_name().is_some_and(|nombre| nombre == ".DS_Store")
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReciboInvocacion {
    pub agent: String,
    pub role: String,
    pub executable: String,
    pub exit_code: i32,
    pub termination: String,
    /// Inicio y fin de la invocación, en milisegundos desde que empezó la corrida (evidencia nueva).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uso: Option<crate::provider_usage::UsoProveedor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modelo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fecha_ms: Option<u64>,
}

/// Invocación que está corriendo en este momento.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct InvocacionActiva {
    pub agent: String,
    pub role: String,
    pub start_ms: u64,
}

/// Estado en vivo de una corrida, compartido entre el proveedor que ejecuta y quien lo consulta.
#[derive(Clone)]
pub struct VivoCorrida {
    pub t0: std::time::Instant,
    pub recibos: std::sync::Arc<std::sync::Mutex<Vec<ReciboInvocacion>>>,
    pub activa: std::sync::Arc<std::sync::Mutex<Option<InvocacionActiva>>>,
}

impl VivoCorrida {
    pub fn nuevo() -> Self {
        Self { t0: std::time::Instant::now(), recibos: Default::default(), activa: Default::default() }
    }

    pub fn instantanea(&self) -> Value {
        serde_json::json!({
            "elapsed_ms": self.t0.elapsed().as_millis() as u64,
            "receipts": self.recibos.lock().map(|g| g.clone()).unwrap_or_default(),
            "active": self.activa.lock().ok().and_then(|g| g.clone()),
        })
    }
}

impl Default for VivoCorrida {
    fn default() -> Self { Self::nuevo() }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiffArchivo {
    pub path: String,
    pub added_lines: u64,
    pub removed_lines: u64,
    pub patch: String,
    pub truncated: bool,
}

fn separar_parches_git(salida: &str) -> std::collections::HashMap<String, String> {
    let mut mapa = std::collections::HashMap::new();
    let mut inicio: Option<usize> = None;
    let mut offset = 0;
    for linea in salida.split_inclusive('\n') {
        if linea.starts_with("diff --git ") {
            if let Some(prev) = inicio {
                registrar_parche(&mut mapa, &salida[prev..offset]);
            }
            inicio = Some(offset);
        }
        offset += linea.len();
    }
    if let Some(prev) = inicio {
        registrar_parche(&mut mapa, &salida[prev..]);
    }
    mapa
}

fn registrar_parche(mapa: &mut std::collections::HashMap<String, String>, bloque: &str) {
    let cabecera = bloque.lines().next().unwrap_or_default();
    let Some(resto) = cabecera.strip_prefix("diff --git ") else { return; };
    if resto.len() >= 5 && (resto.len() - 5) % 2 == 0 {
        let mitad = (resto.len() - 5) / 2;
        if resto.starts_with("a/")
            && resto.as_bytes().get(2 + mitad..5 + mitad) == Some(b" b/")
            && &resto[2..2 + mitad] == &resto[5 + mitad..]
        {
            mapa.insert(resto[2..2 + mitad].to_string(), bloque.to_string());
        }
    }
}

fn diff_fase_filtrado(repo: &Path, base: &str, autorizados: Option<&[String]>) -> Result<Vec<DiffArchivo>, String> {
    use crate::safe_git::{es_sha_git, git_seguro, git_seguro_crudo_con_indice};
    if !es_sha_git(base) { return Err("Base Git inválida".into()); }
    let git_dir = git_seguro(repo, &["rev-parse", "--git-path", "index"])?;
    let indice_real = if Path::new(&git_dir).is_absolute() { PathBuf::from(git_dir) } else { repo.join(git_dir) };
    let indice_temporal = std::env::temp_dir().join(format!("fiber-index-{}", Uuid::new_v4()));
    if indice_real.exists() { std::fs::copy(&indice_real, &indice_temporal).map_err(|e| format!("No se pudo copiar el índice Git: {e}"))?; }
    else { std::fs::File::create(&indice_temporal).map_err(|e| format!("No se pudo crear índice temporal: {e}"))?; }
    let resultado = (|| {
        let sin_seguir = git_seguro_crudo_con_indice(repo, &["ls-files", "--others", "--exclude-standard", "-z"], Some(&indice_temporal))?;
        let nuevos: Vec<&str> = sin_seguir
            .split_terminator('\0')
            .filter(|path| !es_basura_del_sistema(path) && autorizados.map_or(true, |a| crate::scope_audit::ruta_autorizada(path, a)))
            .collect();
        for bloque in nuevos.chunks(200) {
            let mut args = Vec::with_capacity(bloque.len() + 3);
            args.extend(["add", "-N", "--"]);
            args.extend(bloque.iter().copied());
            git_seguro_crudo_con_indice(repo, &args, Some(&indice_temporal))?;
        }
        let stats = git_seguro_crudo_con_indice(repo, &["diff", "--no-renames", "--numstat", "-z", base, "--"], Some(&indice_temporal))?;
        let mut filas: Vec<(&str, u64, u64)> = Vec::new();
        for row in stats.split_terminator('\0') {
            let mut parts = row.splitn(3, '\t');
            let added = parts.next().unwrap_or_default();
            let removed = parts.next().unwrap_or_default();
            let path = parts.next().ok_or("Diff Git inválido")?;
            if path.is_empty() { return Err("Ruta de diff vacía".into()); }
            if es_basura_del_sistema(path) || !autorizados.map_or(true, |a| crate::scope_audit::ruta_autorizada(path, a)) { continue; }
            filas.push((path, added.parse().unwrap_or(0), removed.parse().unwrap_or(0)));
        }
        let mut diffs = Vec::with_capacity(filas.len());
        for bloque in filas.chunks(200) {
            let mut args = Vec::with_capacity(bloque.len() + 8);
            args.extend(["-c", "core.quotePath=false", "diff", "--no-renames", "--no-ext-diff", "--unified=3", base, "--"]);
            args.extend(bloque.iter().map(|(path, _, _)| *path));
            let combinado = git_seguro_crudo_con_indice(repo, &args, Some(&indice_temporal))?;
            let mut parches = separar_parches_git(&combinado);
            for &(path, added_lines, removed_lines) in bloque {
                let crudo = match parches.remove(path) {
                    Some(p) => p,
                    None => git_seguro_crudo_con_indice(repo, &["diff", "--no-renames", "--no-ext-diff", "--unified=3", base, "--", path], Some(&indice_temporal))?,
                };
                // Redactar antes de truncar: un corte no debe dejar media clave.
                let patch = crate::secretos::redactar(&crudo);
                let limit = 32 * 1024;
                let truncated = patch.len() > limit;
                let mut cut = patch.len().min(limit);
                // Preserve UTF-8 boundaries on the declared Rust 1.90 toolchain.
                while !patch.is_char_boundary(cut) { cut -= 1; }
                diffs.push(DiffArchivo {
                    path: crate::secretos::redactar(path),
                    added_lines,
                    removed_lines,
                    patch: patch[..cut].into(),
                    truncated,
                });
            }
        }
        Ok(diffs)
    })();
    let _ = std::fs::remove_file(indice_temporal);
    resultado
}

/// Compara el candidato de la misión con su commit inicial; los archivos nuevos
/// se marcan intent-to-add para que aparezcan en el diff sin crear un commit.
pub fn diff_fase(repo: &Path, base: &str) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_filtrado(repo, base, None)
}

/// Diff acotado para el auditor; excluye del índice temporal y del resultado las rutas no autorizadas.
pub fn diff_fase_autorizado(repo: &Path, base: &str, autorizados: &[String]) -> Result<Vec<DiffArchivo>, String> {
    diff_fase_filtrado(repo, base, Some(autorizados))
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EvidenciaCorrida {
    #[serde(default)]
    pub file_diffs: Vec<DiffArchivo>,
    #[serde(default)]
    pub before_capture_id: Option<String>,
    #[serde(default)]
    pub after_capture_id: Option<String>,
    pub run_id: String,
    pub project_id: String,
    pub mode: String,
    pub status: String,
    pub objective: String,
    pub changed_files: Vec<String>,
    pub provider_invocations: u32,
    pub receipts: Vec<ReciboInvocacion>,
    #[serde(default)]
    pub audit_verdict: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub extra: Value,
}

pub fn ruta_evidencia(data_dir: &Path, run_id: &str) -> PathBuf {
    data_dir.join("evidence").join(format!("{run_id}.json"))
}

pub fn guardar_evidencia(data_dir: &Path, ev: &EvidenciaCorrida) -> Result<PathBuf, String> {
    let ruta = ruta_evidencia(data_dir, &ev.run_id);
    if let Some(padre) = ruta.parent() {
        crate::datos_locales::crear_directorio(padre)
            .map_err(|e| format!("EVIDENCE_MKDIR: no se pudo crear carpeta de evidencia: {e}"))?;
    }
    let mut seguro = serde_json::to_value(ev).map_err(|e| format!("EVIDENCE_SERIALIZE: {e}"))?;
    crate::secretos::redactar_json(&mut seguro);
    let json = serde_json::to_string_pretty(&seguro)
        .map_err(|e| format!("EVIDENCE_SERIALIZE: {e}"))?;
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(&ruta, json.as_bytes())
        .map_err(|e| format!("EVIDENCE_WRITE: no se pudo escribir evidencia: {e}"))?;
    Ok(ruta)
}

pub fn leer_evidencia(data_dir: &Path, run_id: &str) -> Result<EvidenciaCorrida, String> {
    let ruta = ruta_evidencia(data_dir, run_id);
    let texto = std::fs::read_to_string(&ruta)
        .map_err(|e| format!("EVIDENCE_READ: no se pudo leer evidencia: {e}"))?;
    serde_json::from_str(&texto).map_err(|e| format!("EVIDENCE_PARSE: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn diff_real_y_limite_con_repo_temporal() {
        let dir = std::env::temp_dir().join(format!("fiber-diff-{}", Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::write(dir.join("nuevo.txt"), "uno\ndos\n").unwrap();
        let indice = dir.join(".git/index");
        let antes = std::fs::read(&indice).unwrap();
        let diff = diff_fase(&dir, &base).unwrap();
        assert_eq!(std::fs::read(&indice).unwrap(), antes);
        assert_eq!(diff[0].path, "nuevo.txt");
        assert_eq!((diff[0].added_lines, diff[0].removed_lines), (2, 0));
        assert!(diff[0].patch.contains("+uno"));
        std::fs::write(dir.join("nuevo.txt"), "x\n".repeat(12000)).unwrap();
        let grande = diff_fase(&dir, &base).unwrap();
        assert!(grande[0].truncated);
        assert!(grande[0].patch.len() <= 32 * 1024);
        for offset in 0..4 {
            let unicode = format!("{}{}", " ".repeat(offset), "🦫\n".repeat(12000));
            std::fs::write(dir.join("nuevo.txt"), unicode).unwrap();
            let diff = diff_fase(&dir, &base).unwrap();
            assert!(diff[0].truncated);
            assert!((32 * 1024 - 3..=32 * 1024).contains(&diff[0].patch.len()));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn diff_autorizado_incluye_untracked_y_no_expone_otro_archivo() {
        let dir = std::env::temp_dir().join(format!("fiber-diff-scope-{}", Uuid::new_v4()));
        let base = crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("tests")).unwrap();
        std::fs::write(dir.join("tests/nuevo.py"), "assert True\n").unwrap();
        std::fs::write(dir.join("privado.txt"), "secreto\n").unwrap();
        let indice = std::fs::read(dir.join(".git/index")).unwrap();
        let scope = vec!["tests/**".into()];
        let diff = diff_fase_autorizado(&dir, &base, &scope).unwrap();
        assert_eq!(diff.len(), 1);
        assert_eq!(diff[0].path, "tests/nuevo.py");
        assert!(diff[0].patch.contains("assert True"));
        assert_eq!(std::fs::read(dir.join(".git/index")).unwrap(), indice);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn identifica_ds_store_en_cualquier_directorio() {
        assert!(es_basura_del_sistema(".DS_Store"));
        assert!(es_basura_del_sistema("carpeta/anidada/.DS_Store"));
        assert!(!es_basura_del_sistema("carpeta/DS_Store"));
        assert!(!es_basura_del_sistema("carpeta/.DS_Store.txt"));
    }

    #[test]
    fn evidencia_antigua_lee_campos_nuevos_vacios() {
        let mut old = serde_json::json!({"run_id":"x","project_id":"p","mode":"mission","status":"FAILED","objective":"o","changed_files":[],"provider_invocations":0,"receipts":[]});
        let ev: EvidenciaCorrida = serde_json::from_value(old.take()).unwrap();
        assert!(ev.file_diffs.is_empty());
        assert!(ev.before_capture_id.is_none());
        assert!(ev.reason.is_none());
        let recibo: ReciboInvocacion = serde_json::from_value(serde_json::json!({"agent":"codex","role":"implementer","executable":"codex","exit_code":0,"termination":"CONFIRMED"})).unwrap();
        assert!(recibo.uso.is_none());
    }

    #[test]
    fn vivo_corrida_expone_recibos_y_la_invocacion_activa() {
        let vivo = VivoCorrida::nuevo();
        assert!(vivo.instantanea()["active"].is_null());
        *vivo.activa.lock().unwrap() = Some(InvocacionActiva { agent: "codex".into(), role: "implementer".into(), start_ms: 5 });
        vivo.recibos.lock().unwrap().push(ReciboInvocacion {
            agent: "claude".into(), role: "supervisor".into(), executable: "claude".into(),
            exit_code: 0, termination: "CONFIRMED".into(), start_ms: Some(0), end_ms: Some(4),
            uso: None, modelo: None, fecha_ms: None,
        });
        let v = vivo.instantanea();
        assert_eq!(v["active"]["agent"], "codex");
        assert_eq!(v["receipts"][0]["end_ms"], 4);
    }

    #[test]
    fn guarda_y_lee_evidencia_json_con_mismo_formato() {
        let dir = std::env::temp_dir().join(format!("fiber-rs-ev-{}", Uuid::new_v4()));
        let ev = EvidenciaCorrida {
            file_diffs: vec![], before_capture_id: None, after_capture_id: None,
            run_id: "run-prueba-1".into(),
            project_id: "project-1".into(),
            mode: "mission".into(),
            status: "VERIFIED".into(),
            objective: "Objetivo de prueba".into(),
            changed_files: vec!["src/a.js".into()],
            provider_invocations: 4,
            receipts: vec![ReciboInvocacion {
                agent: "codex".into(),
                role: "implementer".into(),
                executable: "fake-codex".into(),
                exit_code: 0,
                termination: "CONFIRMED".into(),
                start_ms: None,
                end_ms: None,
                uso: None, modelo: None, fecha_ms: None,
            }],
            audit_verdict: Some("PASS".into()),
            reason: None,
            error: None,
            extra: json!({}),
        };

        let ruta = guardar_evidencia(&dir, &ev).unwrap();
        assert!(ruta.exists());
        let leida = leer_evidencia(&dir, "run-prueba-1").unwrap();
        assert_eq!(leida, ev);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
