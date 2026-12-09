use super::*;
use std::{fs, path::PathBuf};

fn tarea() -> Tarea {
    serde_json::from_str(include_str!("ejemplos/tarea.json")).unwrap()
}
fn temporal() -> PathBuf {
    let p = std::env::temp_dir().join(format!("contratos-{}", uuid::Uuid::new_v4()));
    fs::create_dir(&p).unwrap(); p
}

#[test]
fn ejemplos_roundtrip_y_peor_nivel() {
    let hallazgos: Vec<Hallazgo> = serde_json::from_str(include_str!("ejemplos/hallazgos.json")).unwrap();
    assert_eq!(veredicto(&[]), Nivel::Bien);
    assert_eq!(veredicto(&hallazgos[..1]), Nivel::Bien);
    assert_eq!(veredicto(&hallazgos[..2]), Nivel::Revisar);
    assert_eq!(veredicto(&hallazgos), Nivel::Rompe);
    assert_eq!(serde_json::to_value(Nivel::Rompe).unwrap(), "rompe");
    let bloques: Vec<BloqueContexto> = serde_json::from_str(include_str!("ejemplos/contexto.json")).unwrap();
    let archivos: Vec<ArchivoAportado> = serde_json::from_str(include_str!("ejemplos/archivos.json")).unwrap();
    let resultado: ResultadoTarea = serde_json::from_str(include_str!("ejemplos/resultado.json")).unwrap();
    macro_rules! roundtrip { ($v:expr, $t:ty) => { assert_eq!($v, serde_json::from_slice::<$t>(&serde_json::to_vec(&$v).unwrap()).unwrap()); }; }
    roundtrip!(hallazgos, Vec<Hallazgo>); roundtrip!(bloques, Vec<BloqueContexto>);
    roundtrip!(archivos, Vec<ArchivoAportado>); roundtrip!(resultado, ResultadoTarea); roundtrip!(tarea(), Tarea);
}

#[test]
fn registro_vacio_es_identidad_y_no_crea_archivos() {
    let mut t = tarea(); t.copia = temporal();
    // Sin base de Git no hay manifiesto que leer: el módulo real de Apps no genera hallazgos (con una base válida
    // pero un repositorio inexistente avisaría «revisar»).
    t.base_commit = "sin-base".into();
    let (texto, h) = modulos().preparar(&t);
    assert!(texto.is_empty() && h.is_empty());
    assert!(modulos().comprobar(&t).is_empty());
    let mut r = crate::mission_orchestration::ResultadoMisionS0 { status: "VERIFIED".into(), reason: "AUDIT_PASS".into(),
        cycles: 1, provider_invocations: 3, changed_files: vec!["src/app.ts".into()], audit_verdict: Some(crate::mission::VeredictoAuditoria::Pass),
        error: None, test_output: Some("passed=1".into()), failed_test_output: None, pruebas_autorizadas: vec![] };
    let antes = r.clone(); motor::terminar(&t, &mut r); assert_eq!(antes, r);
    assert_eq!(fs::read_dir(&t.copia).unwrap().count(), 0);
    let herramientas = mcp::herramientas();
    assert!(herramientas.iter().any(|h| h["name"] == "cerebro_listar"));
    assert!(herramientas.iter().all(|h| {
        h["name"].as_str().is_some_and(|n| {
            ["cerebro_", "apps_", "biblioteca_"]
                .iter()
                .any(|prefijo| n.starts_with(prefijo))
        })
    }));
    assert!(herramientas.iter().any(|h| h["name"] == "apps_tipos"));
    assert!(mcp::llamar(&t.copia, "otra_herramienta", serde_json::json!({})).is_none());
    let tipos = mcp::llamar(&t.copia, "apps_tipos", serde_json::json!({})).unwrap().unwrap();
    assert_eq!(tipos.as_array().unwrap().len(), 5);
    for area in ["cerebro_", "apps_", "biblioteca_"] {
        assert!(mcp::llamar(&t.copia, &format!("{area}inexistente"), serde_json::json!({})).unwrap().is_err());
    }
    fs::remove_dir_all(t.copia).unwrap();
}

