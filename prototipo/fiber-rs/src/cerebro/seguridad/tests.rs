use super::*;
use std::{fs, path::PathBuf, process::Command};
struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf, base: String }
impl Entorno {
    fn nuevo(archivos: &[(&str,&str)]) -> Self {
        let raiz = std::env::temp_dir().join(format!("seguridad-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo"); fs::create_dir_all(&repo).unwrap();
        let mut e = Self { data:raiz.join("data/cerebro"), raiz, repo, base:String::new() };
        e.git(&["init","-q"]);
        for (p,s) in archivos { e.escribir(p,s); }
        e.git(&["add","."]); e.git(&["commit","-qm","Base"]); e.base = e.git(&["rev-parse","HEAD"]); e
    }
    fn git(&self, args: &[&str]) -> String {
        let s = Command::new("git").current_dir(&self.repo).args(args)
            .env("GIT_CONFIG_GLOBAL","/dev/null").env("GIT_CONFIG_NOSYSTEM","1")
            .env("GIT_AUTHOR_NAME","Prueba").env("GIT_AUTHOR_EMAIL","prueba@local.invalid")
            .env("GIT_COMMITTER_NAME","Prueba").env("GIT_COMMITTER_EMAIL","prueba@local.invalid").output().unwrap();
        assert!(s.status.success()); String::from_utf8(s.stdout).unwrap().trim().into()
    }
    fn escribir(&self, p: &str, s: &str) { let ruta = self.repo.join(p); fs::create_dir_all(ruta.parent().unwrap()).unwrap(); fs::write(ruta,s).unwrap(); }
    fn tarea(&self) -> Tarea { Tarea { repo:self.repo.clone(),copia:self.repo.clone(),base_commit:self.base.clone(),tarea_id:"a6".into(),objetivo:"Seguridad".into(),archivos:vec!["**".into()] } }
    fn accion(&self, a: &str) -> Value { crate::cerebro::comando(&self.data,a,json!({"repo":self.repo})).unwrap() }
    fn informe(&self) -> Informe { analizar(&self.data,&self.tarea()).unwrap() }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }
#[test]
fn patrones_de_credenciales_y_texto_normal() {
    for s in ["password = 'literal-privado-123'", "PASSWORD=privado-1234", "\"client_secret\": \"privado-1234\"", "-----BEGIN PRIVATE KEY-----", "AKIAABCDEFGHIJKLMNOP", "ghp_credencialSimulada123"] { assert!(!seguro(s), "patrón no detectado"); }
    for s in ["const password = obtenerClave();", "password = '${ENTORNO}'", "const task = 'normal';"] { assert!(seguro(s)); }
}
#[test]
fn atributos_git_no_ocultan_secretos_ni_carpetas_con_codigo_generado() {
    let e = Entorno::nuevo(&[(".gitattributes","*.txt -diff\n"),("dist/a.txt","base\n")]);
    e.escribir("dist/a.txt","base\npassword = 'literal-privado-123'\n");
    let i = e.informe();
    assert_eq!(crate::contratos::veredicto(&i.hallazgos),Nivel::Rompe);
    assert_eq!(i.hallazgos[0].archivo.as_deref(),Some("dist/a.txt"));
}
#[test]
fn secretos_solo_agregados_y_sin_valor_en_informe() {
    let clave = format!("valor_privado_{}",uuid::Uuid::new_v4().simple());
    crate::secretos::guardar("SEGURIDAD_TEST",&clave).unwrap();
    let e = Entorno::nuevo(&[("a.txt",&format!("{clave}\nconservar\n"))]);
    let _ambito = crate::cerebro::ambito(e.data.parent());
    assert!(!crate::cerebro::comprobaciones_activas(&e.repo)); assert!(!e.data.exists());
    assert_eq!(e.accion("seguridad_estado")["activo"],false); assert!(!e.data.exists());
    e.escribir("a.txt",&format!("{clave}\nconservar\nnueva\n"));
    assert!(e.informe().hallazgos.is_empty());
    e.escribir("a.txt",&format!("{clave}\nconservar\n{clave}\n"));
    assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
    e.accion("seguridad_activar");
    assert!(crate::cerebro::comprobaciones_activas(&e.repo));
    let h = crate::contratos::modulos().comprobar(&e.tarea());
    assert_eq!(crate::contratos::veredicto(&h),Nivel::Rompe); assert_eq!(h[0].linea,Some(3));
    assert!(!serde_json::to_string(&h).unwrap().contains(&clave));
    e.accion("seguridad_desactivar"); assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
    crate::secretos::borrar("SEGURIDAD_TEST");
}
#[test]
fn dependencias_nuevas_osv_simulado_error_y_caducidad() {
    let e = Entorno::nuevo(&[("package.json",r#"{"dependencies":{"react":"1.0.0"}}"#)]);
    e.escribir("package.json",r#"{"dependencies":{"react":"1.0.0","axios":"1.2.3"}}"#);
    let i = e.informe(); assert_eq!(i.paquetes.len(),1); assert_eq!(i.paquetes[0].nombre,"axios");
    assert_eq!(crate::contratos::veredicto(&i.hallazgos),Nivel::Revisar);
    let p = i.paquetes[0].clone();
    for (vulnerable,edad,nivel) in [(true,0,Nivel::Rompe),(false,0,Nivel::Bien),(false,86401,Nivel::Revisar)] {
        guardar_respuestas(&e.data,&e.repo,vec![Respuesta { paquete:p.clone(),vulnerable,consultado:super::super::lecciones::ahora()-edad }]).unwrap();
        assert_eq!(crate::contratos::veredicto(&e.informe().hallazgos),nivel);
    }
    guardar_respuestas(&e.data,&e.repo,vec![]).unwrap();
    assert_eq!(crate::contratos::veredicto(&e.informe().hallazgos),Nivel::Revisar);
    e.escribir("package.json",r#"{"dependencies":{"react":"1.0.0","axios":"1.2.4"}}"#);
    guardar_respuestas(&e.data,&e.repo,vec![Respuesta { paquete:p,vulnerable:false,consultado:super::super::lecciones::ahora() }]).unwrap();
    assert_eq!(crate::contratos::veredicto(&e.informe().hallazgos),Nivel::Revisar);
}
#[test]
fn cambios_solo_en_bloqueos_llegan_al_panel_y_a_la_compuerta() {
    for (ruta, antes, despues, nombre, eco) in [
        ("bun.lock", r#"{"lockfileVersion":1,"packages":{"react":["react@1.0.0","",{}]},}"#,
            r#"{"lockfileVersion":1,"packages":{"react":["react@1.0.0","",{}],"alias":["reactt@1.2.3","",{}],},}"#, "reactt", "npm"),
        ("package-lock.json", r#"{"lockfileVersion":3,"packages":{"":{},"node_modules/react":{"version":"1.0.0"}}}"#,
            r#"{"lockfileVersion":3,"packages":{"":{},"node_modules/react":{"version":"1.0.0"},"node_modules/axios":{"version":"1.2.3"}}}"#, "axios", "npm"),
        ("Cargo.lock", "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n",
            "version = 4\n\n[[package]]\nname = \"serde\"\nversion = \"1.0.0\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n\n[[package]]\nname = \"reqwest\"\nversion = \"1.2.3\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\n", "reqwest", "crates.io"),
    ] {
        let e = Entorno::nuevo(&[(ruta, antes)]);
        e.escribir(ruta, despues);
        let i = e.informe();
        assert_eq!(i.paquetes.len(), 1, "{ruta}");
        assert_eq!(i.paquetes[0], Paquete { ecosistema:eco.into(), nombre:nombre.into(), version:"1.2.3".into() });
        guardar_respuestas(&e.data, &e.repo, vec![Respuesta { paquete:i.paquetes[0].clone(), vulnerable:true, consultado:super::super::lecciones::ahora() }]).unwrap();
        assert_eq!(e.accion("seguridad_analizar")["hallazgos"].as_array().unwrap().last().unwrap()["nivel"], "rompe");
        let _ambito = crate::cerebro::ambito(e.data.parent());
        assert!(crate::contratos::modulos().comprobar(&e.tarea()).is_empty());
        e.accion("seguridad_activar");
        assert_eq!(crate::contratos::veredicto(&crate::contratos::modulos().comprobar(&e.tarea())), Nivel::Rompe);
        e.git(&["add", "."]); e.git(&["commit", "-qm", "Bloqueo"]);
        let candidato = e.git(&["rev-parse", "HEAD"]);
        assert!(crate::contratos::motor::comprobar_integracion(e.tarea(), &candidato).unwrap_err().contains("rompe"));
    }
}
#[test]
fn bloqueos_no_interpretables_no_dan_bien() {
    for (ruta, texto) in [("bun.lock", "{roto"), ("Cargo.lock", "version = 99"),
        ("package-lock.json", r#"{"lockfileVersion":1,"dependencies":{}}"#),
        ("yarn.lock", "# cambio"), ("pnpm-lock.yaml", "lockfileVersion: '9.0'"), ("uv.lock", "version = 1")] {
        let e = Entorno::nuevo(&[("base.txt", "base")]);
        e.escribir(ruta, texto);
        assert_eq!(crate::contratos::veredicto(&e.informe().hallazgos), Nivel::Revisar, "{ruta}");
    }
}
#[test]
fn bloqueos_del_proyecto_y_aliases_conservan_la_identidad_real() {
    for (ruta, texto) in [("bun.lock", include_str!("../../../../bun.lock")),
        ("Cargo.lock", include_str!("../../../Cargo.lock"))] {
        let (paquetes, parcial) = paquetes::extraer(ruta, texto);
        assert!(!parcial, "{ruta}"); assert!(!paquetes.is_empty());
        assert!(paquetes.iter().all(paquetes::valido));
    }
    let texto = r#"{"lockfileVersion":3,"packages":{"node_modules/alias":{"name":"reactt","version":"1.2.3"},"node_modules/a/node_modules/@scope/pkg":{"version":"2.0.0"}}}"#;
    let (p, parcial) = paquetes::extraer("npm-shrinkwrap.json", texto);
    assert!(!parcial);
    assert!(p.iter().any(|p| p.nombre == "reactt" && paquetes::parecido(p)));
    assert!(p.iter().any(|p| p.nombre == "@scope/pkg"));
    for texto in [r#"{"lockfileVersion":2,"packages":{"pkg":["pkg@https://local.invalid/a", "", {}]}}"#,
        r#"{"lockfileVersion":2,"packages":{"pkg":["pkg@1.2.3", "", {"literal":"a,}\\\""}]},}"#] {
        let (p, parcial) = paquetes::extraer("bun.lock", texto);
        assert_eq!(p.len(), 1);
        assert_eq!(parcial, texto.contains("https://"));
    }
    for texto in ["version = 4\n[[package]]\nname = \"pkg\"", "version = 4\n[[package]]\nname = \"pkg\"\nversion = \"1.2.3\"\nsource = \"git+https://local.invalid\"",
        "version = 4\n[[package]]\nname = \"pkg\"\nversion = \"1.2.3\"\ndependencies = ["] {
        assert!(paquetes::extraer("Cargo.lock", texto).1);
    }
}
#[test]
fn manifiestos_y_nombres_populares_no_prometen_versiones_de_rangos() {
    for v in ["^1.2.3","1","1.2","latest","file:../local","npm:otro@1.2.3"] {
        let (p, parcial) = paquetes::extraer("package.json", &json!({"dependencies":{"react":v}}).to_string());
        assert!(parcial); assert_eq!(p[0].version,"sin-version-exacta");
    }
    for (ruta,texto,eco,nombre) in [
        ("package.json",r#"{"devDependencies":{"reactt":"^1.2.3"}}"#,"npm","reactt"),
        ("Cargo.toml","[dependencies]\nsered = '=1.2.3'","crates.io","sered"),
        ("requirements-dev.txt","requsets==1.2.3 # comentario","PyPI","requsets"),
    ] {
        let e = Entorno::nuevo(&[("base.txt","base")]); e.escribir(ruta,texto);
        let i = e.informe(); assert_eq!(i.paquetes[0].ecosistema,eco); assert_eq!(i.paquetes[0].nombre,nombre);
        assert_eq!(crate::contratos::veredicto(&i.hallazgos),Nivel::Rompe);
    }
    for (ruta,texto) in [("Cargo.toml","[dependencies]\nserde = { version = '1', features = ['derive'] }"), ("requirements.txt","-r otro.txt"),("package.json","{roto")] {
        assert!(paquetes::extraer(ruta,texto).1);
    }
    for n in ["react","react-dom","requests","numpy"] {
        let eco = if n == "requests" || n == "numpy" { "PyPI" } else { "npm" };
        assert!(!paquetes::parecido(&Paquete { ecosistema:eco.into(),nombre:n.into(),version:"1.0.0".into() }));
    }
}
#[test]
fn candidato_exacto_no_se_salta_la_integracion_y_almacen_danado() {
    let e = Entorno::nuevo(&[("base.txt","base")]); e.accion("seguridad_activar");
    let _ambito = crate::cerebro::ambito(e.data.parent());
    e.escribir("package.json",r#"{"dependencies":{"reactt":"1.2.3"}}"#);
    e.git(&["add","."]); e.git(&["commit","-qm","Candidato"]);
    let candidato = e.git(&["rev-parse","HEAD"]);
    e.escribir("package.json",r#"{}"#);
    let error = crate::contratos::motor::comprobar_integracion(e.tarea(),&candidato).unwrap_err();
    assert!(error.contains("cerebro.seguridad") && error.contains("rompe"));
    let ruta = fs::read_dir(e.data.join("seguridad")).unwrap().map(|e| e.unwrap().path()).find(|p| p.extension().is_some_and(|e| e == "json")).unwrap();
    fs::write(&ruta,"{roto").unwrap();
    assert!(crate::cerebro::comprobaciones_activas(&e.repo));
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data,&e.tarea())),Nivel::Revisar);
    assert_eq!(fs::read_to_string(ruta).unwrap(),"{roto");
}
#[cfg(unix)]
#[test]
fn enlaces_y_limites_no_se_convierten_en_bien() {
    let e = Entorno::nuevo(&[("base.txt","base")]); e.accion("seguridad_activar");
    fs::write(e.raiz.join("fuera"),"conservar").unwrap();
    std::os::unix::fs::symlink(e.raiz.join("fuera"),e.repo.join("enlace")).unwrap();
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data,&e.tarea())),Nivel::Revisar);
    fs::remove_file(e.repo.join("enlace")).unwrap();
    e.escribir("grande.txt",&"x".repeat(256*1024+1));
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data,&e.tarea())),Nivel::Revisar);
    assert_eq!(fs::read_to_string(e.raiz.join("fuera")).unwrap(),"conservar");
    fs::remove_dir_all(e.data.join("seguridad")).unwrap();
    std::os::unix::fs::symlink(e.raiz.join("no-existe"),e.data.join("seguridad")).unwrap();
    assert_eq!(crate::contratos::veredicto(&comprobar(&e.data,&e.tarea())),Nivel::Revisar);
}
