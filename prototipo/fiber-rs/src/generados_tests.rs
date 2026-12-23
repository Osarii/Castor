use super::*;
use crate::evidence::SnapshotAuditoria;
use crate::fase_silencio::{conservar, retomar};
use crate::fases_git::FaseWorktree;
use crate::mission::ManifiestoMision;
use crate::safe_git::{archivos_modificados, git_seguro, head_sha, inicializar_repo_desechable};
use std::{fs, path::PathBuf};

const ESQUEMAS: [&str; 4] = ["acl-manifests", "capabilities", "desktop-schema", "macOS-schema"];

fn escribir(repo: &Path, ruta: &str, contenido: &str) {
    let archivo = repo.join(ruta);
    fs::create_dir_all(archivo.parent().unwrap()).unwrap();
    fs::write(archivo, contenido).unwrap();
}

fn escribir_esquemas(repo: &Path, contenido: &str) {
    for e in ESQUEMAS { escribir(repo, &format!("src-tauri/gen/schemas/{e}.json"), contenido); }
}

struct Caso { raiz: PathBuf, repo: PathBuf, data: PathBuf, base: String }

impl Caso {
    fn nuevo(archivos: &[(&str, &str)]) -> Self {
        let raiz = std::env::temp_dir().join(format!("generados-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo");
        inicializar_repo_desechable(&repo).unwrap();
        for (ruta, contenido) in archivos { escribir(&repo, ruta, contenido); }
        git_seguro(&repo, &["add", "-A"]).unwrap();
        git_seguro(&repo, &["commit", "--allow-empty", "-m", "base"]).unwrap();
        let base = head_sha(&repo).unwrap();
        Self { data: raiz.join("data"), raiz, repo, base }
    }

    fn capturar(&self, alcance: &[&str]) -> Result<Vec<String>, String> {
        let alcance: Vec<_> = alcance.iter().map(|a| a.to_string()).collect();
        SnapshotAuditoria::capturar(&self.repo, &self.base, &alcance)
            .map(|(_, diffs)| diffs.into_iter().map(|d| d.path).collect())
    }

    fn manifiesto(&self, alcance: &[&str]) -> ManifiestoMision {
        serde_json::from_value(serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p","repo":self.repo,"base_commit":self.base},
            "objective":"app", "assignments":[], "authorized_files":alcance
        })).unwrap()
    }
}

impl Drop for Caso {
    fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); }
}

#[test]
fn solo_reconoce_la_carpeta_exacta_de_esquemas_de_tauri() {
    for ruta in ["src-tauri/gen/schemas/x.json", "apps/web/src-tauri/gen/schemas/macOS-schema.json", "src-tauri/gen/schemas/sub/x.json"] {
        assert!(es_ruta_generada(ruta), "{ruta}");
        assert!(!sin_autorizar(ruta, &["**".into()]), "{ruta}");
    }
    for ruta in ["src-tauri/gen/otra.rs", "gen/schemas/x.json", "src-tauri/gen/schemas", "src-tauri/gen/schemas/",
        "src-tauri/gen/schemas/../../src/lib.rs", "../src-tauri/gen/schemas/x.json", "/src-tauri/gen/schemas/x.json",
        "src-tauri/gen/schemas\\x.json", "SRC-TAURI/gen/schemas/x.json", "src-tauri/Gen/schemas/x.json",
        "src-tauri/gen/schemas2/x.json", "mi-src-tauri/gen/schemas/x.json", "src-tauri/./gen/schemas/x.json",
        "src-tauri/gen/schemas/.env", "dist/assets/index.js", "docs/ENCARGO.md", "nuevo.txt"] {
        assert!(!es_ruta_generada(ruta), "{ruta}");
    }
}

#[test]
fn los_esquemas_no_frenan_ni_entran_en_el_diff_si_no_estan_autorizados() {
    let caso = Caso::nuevo(&[("app.txt", "base")]);
    escribir(&caso.repo, "app.txt", "agente");
    escribir_esquemas(&caso.repo, "{}");
    assert_eq!(caso.capturar(&["app.txt"]).unwrap(), ["app.txt"]);
    let con_esquemas = caso.capturar(&["app.txt", "src-tauri/gen/schemas/**"]).unwrap();
    assert_eq!(con_esquemas.len(), 5, "autorizados se auditan como siempre: {con_esquemas:?}");
}

#[test]
fn un_esquema_en_seguimiento_regenerado_o_borrado_no_frena() {
    let caso = Caso::nuevo(&[("app.txt", "base"), ("src-tauri/gen/schemas/acl-manifests.json", "1"),
        ("src-tauri/gen/schemas/capabilities.json", "1")]);
    escribir(&caso.repo, "app.txt", "agente");
    escribir(&caso.repo, "src-tauri/gen/schemas/acl-manifests.json", "2");
    fs::remove_file(caso.repo.join("src-tauri/gen/schemas/capabilities.json")).unwrap();
    assert_eq!(caso.capturar(&["app.txt"]).unwrap(), ["app.txt"]);
}

#[test]
fn cualquier_otro_archivo_fuera_del_alcance_se_rechaza() {
    for ruta in ["docs/ENCARGO.md", "nuevo.txt", "src-tauri/gen/otra.rs", "gen/schemas/x.json", "SRC-TAURI/gen/schemas/x.json", "dist/assets/index.js"] {
        let caso = Caso::nuevo(&[("app.txt", "base")]);
        escribir(&caso.repo, "app.txt", "agente");
        escribir(&caso.repo, ruta, "ajeno");
        let error = caso.capturar(&["app.txt"]).unwrap_err();
        assert!(error.contains("fuera del alcance auditado") && error.contains(ruta), "{ruta}: {error}");
    }
}