struct Falla;
impl Modulo for Falla {
    fn contexto(&self, _: &Tarea) -> Vec<BloqueContexto> { panic!("contexto") }
    fn comprobar(&self, _: &Tarea) -> Vec<Hallazgo> { panic!("comprobar") }
    fn protegidos(&self, _: &Tarea) -> Vec<String> { panic!("protegidos") }
    fn archivos(&self, _: &Tarea) -> Vec<ArchivoAportado> { panic!("archivos") }
    fn al_terminar(&self, _: &Tarea, _: &ResultadoTarea) { panic!("fin") }
}
struct Contexto { bytes: usize, bloques: usize }
impl Modulo for Contexto {
    fn contexto(&self, _: &Tarea) -> Vec<BloqueContexto> {
        (0..self.bloques).map(|_| BloqueContexto { origen: String::new(), titulo: String::new(), texto: "é".repeat(self.bytes / 2) }).collect()
    }
}

#[test]
fn aisla_todos_los_fallos_y_continua_con_el_otro_modulo() {
    let sano = Contexto { bytes: 2, bloques: 1 };
    let registro = Registro(vec![("falla", &Falla), ("sano", &sano)]);
    let (texto, h) = registro.preparar(&tarea());
    assert!(texto.contains('é')); assert_eq!(h.len(), 2); assert_eq!(veredicto(&h), Nivel::Revisar);
    let h = registro.comprobar(&tarea()); assert_eq!(h.len(), 2); assert_eq!(veredicto(&h), Nivel::Revisar);
    let r: ResultadoTarea = serde_json::from_str(include_str!("ejemplos/resultado.json")).unwrap();
    let h = registro.al_terminar(&tarea(), &r); assert_eq!(h.len(), 1); assert_eq!(veredicto(&h), Nivel::Revisar);
}

#[test]
fn contexto_limites_en_bytes_y_unicode() {
    for (bytes, bloques, rechazos) in [(4096, 1, 0), (4098, 1, 1), (4096, 4, 0), (4096, 5, 1)] {
        let m = Contexto { bytes, bloques };
        let (texto, h) = Registro(vec![("contexto", &m)]).preparar(&tarea());
        assert_eq!(h.len(), rechazos);
        assert!(texto.matches('é').count() <= 8192);
    }
}

#[test]
fn redacta_contexto_y_aportes_sin_escribir_claves_en_rutas() {
    const CLAVE: &str = "valor-ficticio-p60-contratos-987654";
    struct Datos;
    impl Modulo for Datos {
        fn contexto(&self, _: &Tarea) -> Vec<BloqueContexto> {
            vec![BloqueContexto { origen: CLAVE.into(), titulo: CLAVE.into(), texto: CLAVE.into() }]
        }
        fn archivos(&self, _: &Tarea) -> Vec<ArchivoAportado> {
            vec![ArchivoAportado { ruta: "nota.md".into(), contenido: CLAVE.into() }]
        }
    }
    crate::secretos::guardar("P60_PRUEBA_CONTRATOS", CLAVE).unwrap();
    let mut t = tarea(); t.copia = temporal();
    let (texto, h) = Registro(vec![("datos", &Datos)]).preparar(&t);
    assert!(h.is_empty()); assert!(!texto.contains(CLAVE));
    assert!(!fs::read_to_string(t.copia.join(".quimera/aportes/nota.md")).unwrap().contains(CLAVE));
    assert!(archivos::ruta_aporte(&t.copia, CLAVE).is_err());
    crate::secretos::borrar("P60_PRUEBA_CONTRATOS"); fs::remove_dir_all(t.copia).unwrap();
}

