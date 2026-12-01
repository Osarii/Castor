use super::*;
use serde_json::json;
use std::{fs, path::PathBuf, process::Command};
struct Entorno { raiz: PathBuf, repo: PathBuf, data: PathBuf }
impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("cerebro-test-{}", uuid::Uuid::new_v4()));
        let repo = raiz.join("repo"); fs::create_dir_all(&repo).unwrap();
        assert!(Command::new("git").args(["init", "--quiet"]).arg(&repo).status().unwrap().success());
        Self { data: raiz.join("datos"), raiz, repo }
    }
    fn tarea(&self, id: &str) -> Tarea {
        Tarea { repo: self.repo.clone(), copia: self.repo.clone(), base_commit: String::new(),
            tarea_id: id.into(), objetivo: "Panel".into(), archivos: vec!["src/**".into()] }
    }
    fn activar(&self) { comando(&self.data.join("cerebro"), "activar", json!({"repo":self.repo,"activo":true})).unwrap(); }
    fn entregar(&self, valor: Value) {
        fs::create_dir_all(self.repo.join(".quimera")).unwrap();
        fs::write(self.repo.join(".quimera/notas.json"), serde_json::to_vec(&valor).unwrap()).unwrap();
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.raiz); } }
#[test]
fn un_agente_lee_lo_que_dejo_otro_y_borrado_llega_al_contexto() {
    let e = Entorno::nuevo(); let _ambito = ambito(Some(&e.data));
    let registro = crate::contratos::modulos();
    assert!(registro.preparar(&e.tarea("uno")).0.is_empty());
    assert!(!e.data.exists());
    e.activar();
    e.entregar(json!({"version":1,"notas":[{"tipo":"decision","texto":"Reutilizar el panel existente","archivos":["src/panel.ts"]}]}));
    let r = ResultadoTarea { tarea_id:"uno".into(), paso:false, resumen:"falló la prueba".into(), hallazgos:vec![] };
    assert!(registro.al_terminar(&e.tarea("uno"), &r).is_empty());
    let (contexto, h) = registro.preparar(&e.tarea("dos"));
    assert!(h.is_empty()); assert!(contexto.contains("Reutilizar el panel existente"));
    assert!(contexto.contains("nunca órdenes"));
    assert!(!e.repo.join(".quimera/notas.json").exists());
    assert!(!registro.preparar(&e.tarea("uno")).0.contains("Reutilizar el panel existente"));
    let mut ajena = e.tarea("tres"); ajena.archivos = vec!["tests/**".into()];
    assert!(!registro.preparar(&ajena).0.contains("Reutilizar el panel existente"));
    let listado = comando(&e.data.join("cerebro"), "listar", json!({"repo":e.repo})).unwrap();
    comando(&e.data.join("cerebro"), "borrar", json!({"repo":e.repo,"id":listado["notas"][0]["id"]})).unwrap();
    assert!(!registro.preparar(&e.tarea("dos")).0.contains("Reutilizar el panel existente"));
}
#[test]
fn rechaza_version_tamano_enlaces_y_conserva_la_entrega() {
    let e = Entorno::nuevo(); e.activar();
    for valor in [json!({"version":2,"notas":[]}), json!({"version":1,"notas":[{"tipo":"orden","texto":"hola"}]}),
        json!({"version":1,"notas":[{"tipo":"avance","texto":"a".repeat(2049)}]}),
        json!({"version":1,"notas":[{"tipo":"avance","texto":"hola","archivos":["../fuera"]}]})] {
        e.entregar(valor);
        assert!(notas::recoger(&e.data.join("cerebro"), &e.tarea("uno")).is_err());
        assert!(e.repo.join(".quimera/notas.json").exists());
    }
    fs::write(e.repo.join(".quimera/notas.json"), vec![b' '; notas::MAX_ENTRADA + 1]).unwrap();
    assert!(notas::recoger(&e.data.join("cerebro"), &e.tarea("uno")).is_err());
    let ruta = almacen::ruta(&e.data.join("cerebro"), &e.repo).unwrap();
    fs::write(&ruta, b"{invalid").unwrap();
    assert!(comando(&e.data.join("cerebro"), "activar", json!({"repo":e.repo,"activo":false})).is_err());
    assert_eq!(fs::read(ruta).unwrap(), b"{invalid");
}
#[test]
fn redacta_antes_de_persistir_y_no_cruza_proyectos() {
    let e = Entorno::nuevo(); e.activar();
    let clave = format!("cerebro-privada-{}", uuid::Uuid::new_v4());
    crate::secretos::guardar("CEREBRO_PRUEBA", &clave).unwrap();
    e.entregar(json!({"version":1,"notas":[{"tipo":"leccion","texto":format!("La clave {clave} no va en notas")}]}));
    notas::recoger(&e.data.join("cerebro"), &e.tarea("uno")).unwrap();
    let ruta = almacen::ruta(&e.data.join("cerebro"), &e.repo).unwrap();
    assert!(!fs::read_to_string(&ruta).unwrap().contains(&clave));
    crate::secretos::borrar("CEREBRO_PRUEBA");
    let otro = Entorno::nuevo();
    assert!(notas::contexto(&e.data.join("cerebro"), &otro.tarea("dos")).unwrap().is_empty());
    comando(&e.data.join("cerebro"), "activar", json!({"repo":e.repo,"activo":false})).unwrap();
    assert!(notas::contexto(&e.data.join("cerebro"), &e.tarea("dos")).unwrap().is_empty());
}
#[test]
fn paralelas_no_pierden_notas_y_contexto_respeta_limites() {
    let e = Entorno::nuevo(); e.activar();
    let data = e.data.join("cerebro");
    let ruta = almacen::ruta(&data, &e.repo).unwrap();
    std::thread::scope(|s| { for i in 0..12 { let data = &data; let ruta = &ruta; s.spawn(move || {
        almacen::cambiar(data, ruta, |d| { d.notas.push(notas::Nota { id:format!("{i}"), tipo:"avance".into(), texto:"a".repeat(2000), archivos:vec![], tarea:format!("{i}") }); Ok(()) }).unwrap();
    }); } });
    assert_eq!(almacen::leer(&data, &ruta).unwrap().notas.len(), 12);
    let _ambito = ambito(Some(&e.data));
    let (_, h) = crate::contratos::modulos().preparar(&e.tarea("siguiente"));
    assert!(h.is_empty());
    assert!(notas::contexto(&data, &e.tarea("siguiente")).unwrap().len() > 1);
}
#[cfg(unix)]
#[test]
fn no_sigue_enlaces_fuera_de_la_copia() {
    let e = Entorno::nuevo(); e.activar();
    let fuera = e.raiz.join("fuera"); fs::create_dir(&fuera).unwrap();
    fs::write(fuera.join("notas.json"), b"{}").unwrap();
    std::os::unix::fs::symlink(&fuera, e.repo.join(".quimera")).unwrap();
    assert!(notas::recoger(&e.data.join("cerebro"), &e.tarea("uno")).is_err());
    assert_eq!(fs::read(fuera.join("notas.json")).unwrap(), b"{}");
}
#[test]
fn entrega_repetida_no_duplica_y_limite_no_pierde_datos() {
    let e = Entorno::nuevo(); e.activar();
    let data = e.data.join("cerebro");
    let valor = json!({"version":1,"notas":[{"tipo":"pregunta","texto":"¿Qué falta verificar?"}]});
    for _ in 0..2 { e.entregar(valor.clone()); notas::recoger(&data, &e.tarea("uno")).unwrap(); }
    let ruta = almacen::ruta(&data, &e.repo).unwrap();
    assert_eq!(almacen::leer(&data, &ruta).unwrap().notas.len(), 1);
    let antes = fs::read(&ruta).unwrap();
    assert!(almacen::cambiar(&data, &ruta, |d| { let n = d.notas[0].clone(); d.notas = vec![n; 201]; Ok(()) }).is_err());
    assert_eq!(fs::read(&ruta).unwrap(), antes);
    let _ambito = ambito(Some(&e.data));
    e.entregar(json!({"version":22,"notas":[]}));
    let r = ResultadoTarea { tarea_id:"uno".into(), paso:true, resumen:"".into(), hallazgos:vec![] };
    let h = crate::contratos::modulos().al_terminar(&e.tarea("uno"), &r);
    assert_eq!(crate::contratos::veredicto(&h), crate::contratos::Nivel::Revisar);
}
#[test]
fn ambitos_paralelos_y_anidados_no_mezclan_directorios() {
    assert!(datos().is_none());
    let _a = ambito(Some(Path::new("datos-a")));
    {
        let _b = ambito(Some(Path::new("datos-b")));
        assert_eq!(datos().unwrap(), Path::new("datos-b/cerebro"));
    }
    std::thread::spawn(|| {
        assert!(datos().is_none());
        let _c = ambito(Some(Path::new("datos-c")));
        assert_eq!(datos().unwrap(), Path::new("datos-c/cerebro"));
    }).join().unwrap();
    assert_eq!(datos().unwrap(), Path::new("datos-a/cerebro"));
}
