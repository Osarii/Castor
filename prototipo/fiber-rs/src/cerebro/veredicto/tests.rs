use super::*;
use crate::{objetivos::{EstadoTarea, NuevoObjetivo, Politica, TareaInput, Variante}, objetivos_store::JsonObjetivosStore};
use serde_json::json;
use std::{fs, path::PathBuf, process::Command};

struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf, id: String, base: String, candidato: String }
impl Entorno {
    fn nuevo(cambio: &str) -> Self {
        let raiz = std::env::temp_dir().join(format!("veredicto-{}", uuid::Uuid::new_v4()));
        let mut e = Self { repo: raiz.join("repo"), data: raiz.join("data/cerebro"), raiz,
            id: String::new(), base: String::new(), candidato: String::new() };
        fs::create_dir_all(&e.repo).unwrap();
        e.git(&["init", "-q"]);
        fs::write(e.repo.join("a.ts"), "export function f(x: string) { return x; }").unwrap();
        fs::write(e.repo.join("b.ts"), "import { f } from './a'; f('a');").unwrap();
        e.git(&["add", "."]); e.git(&["commit", "-qm", "Base"]);
        e.base = e.git(&["rev-parse", "HEAD"]);
        e.git(&["symbolic-ref", "HEAD", "refs/heads/destino"]); e.git(&["update-ref", "HEAD", &e.base]);
        fs::write(e.repo.join("a.ts"), cambio).unwrap();
        e.git(&["add", "."]); e.git(&["commit", "-qm", "Candidato"]);
        e.candidato = e.git(&["rev-parse", "HEAD"]);
        e.git(&["update-ref", "refs/heads/fase", &e.candidato]);
        e.git(&["update-ref", "HEAD", &e.base]); e.git(&["read-tree", "--reset", "-u", &e.base]);
        let manifiesto = json!({"schema":"orchestor.mission/v1", "project":{"id":"p", "repo":e.repo,
            "base_commit":e.base, "test_command":"true"}, "objective":"Revisión A7",
            "assignments":[{"id":"a","agent":"codex","write_scope":["**"]}], "authorized_files":["**"]});
        let mut o = NuevoObjetivo { solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Revisión A7".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, politica: Politica::default(),
            tareas: vec![TareaInput { id:"a".into(), criterio:"Revisión".into(), depende_de:vec![],
                variantes:vec![Variante { agente:"codex".into(), manifiesto }], revision_manual:false,
                archivos_aceptacion:vec![], prueba_aceptacion:None, cuenta:None }] }.construir();
        o.tareas[0].estado = EstadoTarea::Verificada;
        o.tareas[0].rama_fase = Some("fase".into()); o.tareas[0].commit_fase = Some(e.candidato.clone());
        e.id = o.id.clone();
        JsonObjetivosStore::abrir(e.data.parent().unwrap()).unwrap().crear(&o).unwrap(); e
    }
    fn git(&self, args: &[&str]) -> String {
        let r = Command::new("git").current_dir(&self.repo).args(args)
            .env("GIT_CONFIG_GLOBAL", if cfg!(windows) { "NUL" } else { "/dev/null" }).env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Prueba").env("GIT_AUTHOR_EMAIL", "prueba@local.invalid")
            .env("GIT_COMMITTER_NAME", "Prueba").env("GIT_COMMITTER_EMAIL", "prueba@local.invalid")
            .output().unwrap();
        assert!(r.status.success(), "{args:?}: {:?}", r.stderr);
        String::from_utf8(r.stdout).unwrap().trim().into()
    }
    fn activar_impacto(&self) {
        for a in ["directorio_calcular", "impacto_activar"] {
            crate::cerebro::comando(&self.data, a, json!({"repo":self.repo})).unwrap();
        }
    }
    fn accion(&self, accion: &str, datos: Value) -> Result<Value, String> {
        let mut v = datos; v["id"] = json!(self.id); v["tarea"] = json!("a");
        crate::cerebro::comando(&self.data, accion, v)
    }
    fn analizar(&self) -> Value { self.accion("veredicto_analizar", json!({})).unwrap() }
    fn aprobar(&self, i: &Value, rompe: bool) -> Result<Value, String> {
        self.accion("veredicto_integrar", json!({"huella":i["huella"],"confirmado":true,"aceptar_rompe":rompe}))
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }

#[test]
fn bien_dice_lo_que_no_corrio_no_activa_y_solo_integra_tras_confirmar() {
    let e = Entorno::nuevo("export function f(x: string) { return x + 'nuevo'; }");
    assert!(!e.data.exists());
    let i = e.analizar();
    assert_eq!(i["nivel"], "bien"); assert_eq!(i["candidato"], e.candidato);
    assert!(i["no_ejecutadas"].as_array().unwrap().len() >= 2);
    assert!(!e.data.exists()); assert_eq!(e.git(&["rev-parse", "HEAD"]), e.base);
    assert!(e.accion("veredicto_integrar", json!({"huella":i["huella"]})).unwrap_err().contains("CAMBIO"));
    let o = e.aprobar(&i, false).unwrap();
    assert!(o["tareas"][0]["integrada_en"].is_string());
    assert!(e.accion("veredicto_analizar", json!({})).is_err());
    assert_eq!(e.git(&["show", "HEAD:a.ts"]), "export function f(x: string) { return x + 'nuevo'; }");
}

#[test]
fn peor_nivel_revisar_y_rompe_con_confirmacion_distinta() {
    for (cambio, nivel) in [("export function f(x: number) { return x; }", "revisar"), ("// borrado", "rompe")] {
        let e = Entorno::nuevo(cambio); e.activar_impacto();
        let i = e.analizar(); assert_eq!(i["nivel"], nivel);
        let h: Vec<Hallazgo> = serde_json::from_value(i["hallazgos"].clone()).unwrap();
        assert_eq!(serde_json::to_value(crate::contratos::veredicto(&h)).unwrap(), i["nivel"]);
        assert_eq!(h[0].origen, "cerebro.impacto");
        if nivel == "rompe" {
            assert!(e.aprobar(&i, false).unwrap_err().contains("VEREDICTO_ROMPE"));
            assert_eq!(e.git(&["rev-parse", "HEAD"]), e.base);
        }
        e.aprobar(&i, nivel == "rompe").unwrap();
    }
}

#[test]
fn aprobacion_caduca_con_destino_candidato_configuracion_o_revision() {
    for cambio in ["destino", "candidato", "configuracion", "revision", "rama"] {
        let e = Entorno::nuevo("// borrado");
        let i = e.analizar();
        match cambio {
            "destino" => { e.git(&["commit", "--allow-empty", "-qm", "Nueva base"]); }
            "candidato" => { e.git(&["update-ref", "refs/heads/fase", &e.base]); }
            "configuracion" => e.activar_impacto(),
            "rama" => { e.git(&["symbolic-ref", "HEAD", "refs/heads/otro"]); e.git(&["update-ref", "HEAD", &e.base]); }
            _ => { JsonObjetivosStore::abrir(e.data.parent().unwrap()).unwrap().cambiar(&e.id, "revision", &mut |o| { o.revision_plan += 1; Ok(()) }).unwrap(); }
        }
        let head = e.git(&["rev-parse", "HEAD"]);
        assert!(e.aprobar(&i, true).is_err(), "{cambio}");
        assert_eq!(e.git(&["rev-parse", "HEAD"]), head);
    }
}

#[test]
fn fallo_de_comprobacion_no_da_bien_y_reservados_no_se_autorizan() {
    let e = Entorno::nuevo("// borrado"); e.activar_impacto();
    let documento = fs::read_dir(e.data.join("directorio")).unwrap().map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|x| x == "json")).unwrap();
    fs::write(&documento, "{roto").unwrap();
    let i = e.analizar(); assert_eq!(i["nivel"], "revisar");
    assert!(i["hallazgos"].as_array().unwrap().iter().any(|h| h["mensaje"].as_str().unwrap().contains("No se pudo")));
    assert_eq!(fs::read_to_string(documento).unwrap(), "{roto");
    e.git(&["symbolic-ref", "HEAD", "refs/heads/fase"]); e.git(&["read-tree", "--reset", "-u", &e.candidato]);
    fs::create_dir(e.repo.join(".quimera")).unwrap(); fs::write(e.repo.join(".quimera/nota"), "reservado").unwrap();
    e.git(&["add", "."]); e.git(&["commit", "-qm", "Reservado"]);
    let tip = e.git(&["rev-parse", "HEAD"]);
    let t = Tarea { repo:e.repo.clone(), copia:e.repo.clone(), base_commit:e.base.clone(), tarea_id:"a".into(), objetivo:String::new(), archivos:vec![] };
    assert!(evaluar(e.data.parent().unwrap(), t, &tip, &e.id, 0, "p").unwrap_err().contains("MODULOS_RESERVADO"));
}