#[test]
fn aportes_rechazan_escapes_y_escriben_solo_en_su_carpeta() {
    let raiz = temporal();
    for ruta in ["/tmp/x", "../x", "area/../x", "area/./x", "area//x",
        "", "C:/x", "area/C:x", "area\\x"] {
        assert!(archivos::ruta_aporte(&raiz, ruta).is_err(), "{ruta}");
    }
    let a = ArchivoAportado { ruta: "area/nota.md".into(), contenido: "Información".into() };
    archivos::escribir(&raiz, &a).unwrap(); archivos::escribir(&raiz, &a).unwrap();
    let destino = archivos::ruta_aporte(&raiz, &a.ruta).unwrap();
    assert_eq!(fs::read_to_string(&destino).unwrap(), a.contenido);
    #[cfg(unix)] {
        fs::hard_link(&destino, raiz.join("enlace.md")).unwrap();
        assert!(archivos::escribir(&raiz, &a).is_err());
        fs::remove_file(raiz.join("enlace.md")).unwrap();
        for nombre in ["enlace", "colgante"] {
            std::os::unix::fs::symlink(raiz.join("no-existe"), raiz.join(".quimera/aportes").join(nombre)).unwrap();
            assert!(archivos::ruta_aporte(&raiz, &format!("{nombre}/x")).is_err());
            assert!(archivos::ruta_aporte(&raiz, nombre).is_err());
        }
    }
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn protegidos_y_aportes_invalidos_producen_hallazgos() {
    struct Protegidos;
    impl Modulo for Protegidos {
        fn protegidos(&self, _: &Tarea) -> Vec<String> { vec!["pruebas/".into(), "../x".into()] }
        fn archivos(&self, _: &Tarea) -> Vec<ArchivoAportado> { vec![ArchivoAportado { ruta: "../x".into(), contenido: "x".into() }] }
    }
    let registro = Registro(vec![("apps", &Protegidos)]);
    let mut t = tarea(); t.archivos = vec!["pruebas/a.ts".into()];
    let h = registro.comprobar(&t); assert_eq!(veredicto(&h), Nivel::Rompe);
    assert!(h.iter().any(|h| h.nivel == Nivel::Revisar));
    assert_eq!(veredicto(&registro.preparar(&t).1), Nivel::Revisar);
}

#[test]
fn manifiesto_estricto_valida_tipos_comandos_url_y_campos() {
    let ejemplo = include_bytes!("ejemplos/quimera-app.json");
    let m = manifiesto::validar(ejemplo).unwrap();
    assert_eq!(m, manifiesto::validar(&serde_json::to_vec(&m).unwrap()).unwrap());
    let valor: serde_json::Value = serde_json::from_slice(ejemplo).unwrap();
    for tipo in ["web-estatica", "web-servidor", "consola", "escritorio", "android"] {
        let mut v = valor.clone(); v["tipo"] = tipo.into(); assert!(manifiesto::validar(&serde_json::to_vec(&v).unwrap()).is_ok());
    }
    for (puntero, nuevo) in [("/version", serde_json::json!(2)), ("/tipo", serde_json::json!("otro")),
        ("/extra", serde_json::json!(true)), ("/arrancar/extra", serde_json::json!(1)),
        ("/preparar", serde_json::json!(["bun install"])), ("/probar", serde_json::json!([])),
        ("/arrancar/argv", serde_json::json!([""])), ("/protegidos", serde_json::json!(["../fuera"]))] {
        let mut v = valor.clone();
        if puntero == "/extra" { v["extra"] = nuevo; }
        else if puntero == "/arrancar/extra" { v["arrancar"]["extra"] = nuevo; }
        else { *v.pointer_mut(puntero).unwrap() = nuevo; }
        assert!(manifiesto::validar(&serde_json::to_vec(&v).unwrap()).is_err(), "{puntero}");
    }
    for url in ["http://localhost:3000", "http://127.0.0.1.evil", "http://127.0.0.1@evil", "http://evil@127.0.0.1", "http://[::1]", "file:///tmp/x", "http://127.0.0.1:0", "http://127.0.0.1:65536", "http://127.0.0.1/\nx"] {
        let mut v = valor.clone(); v["arrancar"]["url"] = url.into();
        assert!(manifiesto::validar(&serde_json::to_vec(&v).unwrap()).is_err(), "{url}");
    }
    assert!(manifiesto::validar(&vec![b' '; 16385]).is_err());
    let mut limite = ejemplo.to_vec(); limite.resize(16384, b' '); assert!(manifiesto::validar(&limite).is_ok());
}