#[cfg(unix)]
#[test]
fn un_enlace_en_la_carpeta_de_esquemas_se_rechaza() {
    use std::os::unix::fs::symlink;
    let caso = Caso::nuevo(&[("app.txt", "base")]);
    escribir(&caso.repo, "app.txt", "agente");
    fs::create_dir_all(caso.repo.join("src-tauri/gen/schemas")).unwrap();
    symlink("../../../app.txt", caso.repo.join("src-tauri/gen/schemas/x.json")).unwrap();
    assert!(caso.capturar(&["app.txt"]).unwrap_err().contains("src-tauri/gen/schemas/x.json"));

    // La carpeta entera como enlace a código.
    fs::remove_dir_all(caso.repo.join("src-tauri/gen/schemas")).unwrap();
    fs::create_dir_all(caso.raiz.join("fuera")).unwrap();
    symlink(caso.raiz.join("fuera"), caso.repo.join("src-tauri/gen/schemas")).unwrap();
    assert!(caso.capturar(&["app.txt"]).unwrap_err().contains("src-tauri/gen/schemas"));
}

#[test]
fn mover_codigo_a_la_carpeta_de_esquemas_no_esconde_el_borrado() {
    let caso = Caso::nuevo(&[("app.txt", "base"), ("src/ajeno.rs", "fn ajeno() { /* contenido suficiente para detectar el cambio de nombre */ }\n")]);
    escribir(&caso.repo, "app.txt", "agente");
    fs::create_dir_all(caso.repo.join("src-tauri/gen/schemas")).unwrap();
    git_seguro(&caso.repo, &["mv", "src/ajeno.rs", "src-tauri/gen/schemas/ajeno.rs"]).unwrap();
    assert!(caso.capturar(&["app.txt"]).unwrap_err().contains("src/ajeno.rs"));
}

#[test]
fn un_checkpoint_viejo_con_esquemas_se_retoma_moviendo_el_worktree_y_reconstruyendo() {
    for mover in [true, false] {
        let caso = Caso::nuevo(&[("app.txt", "base\n")]);
        let run = uuid::Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&caso.data, &caso.repo, &run, &caso.base).unwrap();
        escribir(fase.ruta(), "app.txt", "agente\n");
        escribir_esquemas(fase.ruta(), "{\"generado\":true}\n");
        // Sin filtrar, como lo guardaban las versiones anteriores.
        let c = conservar(&caso.data, &fase, false).unwrap().unwrap();
        assert_eq!(c.archivos_tocados.len(), 5);
        if !mover { fase.quitar_worktree(); }
        let m = caso.manifiesto(&["app.txt"]);
        let nueva = retomar(&caso.data, &m, &c, &uuid::Uuid::new_v4().to_string()).unwrap();
        assert_eq!(fs::read_to_string(nueva.ruta().join("app.txt")).unwrap(), "agente\n");
        assert_eq!(nueva.ruta().join("src-tauri/gen/schemas/capabilities.json").exists(), mover);
        let (snapshot, diffs) = SnapshotAuditoria::capturar(nueva.ruta(), &caso.base, &m.authorized_files).unwrap();
        assert_eq!(diffs.len(), 1);
        nueva.confirmar_fase("fase", Some(&snapshot.arbol), &m.authorized_files).unwrap();
        assert_eq!(git_seguro(nueva.ruta(), &["diff", "--name-only", &caso.base, "HEAD"]).unwrap(), "app.txt");
        nueva.eliminar_todo(&caso.data);
    }
}

#[test]
fn reconstruir_sigue_rechazando_un_archivo_ajeno_en_el_checkpoint() {
    let caso = Caso::nuevo(&[("app.txt", "base\n")]);
    let fase = FaseWorktree::crear(&caso.data, &caso.repo, &uuid::Uuid::new_v4().to_string(), &caso.base).unwrap();
    escribir(fase.ruta(), "app.txt", "agente\n");
    escribir(fase.ruta(), "nuevo.txt", "ajeno\n");
    let c = conservar(&caso.data, &fase, false).unwrap().unwrap();
    fase.quitar_worktree();
    let error = retomar(&caso.data, &caso.manifiesto(&["app.txt"]), &c, &uuid::Uuid::new_v4().to_string()).unwrap_err();
    assert!(error.contains("nuevo.txt"), "{error}");
}

#[test]
fn el_commit_omite_los_esquemas_sin_tocar_los_que_estaban_en_seguimiento() {
    let caso = Caso::nuevo(&[("app.txt", "base"), ("src-tauri/gen/schemas/acl-manifests.json", "1")]);
    let fase = FaseWorktree::crear(&caso.data, &caso.repo, &uuid::Uuid::new_v4().to_string(), &caso.base).unwrap();
    escribir(fase.ruta(), "app.txt", "agente");
    escribir_esquemas(fase.ruta(), "2");
    fase.confirmar_fase("fase", None, &["app.txt".into()]).unwrap();
    assert_eq!(git_seguro(fase.ruta(), &["diff", "--name-only", &caso.base, "HEAD"]).unwrap(), "app.txt");
    fase.confirmar_fase("autorizados", None, &["**".into()]).unwrap();
    assert!(archivos_modificados(fase.ruta()).unwrap().is_empty());
}