#[test]
fn biblioteca_se_comprueba_en_pantalla_y_al_integrar_con_el_proyecto_correcto() {
    let e = Entorno::nuevo("export function f(x: string) { return x + 'nuevo'; }");
    let i = e.analizar();
    assert_eq!(i["nivel"], "bien");
    let biblioteca = e.data.parent().unwrap().join("biblioteca");
    let carpeta = biblioteca.join("proyectos").join(crate::biblioteca::cache::sha256_hex(b"p"));
    fs::create_dir_all(&carpeta).unwrap();
    fs::write(carpeta.join("instalados.json"), "{dañado").unwrap();
    // Cambiar instalados después de revisar invalida también una aprobación anterior.
    assert!(e.aprobar(&i, false).is_err());
    assert_eq!(e.git(&["rev-parse", "HEAD"]), e.base);
    let informe = e.analizar();
    assert_eq!(informe["nivel"], "revisar");
    assert!(informe["hallazgos"].as_array().unwrap().iter()
        .any(|h| h["origen"] == "biblioteca.integridad"));
    // El camino sin revisión humana también conserva la compuerta del módulo.
    let mut store = JsonObjetivosStore::abrir(e.data.parent().unwrap()).unwrap();
    assert!(crate::fases_integracion::integrar_fase(&mut store, e.data.parent().unwrap(), &e.id, "a").is_err());
    assert_eq!(e.git(&["rev-parse", "HEAD"]), e.base);
}