#[test]
fn reservado_no_es_alcance_ni_diff_ni_commit() {
    use crate::safe_git::{git_seguro, inicializar_repo_desechable};
    let raiz = temporal(); let base = inicializar_repo_desechable(&raiz).unwrap();
    fs::create_dir_all(raiz.join(".quimera/aportes")).unwrap();
    fs::write(raiz.join(".quimera/aportes/nota"), "privado").unwrap();
    fs::write(raiz.join("app.txt"), "cambio").unwrap();
    assert_eq!(crate::safe_git::archivos_modificados(&raiz).unwrap(), ["app.txt"]);
    assert!(!crate::scope_audit::ruta_autorizada(".quimera/aportes/nota", &["**".into()]));
    assert!(crate::scope_audit::auditar_alcance(&[".quimera/aportes/nota".into()], &[]).ok);
    let diffs = crate::evidence::diff_fase_autorizado(&raiz, &base, &["**".into()]).unwrap();
    assert_eq!(diffs.len(), 1); assert_eq!(diffs[0].path, "app.txt");
    let fase = crate::fases_git::FaseWorktree { run_id: "prueba".into(), repo: raiz.to_string_lossy().into(),
        ruta: raiz.to_string_lossy().into(), rama: "prueba".into(), base_commit: base, pid: None };
    let sha = fase.confirmar("candidato").unwrap();
    assert_eq!(git_seguro(&raiz, &["ls-tree", "--name-only", &sha]).unwrap(), "app.txt");
    fs::remove_dir_all(raiz).unwrap();
}

#[test]
fn lector_solo_ve_commit_base_rechaza_enlace_y_exceso() {
    use crate::safe_git::{git_seguro, inicializar_repo_desechable};
    let raiz = temporal(); let base = inicializar_repo_desechable(&raiz).unwrap();
    fs::write(raiz.join("quimera-app.json"), include_bytes!("ejemplos/quimera-app.json")).unwrap();
    assert!(manifiesto::leer_base(&raiz, &base).unwrap().is_none());
    git_seguro(&raiz, &["add", "quimera-app.json"]).unwrap();
    git_seguro(&raiz, &["commit", "-m", "manifiesto"]).unwrap();
    let commit = crate::safe_git::head_sha(&raiz).unwrap();
    fs::write(raiz.join("quimera-app.json"), "roto").unwrap();
    assert!(manifiesto::leer_base(&raiz, &commit).unwrap().is_some());
    fs::write(raiz.join("quimera-app.json"), vec![b' '; 16385]).unwrap();
    git_seguro(&raiz, &["add", "quimera-app.json"]).unwrap(); git_seguro(&raiz, &["commit", "-m", "exceso"]).unwrap();
    assert!(manifiesto::leer_base(&raiz, &crate::safe_git::head_sha(&raiz).unwrap()).is_err());
    #[cfg(unix)] {
        fs::remove_file(raiz.join("quimera-app.json")).unwrap();
        std::os::unix::fs::symlink("otro.json", raiz.join("quimera-app.json")).unwrap();
        git_seguro(&raiz, &["add", "quimera-app.json"]).unwrap(); git_seguro(&raiz, &["commit", "-m", "enlace"]).unwrap();
        assert!(manifiesto::leer_base(&raiz, &crate::safe_git::head_sha(&raiz).unwrap()).is_err());
    }
    fs::remove_dir_all(raiz).unwrap();
}
