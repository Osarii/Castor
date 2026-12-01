use super::*;
use std::{fs, path::PathBuf, process::Command};
struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf, base: String }
impl Entorno {
    fn nuevo(fuentes: &[(&str, &str)]) -> Self {
        let raiz = std::env::temp_dir().join(format!("impacto-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo"); fs::create_dir_all(&repo).unwrap();
        let mut e = Self { data: raiz.join("data/cerebro"), raiz, repo, base: String::new() };
        e.git(&["init", "-q"]);
        for (p, s) in fuentes { e.escribir(p, s); }
        e.git(&["add", "."]); e.git(&["commit", "-qm", "Base de prueba"]);
        e.base = e.git(&["rev-parse", "HEAD"]); e
    }
    fn git(&self, args: &[&str]) -> String {
        let s = Command::new("git").current_dir(&self.repo).args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null").env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Prueba").env("GIT_AUTHOR_EMAIL", "prueba@local.invalid")
            .env("GIT_COMMITTER_NAME", "Prueba").env("GIT_COMMITTER_EMAIL", "prueba@local.invalid")
            .output().unwrap(); assert!(s.status.success(), "{:?}", s.stderr);
        String::from_utf8(s.stdout).unwrap().trim().into()
    }
    fn escribir(&self, p: &str, s: &str) {
        let ruta = self.repo.join(p); fs::create_dir_all(ruta.parent().unwrap()).unwrap(); fs::write(ruta, s).unwrap();
    }
    fn tarea(&self) -> Tarea { Tarea { repo: self.repo.clone(), copia: self.repo.clone(), base_commit: self.base.clone(),
        tarea_id: "t".into(), objetivo: "Impacto".into(), archivos: vec!["**".into()] } }
    fn accion(&self, a: &str) -> Value { crate::cerebro::comando(&self.data, a, json!({"repo":self.repo})).unwrap() }
    fn activar(&self) { self.accion("directorio_calcular"); self.accion("impacto_activar"); }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }

#[test]
fn borrado_en_uso_comando_motor_y_desactivacion() {
    let e = Entorno::nuevo(&[("src/api.ts", "export function saludar(nombre: string) { return nombre; }"),
        ("src/panel.ts", "import { saludar as saludo } from './api'; saludo('Ana');")]);
    let _ambito = crate::cerebro::ambito(e.data.parent());
    assert_eq!(e.accion("impacto_estado")["activo"], false); assert!(!e.data.exists());
    assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
    assert!(!crate::cerebro::comprobaciones_activas(&e.repo));
    e.accion("directorio_calcular"); e.escribir("src/api.ts", "// función eliminada");
    assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
    assert!(!crate::cerebro::comprobaciones_activas(&e.repo));
    e.accion("impacto_activar");
    let informe = e.accion("impacto_analizar");
    assert_eq!(informe["cambios"][0]["nivel"], "rompe");
    assert_eq!(informe["cambios"][0]["usuarios"][0], "src/panel.ts");
    assert_eq!(crate::contratos::veredicto(&crate::contratos::modulos().comprobar(&e.tarea())), Nivel::Rompe);
    e.escribir("src/panel.ts", "// consumidor actualizado");
    assert_eq!(crate::contratos::veredicto(&crate::contratos::modulos().comprobar(&e.tarea())), Nivel::Bien);
    e.escribir("src/panel.ts", "import './api';"); fs::remove_file(e.repo.join("src/api.ts")).unwrap();
    assert_eq!(e.accion("impacto_analizar")["cambios"][0]["tipo"], "archivo_borrado");
    assert_eq!(e.accion("impacto_analizar")["cambios"][0]["nivel"], "rompe");
    e.accion("impacto_desactivar");
    assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
    assert!(!crate::cerebro::comprobaciones_activas(&e.repo));
}
#[test]
fn firma_estructura_cuerpo_y_usos_locales() {
    let e = Entorno::nuevo(&[("a.ts", "export function f(x: string) { return x; }\nexport interface Dato { valor: string }\nf('a');")]);
    e.escribir("a.ts", "export function f(x: number) { return x + 2; }\nexport interface Dato { valor: number }");
    let i = analizar(&e.tarea()).unwrap();
    assert_eq!(i.cambios.len(), 2); assert!(i.cambios.iter().all(|c| c.nivel == Nivel::Revisar));
    e.escribir("a.ts", "export function f(x: string) { return x + 'cuerpo'; }\nexport interface Dato { valor: string }\nf('a');");
    assert!(analizar(&e.tarea()).unwrap().cambios.is_empty());
    e.escribir("a.ts", "// borrado\nf('a');");
    assert_eq!(crate::contratos::veredicto(&analizar(&e.tarea()).unwrap().hallazgos), Nivel::Rompe);
}
#[test]
fn consumidores_rust_python_svelte_y_archivos_nuevos() {
    for (p, origen, consumidor, uso) in [
        ("src/api.rs", "pub fn saludar() {}", "src/lib.rs", "mod api; use crate::api::saludar; fn main() { saludar(); }"),
        ("pkg/api.py", "def saludar():\n  pass", "pkg/panel.py", "from .api import saludar\nsaludar()"),
        ("src/api.ts", "export function saludar() {}", "src/Panel.svelte", "<script>import { saludar } from './api';</script><button onclick={saludar}>Saludar</button>"),
    ] {
        let e = Entorno::nuevo(&[(p, origen), (consumidor, uso)]);
        e.escribir(p, "// eliminado");
        let i = analizar(&e.tarea()).unwrap();
        assert_eq!(i.cambios[0].nivel, Nivel::Rompe, "{p}");
        assert_eq!(i.cambios[0].usuarios, [consumidor]);
    }
    let e = Entorno::nuevo(&[("a.ts", "export function f() {}")]);
    e.escribir("nuevo.ts", "import { f } from './a'; f();"); e.escribir("a.ts", "// eliminado");
    assert_eq!(analizar(&e.tarea()).unwrap().cambios[0].usuarios, ["nuevo.ts"]);
    // Cambiar de nombre un archivo conservando su import deja una referencia rota.
    e.escribir("renombrado.ts", "export function f() {}"); fs::remove_file(e.repo.join("a.ts")).unwrap();
    assert_eq!(analizar(&e.tarea()).unwrap().cambios[0].nivel, Nivel::Rompe);
    e.escribir("nuevo.ts", "import { f } from './renombrado'; f();");
    assert_eq!(analizar(&e.tarea()).unwrap().cambios[0].nivel, Nivel::Bien);
}
#[test]
fn firmas_ts_rust_python_svelte_y_comentarios() {
    for (p, a, b) in [
        ("a.ts", "export const f = (x: string) => x;", "export const f = (x: number) => x;"),
        ("a.ts", "export const f = (\nx: string\n) => x;", "export const f = (\nx: number\n) => x;"),
        ("a.ts", "export const f: (x: string) => number = () => 1;", "export const f: (x: string) => string = () => '';"),
        ("a.ts", "export function f(): {x: string} { return {x: ''}; }", "export function f(): {x: number} { return {x: 1}; }"),
        ("a.ts", "export type Dato = {x: string} | null;", "export type Dato = {x: string} | number;"),
        ("src/a.rs", "pub fn f(x: i32) -> i32 { x }", "pub fn f(x: i64) -> i64 { x }"),
        ("a.py", "def f(x: str):\n  return x", "def f(x: int):\n  return x"),
        ("P.svelte", "<script>export function f(x: string) {}</script>", "<script>export function f(x: number) {}</script>"),
        ("src/a.rs", "pub struct Dato { pub x: i32 }", "pub struct Dato { pub x: String }"),
        ("src/a.rs", "pub fn f<'a>(x: &'a str) {}", "pub fn f<'a>(x: &'a [u8]) {}"),
    ] {
        let a = simbolos::analizar(p, a); let b = simbolos::analizar(p, b);
        assert_ne!(a.simbolos, b.simbolos, "{p}");
    }
    assert!(!simbolos::analizar("a.ts", "// function falsa() {}\nconst texto = 'function otra() {}';").simbolos.contains_key("falsa"));
    let a = simbolos::analizar("a.ts", "export function f(x: string) { return 1; }");
    let b = simbolos::analizar("a.ts", "export function f( x : string ) { return 2; }");
    assert_eq!(a.simbolos["f"].firma, b.simbolos["f"].firma);
    let s = simbolos::analizar("P.svelte", "<script>function f() {}</script><button onclick={f}>f</button><!-- {f} --><style>.f { f: f }</style>");
    assert_eq!(s.nombres["f"], 2);
}
#[test]
fn referencias_sin_resolver_requieren_revision_en_panel_y_motor() {
    let e = Entorno::nuevo(&[("a.ts", "export const valor = 1;"),
        ("b.ts", "import { valor } from '#interno/a'; console.log(valor);")]);
    e.activar();
    e.escribir("a.ts", "// declaración borrada");
    let informe = analizar(&e.tarea()).unwrap();
    assert_eq!(informe.referencias_sin_resolver, 1);
    assert_eq!(crate::contratos::veredicto(&informe.hallazgos), Nivel::Revisar);
    let _ambito = crate::cerebro::ambito(e.data.parent());
    assert_eq!(crate::contratos::veredicto(&crate::contratos::modulos().comprobar(&e.tarea())), Nivel::Revisar);
    assert!(e.accion("impacto_analizar")["hallazgos"].as_array().unwrap().iter().any(|h| h["nivel"] == "revisar"));
}
#[test]
fn limites_errores_y_candidato_exacto_antes_de_integrar() {
    let e = Entorno::nuevo(&[("a.ts", "export function f() {}"), ("b.ts", "import { f } from './a'; f();")]);
    e.activar(); let _ambito = crate::cerebro::ambito(e.data.parent());
    e.escribir("a.ts", "// borrado"); e.git(&["add", "."]); e.git(&["commit", "-qm", "Borrado"]);
    let candidato = e.git(&["rev-parse", "HEAD"]);
    // El árbol editable ya está reparado; integrar debe comprobar el commit borrado.
    e.escribir("a.ts", "export function f() {}");
    assert_eq!(crate::contratos::veredicto(&analizar(&e.tarea()).unwrap().hallazgos), Nivel::Bien);
    assert!(crate::contratos::motor::comprobar_integracion(e.tarea(), &candidato).unwrap_err().contains("rompe"));
    e.escribir("a.ts", &"x".repeat(65537));
    assert_eq!(crate::contratos::veredicto(&analizar(&e.tarea()).unwrap().hallazgos), Nivel::Revisar);
    let mut t = e.tarea(); t.base_commit = "HEAD".into();
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data, &t)), Nivel::Revisar);
    assert!(crate::cerebro::comando(&e.data, "impacto_analizar", json!({"repo":e.repo,"base_commit":"HEAD"})).is_err());
    e.accion("directorio_desactivar");
    assert_eq!(e.accion("impacto_estado")["activo"], false);
    assert!(crate::contratos::motor::comprobar_integracion(e.tarea(), &candidato).is_ok());
    let documento = fs::read_dir(e.data.join("directorio")).unwrap().map(|e| e.unwrap().path())
        .find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    fs::write(&documento, "{roto").unwrap();
    assert!(crate::cerebro::comprobaciones_activas(&e.repo));
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data, &e.tarea())), Nivel::Revisar);
    assert_eq!(fs::read_to_string(documento).unwrap(), "{roto");
}
#[test]
fn integracion_manual_abre_el_ambito_y_no_fusiona_un_borrado_en_uso() {
    use crate::{objetivos::{NuevoObjetivo, Politica, TareaInput, Variante, EstadoTarea},
        objetivos_store::{JsonObjetivosStore, ObjetivosStore}};
    let e = Entorno::nuevo(&[("a.ts", "export function f() {}"), ("b.ts", "import { f } from './a'; f();")]);
    e.activar();
    e.escribir("a.ts", "// borrado"); e.git(&["add", "."]); e.git(&["commit", "-qm", "Candidato"]);
    let candidato = e.git(&["rev-parse", "HEAD"]);
    e.git(&["update-ref", "refs/heads/fase-prueba", &candidato]);
    e.git(&["update-ref", "HEAD", &e.base]); e.git(&["read-tree", "--reset", "-u", &e.base]);
    let manifiesto = json!({"schema":"orchestor.mission/v1", "project":{"id":"p","repo":e.repo,
        "base_commit":e.base,"test_command":"true"},"objective":"Impacto",
        "assignments":[{"id":"a","agent":"codex","write_scope":["**"]}],"authorized_files":["**"]});
    let mut o = NuevoObjetivo { solicitud_id:uuid::Uuid::new_v4().to_string(), titulo:"Impacto".into(),
        cuenta_codex:None, cuenta_claude:None, cuenta_agy:None, politica:Politica::default(),
        tareas:vec![TareaInput { id:"a".into(), criterio:"Impacto".into(), depende_de:vec![],
            variantes:vec![Variante { agente:"codex".into(), manifiesto }], revision_manual:false,
            archivos_aceptacion:vec![], prueba_aceptacion:None, cuenta:None }] }.construir();
    o.tareas[0].estado = EstadoTarea::Verificada;
    o.tareas[0].rama_fase = Some("fase-prueba".into()); o.tareas[0].commit_fase = Some(candidato);
    let raiz = e.data.parent().unwrap(); let mut store = JsonObjetivosStore::abrir(raiz).unwrap(); store.crear(&o).unwrap();
    // Sin ambito de prueba: es el punto de entrada real el que debe establecerlo.
    let error = crate::fases_integracion::integrar_fase(&mut store, raiz, &o.id, "a").unwrap_err();
    assert!(error.contains("cerebro.impacto") && error.contains("rompe"), "{error}");
    assert_eq!(e.git(&["rev-parse", "HEAD"]), e.base);
    assert!(store.obtener(&o.id).unwrap().tareas[0].integrada_en.is_none());
    assert!(!crate::cerebro::comprobaciones_activas(&e.repo));
}
#[cfg(unix)]
#[test]
fn rechaza_enlaces_y_no_filtra_secretos() {
    let e = Entorno::nuevo(&[("a.ts", "export function f() {}")]); e.activar();
    fs::remove_file(e.repo.join("a.ts")).unwrap();
    let fuera = e.raiz.join("fuera.ts"); fs::write(&fuera, "conservar").unwrap();
    std::os::unix::fs::symlink(&fuera, e.repo.join("a.ts")).unwrap();
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data, &e.tarea())), Nivel::Revisar);
    assert_eq!(fs::read_to_string(fuera).unwrap(), "conservar");
    let secreto = format!("impacto_{}", uuid::Uuid::new_v4().simple());
    crate::secretos::guardar("IMPACTO_TEST", &secreto).unwrap();
    let h = hallazgo(Nivel::Revisar, secreto.clone(), Some(secreto.clone()), None);
    assert!(!serde_json::to_string(&h).unwrap().contains(&secreto)); crate::secretos::borrar("IMPACTO_TEST");
}
