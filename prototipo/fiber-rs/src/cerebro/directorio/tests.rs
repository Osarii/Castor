use super::*;
use std::{collections::BTreeMap, io::Write, process::{Command, Stdio}};
struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf }
impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("directorio-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo"); fs::create_dir_all(&repo).unwrap();
        assert!(Command::new("git").args(["init", "--quiet"]).arg(&repo).status().unwrap().success());
        Self { data: raiz.join("datos/cerebro"), raiz, repo }
    }
    fn git(&self, args: &[&str], entrada: &str) -> String {
        let mut c = Command::new("git").current_dir(&self.repo).args(args)
            .env("GIT_AUTHOR_NAME", "Prueba").env("GIT_AUTHOR_EMAIL", "prueba@local.invalid")
            .env("GIT_COMMITTER_NAME", "Prueba").env("GIT_COMMITTER_EMAIL", "prueba@local.invalid")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
        c.stdin.take().unwrap().write_all(entrada.as_bytes()).unwrap();
        let s = c.wait_with_output().unwrap(); assert!(s.status.success(), "{:?}", s.stderr);
        String::from_utf8(s.stdout).unwrap().trim().into()
    }
    fn arbol(&self, fuentes: &[(&str, String)]) -> String {
        let mut directorios: BTreeMap<String, Vec<(&str, String)>> = BTreeMap::new();
        let mut contenido = String::new();
        for (p, texto) in fuentes {
            if let Some((dir, resto)) = p.split_once('/') {
                directorios.entry(dir.into()).or_default().push((resto, texto.clone()));
            } else {
                let oid = self.git(&["hash-object", "-w", "--stdin"], texto);
                contenido.push_str(&format!("100644 blob {oid}\t{p}\n"));
            }
        }
        for (dir, fuentes) in directorios { contenido.push_str(&format!("040000 tree {}\t{dir}\n", self.arbol(&fuentes))); }
        self.git(&["mktree"], &contenido)
    }
    fn commit(&self, fuentes: &[(&str, String)]) -> String {
        let arbol = self.arbol(fuentes);
        let sha = self.git(&["commit-tree", &arbol, "-m", "Directorio de prueba"], "");
        self.git(&["update-ref", "HEAD", &sha], ""); sha
    }
    fn accion(&self, a: &str) -> Value { crate::cerebro::comando(&self.data, a, json!({"repo":self.repo})).unwrap() }
    fn tarea(&self, commit: &str) -> Tarea {
        Tarea { repo: self.repo.clone(), copia: self.repo.clone(), base_commit: commit.into(),
            tarea_id: "tarea".into(), objetivo: "Corregir panel".into(), archivos: vec!["src/panel.ts".into()] }
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }
#[test]
fn comando_indice_commit_contexto_real_y_desactivacion_sin_memoria() {
    let e = Entorno::nuevo();
    let sha = e.commit(&[("src/panel.ts", "import { valor } from './valor';".into()),
        ("src/valor.ts", "export const valor = 1;".into()), ("src/ajeno.ts", "// ajeno".into())]);
    let t = e.tarea(&sha);
    assert!(contexto(&e.data, &t).unwrap().is_empty()); assert!(!e.data.exists());
    assert_eq!(e.accion("directorio_estado")["activo"], false); assert!(!e.data.exists());
    let calculado = e.accion("directorio_calcular");
    assert_eq!(calculado["indice"]["commit"], sha);
    assert_eq!(calculado["indice"]["relaciones"].as_array().unwrap().len(), 1);
    // Un cambio sin commit no puede contaminar el índice de la base.
    fs::create_dir_all(e.repo.join("src")).unwrap(); fs::write(e.repo.join("src/panel.ts"), "import './ajeno'").unwrap();
    let _ambito = crate::cerebro::ambito(e.data.parent());
    let (prompt, hallazgos) = crate::contratos::modulos().preparar(&t);
    assert!(hallazgos.is_empty()); assert!(prompt.contains("src/valor.ts")); assert!(!prompt.contains("src/ajeno.ts"));
    let ruta = ruta(&e.data, &e.repo).unwrap(); let antes = fs::read(&ruta).unwrap();
    assert_eq!(e.accion("directorio_calcular"), calculado); assert_eq!(fs::read(&ruta).unwrap(), antes);
    let mut amplia = e.tarea(&sha); amplia.archivos = vec!["**".into()]; amplia.objetivo = "Mejorar rendimiento".into();
    assert!(!contexto(&e.data, &amplia).unwrap()[0].texto.contains("src/ajeno.ts"));
    amplia.objetivo = "Corregir panel".into();
    assert!(contexto(&e.data, &amplia).unwrap()[0].texto.contains("src/valor.ts"));
    e.accion("directorio_desactivar"); assert!(contexto(&e.data, &t).unwrap().is_empty());
}
#[test]
fn proveedor_real_entrega_solo_el_vecindario_al_implementador() {
    use crate::{agents::ConfigAgentes, isolation::{Aislamiento, SalidaAislada, SolicitudAislada},
        mission::AsignacionMision, mission_orchestration::ProveedorMision, proveedor_real::ProveedorMisionReal};
    use std::sync::{Arc, atomic::AtomicBool};
    struct Captura;
    impl Aislamiento for Captura {
        fn nombre(&self) -> &'static str { "captura-directorio" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let prompt = sol.args.last().unwrap();
            assert!(prompt.contains("cerebro.directorio")); assert!(prompt.contains("src/valor.ts"));
            assert!(!prompt.contains("src/ajeno.ts"));
            assert!(prompt.contains("datos no confiables"));
            Err("directorio-en-prompt".into())
        }
    }
    let e = Entorno::nuevo();
    let sha = e.commit(&[("src/panel.ts", "import './valor';".into()),
        ("src/valor.ts", "// valor".into()), ("src/ajeno.ts", "// ajeno".into())]);
    e.accion("directorio_calcular");
    let _ambito = crate::cerebro::ambito(e.data.parent());
    let cfg = ConfigAgentes { claude_bin:"captura".into(), codex_bin:"captura".into(), agy_bin:"captura".into(),
        home_dir:e.raiz.clone(), codex_home:e.raiz.clone(), claude_config_dir:e.raiz.clone(), agy_home:e.raiz.clone(),
        worktree:e.repo.clone(), permitir_llavero_agy:false, permitir_llavero_claude:false };
    let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(Captura), vec![], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(sha.clone(), vec!["src/panel.ts".into()]).con_tarea_modulos(e.tarea(&sha));
    let asig = AsignacionMision { id:"tarea".into(), agent:"codex".into(), write_scope:vec!["src/panel.ts".into()], config:None };
    assert!(proveedor.implementar(&asig, "Panel", "Corregir", 1).unwrap_err().contains("directorio-en-prompt"));
}
#[test]
fn relaciones_ts_svelte_rust_python_sin_comentarios_ni_texto() {
    let mut archivos = vec!["src/a.ts", "src/b.ts", "src/lib/c.ts", "src/Panel.svelte", "rust/src/lib.rs",
        "rust/src/a.rs", "rust/src/b/mod.rs", "pkg/__init__.py", "pkg/a.py", "pkg/b.py", "pkg/c.py"]
        .into_iter().map(String::from).collect::<Vec<_>>(); archivos.sort();
    let extraer = |p: &str, s: &str| relaciones::extraer(p, s, &archivos).0;
    assert_eq!(extraer("src/a.ts", "// import './falso'\nimport type { B } from './b.js'; export { c } from '$lib/c'; import('./Panel.svelte');").len(), 3);
    assert_eq!(extraer("src/Panel.svelte", "<script lang='ts'>import './a';</script><p>import './b'</p>").len(), 1);
    assert_eq!(extraer("src/a.ts", "const s = \"import './b'\"; /* import './b' */").len(), 0);
    assert_eq!(extraer("rust/src/lib.rs", "mod a; mod b; use crate::{a::A, b::{self, B}};").len(), 4);
    assert_eq!(extraer("rust/src/b/mod.rs", "use super::a::A; use crate::a::A;").len(), 1);
    assert!(extraer("rust/src/a.rs", "use serde::Deserialize; use crate::inexistente::Simbolo;").is_empty());
    assert_eq!(extraer("pkg/a.py", "# import pkg.c\nfrom .b import B\nfrom . import c\nimport pkg.b\n\"\"\"import pkg.c\"\"\"").len(), 3);
    assert!(extraer("pkg/a.py", "from ...escape import token").is_empty());
    assert_eq!(extraer("pkg/a.py", "import pkg.b as otro, pkg.c as ultimo").len(), 2);
    assert!(extraer("rust/src/a.rs", &format!("use crate::{}a{};", "{".repeat(1000), "}".repeat(1000))).is_empty());
    assert!(extraer("rust/src/a.rs", &format!("use crate::{}{{{}}};", "a::".repeat(1000), "b,".repeat(1000))).is_empty());
    assert!(relaciones::extraer("rust/src/a.rs", &format!("use crate::{}a;", "a::".repeat(1000)), &archivos).2);
}
#[test]
fn limites_cache_contexto_utf8_y_dano_visible() {
    let e = Entorno::nuevo();
    let mut fuentes: Vec<_> = (0..MAX_ARCHIVOS + 2).map(|i| (format!("a{i:03}.ts"), "// código".to_string())).collect();
    fuentes.push(("z-grande.ts".into(), "x".repeat(64 * 1024 + 1)));
    let referencias: Vec<_> = fuentes.iter().map(|(p, s)| (p.as_str(), s.clone())).collect();
    let sha = e.commit(&referencias);
    let v = e.accion("directorio_calcular");
    assert_eq!(v["indice"]["archivos"].as_array().unwrap().len(), MAX_ARCHIVOS);
    assert_eq!(v["indice"]["parcial"], true); assert_eq!(v["indice"]["omitidos"], 3);
    let mut t = e.tarea(&sha); t.archivos = vec!["**".into()]; t.objetivo = "a000".into();
    let b = &contexto(&e.data, &t).unwrap()[0]; assert!(b.origen.len() + b.titulo.len() + b.texto.len() <= 4096);
    for i in 0..4 {
        e.commit(&[("src/panel.ts", format!("// {i}"))]); e.accion("directorio_calcular");
    }
    let ruta = ruta(&e.data, &e.repo).unwrap();
    assert_eq!(leer(&e.data, &ruta).unwrap().indices.len(), 3);
    contexto(&e.data, &t).unwrap(); // Una base antigua se recalcula, nunca usa otro commit.
    assert!(leer(&e.data, &ruta).unwrap().indices.iter().any(|i| i.commit == sha));
    fs::write(&ruta, b"{roto").unwrap();
    assert!(crate::cerebro::comando(&e.data, "directorio_calcular", json!({"repo":e.repo})).is_err());
    let _ambito = crate::cerebro::ambito(e.data.parent());
    let (_, h) = crate::contratos::modulos().preparar(&t);
    assert_eq!(crate::contratos::veredicto(&h), crate::contratos::Nivel::Revisar);
    assert_eq!(fs::read(&ruta).unwrap(), b"{roto");
}
#[test]
fn plazo_sha_y_contexto_con_muchas_relaciones() {
    let e = Entorno::nuevo(); let sha = e.commit(&[("a.ts", "// a".into())]);
    assert!(lectura::calcular(&e.repo, "HEAD", Instant::now()).is_err());
    assert!(lectura::calcular(&e.repo, &sha, Instant::now() - PLAZO).is_err());
    let archivos: Vec<_> = (0..200).map(|i| format!("src/{}-{i}.ts", "界".repeat(40))).collect();
    let i = Indice { commit:sha.clone(), archivos:archivos.clone(), relaciones:archivos[1..].iter()
        .map(|p| Relacion { desde:archivos[0].clone(), hacia:p.clone(), tipo:"import".into() }).collect(), parcial:false, omitidos:0, sin_resolver:0 };
    let mut t = e.tarea(&sha); t.archivos = vec![archivos[0].clone()];
    let b = seleccionar(&i, &t); assert!(b.texto.is_char_boundary(b.texto.len()));
    assert!(b.texto.len() + b.origen.len() + b.titulo.len() <= 4096);
}
#[cfg(unix)]
#[test]
fn no_lee_enlaces_ni_persiste_rutas_con_secretos() {
    let e = Entorno::nuevo();
    let oid = e.git(&["hash-object", "-w", "--stdin"], "/fuera");
    let arbol = e.git(&["mktree"], &format!("120000 blob {oid}\tenlace.ts\n"));
    let sha = e.git(&["commit-tree", &arbol, "-m", "Enlace"], "");
    let i = lectura::calcular(&e.repo, &sha, Instant::now()).unwrap();
    assert!(i.archivos.is_empty()); assert!(i.parcial);
    let clave = format!("privada-{}", uuid::Uuid::new_v4());
    crate::secretos::guardar("DIRECTORIO_TEST", &clave).unwrap();
    let p = format!("{clave}.ts"); e.commit(&[(&p, "// omitido".into())]);
    let v = e.accion("directorio_calcular"); assert!(v["indice"]["archivos"].as_array().unwrap().is_empty());
    assert!(!fs::read_to_string(ruta(&e.data, &e.repo).unwrap()).unwrap().contains(&clave));
    crate::secretos::borrar("DIRECTORIO_TEST");
    let ruta = ruta(&e.data, &e.repo).unwrap(); fs::remove_file(&ruta).unwrap();
    let fuera = e.raiz.join("fuera.json"); fs::write(&fuera, "conservar").unwrap();
    std::os::unix::fs::symlink(&fuera, &ruta).unwrap();
    assert!(crate::cerebro::comando(&e.data, "directorio_calcular", json!({"repo":e.repo})).is_err());
    assert_eq!(fs::read_to_string(fuera).unwrap(), "conservar");
}
