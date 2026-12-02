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
fn seleccion_prioriza_lecciones_excluye_manuales_propias_y_corta_sin_saltar() {
    let e = Entorno::nuevo(); e.activar();
    let data = e.data.join("cerebro");
    let ruta = almacen::ruta(&data, &e.repo).unwrap();
    let nota = |id: &str, texto: String, tarea: &str, caduca: Option<u64>| notas::Nota {
        id: id.into(), tipo: if caduca.is_some() { "leccion" } else { "decision" }.into(),
        texto, tarea: tarea.into(), caduca, archivos: vec![],
    };
    almacen::cambiar(&data, &ruta, |d| {
        d.notas = vec![nota("leccion", "Error previo".into(), "actual", Some(lecciones::ahora() + 1000)),
            nota("propia", "Nota propia".into(), "actual", None),
            nota("ajena", "Nota ajena reciente".into(), "otra", None)];
        Ok(())
    }).unwrap();
    let contexto = notas::contexto(&data, &e.tarea("actual")).unwrap();
    assert_eq!(contexto.len(), 3);
    assert!(contexto[1].texto.contains("Error previo"));
    assert!(contexto[2].texto.contains("Nota ajena reciente"));
    assert!(!contexto.iter().any(|b| b.texto.contains("Nota propia")));
    almacen::cambiar(&data, &ruta, |d| {
        d.notas = vec![nota("breve", "Nota breve que cabría al final".into(), "otra", None),
            nota("propia", "Nota manual de esta tarea".into(), "actual", None)];
        for i in 0..6 {
            d.notas.push(nota(&format!("leccion-{i}"), format!("{i}{}", "x".repeat(1899)),
                "actual", Some(lecciones::ahora() + 1000)));
        }
        Ok(())
    }).unwrap();
    let contexto = notas::contexto(&data, &e.tarea("actual")).unwrap();
    let ids: Vec<_> = contexto.iter().skip(1).map(|b| serde_json::from_str::<Value>(&b.texto).unwrap()["id"].as_str().unwrap().to_string()).collect();
    assert_eq!(ids, ["leccion-5", "leccion-4", "leccion-3", "leccion-2", "leccion-1"]);
    // La nota breve cabe en el margen restante, pero no se salta la lección que excedió el presupuesto.
    assert!(!contexto.iter().any(|b| b.texto.contains("Nota breve") || b.texto.contains("Nota manual")));
}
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
        almacen::cambiar(data, ruta, |d| { d.notas.push(notas::Nota { id:format!("{i}"), tipo:"avance".into(), texto:"a".repeat(2000), archivos:vec![], tarea:format!("{i}"), caduca:None }); Ok(()) }).unwrap();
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

#[test]
fn lecciones_reciben_reintento_relacionadas_caducan_y_se_olvidan() {
    use crate::mission_orchestration::{ResultadoPruebasAisladas, RespuestaAuditor, HallazgoAuditor};
    let e = Entorno::nuevo(); let _ambito = ambito(Some(&e.data));
    let data = e.data.join("cerebro");
    let t = e.tarea("intento");
    let salida = Ok(ResultadoPruebasAisladas { ok:false, passed:0, failed:1, output:"expected 2, got 1".into() });
    lecciones::pruebas(Some(&t), &t.archivos, &salida).unwrap();
    assert!(!e.data.exists());
    e.activar();
    for id in ["intento", "otro-intento"] {
        lecciones::pruebas(Some(&e.tarea(id)), &["src/panel.ts".into()], &salida).unwrap();
    }
    let listado = comando(&data, "listar", json!({"repo":e.repo})).unwrap();
    assert_eq!(listado["notas"].as_array().unwrap().len(), 1);
    let registro = crate::contratos::modulos();
    assert!(registro.preparar(&e.tarea("otro-intento")).0.contains("expected 2, got 1"));
    assert!(registro.preparar(&e.tarea("relacionada")).0.contains("expected 2, got 1"));
    let mut ajena = e.tarea("ajena"); ajena.archivos = vec!["docs/**".into()];
    assert!(!registro.preparar(&ajena).0.contains("expected 2, got 1"));
    comando(&data, "borrar", json!({"repo":e.repo,"id":listado["notas"][0]["id"]})).unwrap();
    assert!(!registro.preparar(&e.tarea("otro-intento")).0.contains("expected 2, got 1"));
    let auditoria = Ok(RespuestaAuditor { verdict:crate::mission::VeredictoAuditoria::Repair,
        findings:vec![HallazgoAuditor { file:"src/panel.ts".into(), message:"Falta validar el límite".into(), severity:None }] });
    lecciones::auditoria(Some(&t), &["src/panel.ts".into()], &auditoria).unwrap();
    assert!(registro.preparar(&t).0.contains("Falta validar el límite"));
    let ruta = almacen::ruta(&data, &e.repo).unwrap();
    almacen::cambiar(&data, &ruta, |d| { d.notas[0].caduca = Some(1); Ok(()) }).unwrap();
    assert!(comando(&data, "listar", json!({"repo":e.repo})).unwrap()["notas"].as_array().unwrap().is_empty());
    assert!(!registro.preparar(&t).0.contains("Falta validar el límite"));
    lecciones::auditoria(Some(&t), &["src/panel.ts".into()], &auditoria).unwrap();
    almacen::cambiar(&data, &ruta, |d| {
        for i in 0..16 { d.notas.push(notas::Nota { id:format!("manual-{i}"), tipo:"avance".into(), texto:"m".repeat(1900), archivos:vec![], tarea:"otra".into(), caduca:None }); }
        Ok(())
    }).unwrap();
    let (contexto, h) = registro.preparar(&t);
    assert!(h.is_empty()); assert!(contexto.contains("Falta validar el límite"));
}

#[test]
fn interrupciones_no_se_convierten_en_lecciones_en_ninguna_etapa() {
    let e = Entorno::nuevo(); e.activar();
    let _ambito = ambito(Some(&e.data));
    let data = e.data.join("cerebro");
    let ruta = almacen::ruta(&data, &e.repo).unwrap();
    let anterior = fs::read(&ruta).unwrap();
    let t = e.tarea("interrumpida");
    for error in ["CEREBRO_CUPOS_ESPERA: sin cuota", "RUN_CANCELLED: cancelado"] {
        lecciones::implementacion(Some(&t), &t.archivos, Some(error)).unwrap();
        lecciones::pruebas(Some(&t), &t.archivos, &Err(error.into())).unwrap();
        lecciones::auditoria(Some(&t), &t.archivos, &Err(error.into())).unwrap();
        assert_eq!(fs::read(&ruta).unwrap(), anterior);
    }
    lecciones::auditoria(Some(&t), &t.archivos, &Err("AUDITOR_JSON_INVALID: respuesta ilegible".into())).unwrap();
    assert!(crate::contratos::modulos().preparar(&t).0.contains("AUDITOR_JSON_INVALID"));
}
#[test]
fn leccion_redactada_acotada_sin_duplicados_concurrencia_y_exito_sin_escritura() {
    use crate::mission_orchestration::ResultadoPruebasAisladas;
    let e = Entorno::nuevo(); e.activar();
    let data = e.data.join("cerebro"); let ruta = almacen::ruta(&data, &e.repo).unwrap();
    let clave = format!("privada-{}", uuid::Uuid::new_v4());
    crate::secretos::guardar("CEREBRO_LECCION_TEST", &clave).unwrap();
    let error = format!("{clave} ghp_noDebePersistir123 {} fin-del-fallo", "界".repeat(6000));
    std::thread::scope(|s| { for _ in 0..8 { s.spawn(|| {
        let _ambito = ambito(Some(&e.data));
        lecciones::pruebas(Some(&e.tarea("misma")), &["src/panel.ts".into()], &Err(error.clone())).unwrap();
    }); } });
    let bytes = fs::read_to_string(&ruta).unwrap();
    assert!(!bytes.contains(&clave)); assert!(!bytes.contains("noDebePersistir123"));
    let d = almacen::leer(&data, &ruta).unwrap();
    assert_eq!(d.notas.len(), 1); d.notas[0].validar().unwrap();
    assert!(d.notas[0].texto.ends_with("fin-del-fallo"));
    let _ambito = ambito(Some(&e.data));
    lecciones::pruebas(Some(&e.tarea("misma")), &[], &Ok(ResultadoPruebasAisladas { ok:true, passed:1, failed:0, output:"ok".into() })).unwrap();
    assert_eq!(fs::read_to_string(&ruta).unwrap(), bytes);
    comando(&data, "activar", json!({"repo":e.repo,"activo":false})).unwrap();
    lecciones::auditoria(Some(&e.tarea("misma")), &[], &Err("rechazo nuevo".into())).unwrap();
    assert_eq!(almacen::leer(&data, &ruta).unwrap().notas.len(), 1);
    crate::secretos::borrar("CEREBRO_LECCION_TEST");
}

#[test]
fn proveedor_real_guarda_el_fallo_y_lo_entrega_al_siguiente_prompt() {
    use crate::{agents::ConfigAgentes, isolation::{Aislamiento, SolicitudAislada, SalidaAislada},
        mission::AsignacionMision, mission_orchestration::ProveedorMision, proveedor_real::ProveedorMisionReal};
    use std::sync::{Arc, atomic::AtomicBool};
    struct Captura;
    impl Aislamiento for Captura {
        fn nombre(&self) -> &'static str { "captura-lecciones" }
        fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
            let prompt = sol.args.last().unwrap();
            if sol.programa == "captura-auditor" {
                assert!(!prompt.contains("TESTS_COMMAND_EMPTY"));
                return Ok(SalidaAislada { exit_code:0, stderr:String::new(),
                    stdout:r#"{"result":"{\"verdict\":\"REPAIR\",\"findings\":[{\"file\":\"src/panel.ts\",\"message\":\"Validar entrada del panel\",\"severity\":\"high\"}]}"}"#.into() });
            }
            assert!(prompt.contains("TESTS_COMMAND_EMPTY"));
            Err("prompt-verificado".into())
        }
    }
    let e = Entorno::nuevo();
    let base = crate::safe_git::inicializar_repo_desechable(&e.repo).unwrap();
    e.activar(); let _ambito = ambito(Some(&e.data));
    let cfg = ConfigAgentes { claude_bin:"captura-auditor".into(), codex_bin:"captura".into(), agy_bin:"captura".into(),
        home_dir:e.raiz.clone(), codex_home:e.raiz.clone(), claude_config_dir:e.raiz.clone(), agy_home:e.raiz.clone(),
        worktree:e.repo.clone(), permitir_llavero_agy:false, permitir_llavero_claude:false };
    let proveedor = ProveedorMisionReal::nuevo(cfg, Arc::new(Captura), vec![], false, Arc::new(AtomicBool::new(false)))
        .con_contexto_auditoria(base, vec!["src/panel.ts".into()]).con_tarea_modulos(e.tarea("uno"));
    assert_eq!(proveedor.correr_pruebas(&["src/panel.ts".into()]).unwrap_err(), "TESTS_COMMAND_EMPTY");
    let asig = AsignacionMision { id:"uno".into(), agent:"codex".into(), write_scope:vec!["src/panel.ts".into()], config:None };
    assert!(proveedor.implementar(&asig, "Panel", "Corregir", 1).unwrap_err().contains("prompt-verificado"));
    let pruebas = crate::mission_orchestration::ResultadoPruebasAisladas { ok:true, passed:1, failed:0, output:"ok".into() };
    assert_eq!(proveedor.auditar(&["src/panel.ts".into()], &pruebas, 0).unwrap().verdict, crate::mission::VeredictoAuditoria::Repair);
    assert!(crate::contratos::modulos().preparar(&e.tarea("uno")).0.contains("Validar entrada del panel"));
    assert_eq!(comando(&e.data.join("cerebro"), "listar", json!({"repo":e.repo})).unwrap()["notas"].as_array().unwrap().len(), 3);
}

#[test]
fn implementacion_guarda_diagnostico_y_omite_esperas_cancelacion_y_exito() {
    let e = Entorno::nuevo(); let _ambito = ambito(Some(&e.data));
    let t = e.tarea("reintento");
    lecciones::implementacion(Some(&t), &t.archivos, Some("fallo antes de activar")).unwrap();
    assert!(!e.data.exists());
    e.activar();
    lecciones::implementacion(Some(&t), &t.archivos, Some("SCOPE_VIOLATION: cambió un archivo ajeno")).unwrap();
    let contexto = crate::contratos::modulos().preparar(&t).0;
    assert!(contexto.contains("la implementación") && contexto.contains("SCOPE_VIOLATION"));
    let data = e.data.join("cerebro"); let ruta = almacen::ruta(&data, &e.repo).unwrap();
    let antes = fs::read(&ruta).unwrap();
    for error in [None, Some("RUN_CANCELLED: cancelada"), Some("CEREBRO_PREGUNTA: ¿Qué ruta?"), Some("CEREBRO_CUPOS_ESPERA: sin cuota")] {
        lecciones::implementacion(Some(&t), &t.archivos, error).unwrap();
    }
    assert_eq!(fs::read(&ruta).unwrap(), antes);
}

#[test]
fn limita_lecciones_sin_borrar_notas_manuales_ni_ocultar_errores_de_almacen() {
    let e = Entorno::nuevo(); e.activar(); let _ambito = ambito(Some(&e.data));
    let data = e.data.join("cerebro"); let ruta = almacen::ruta(&data, &e.repo).unwrap();
    almacen::cambiar(&data, &ruta, |d| {
        d.notas.push(notas::Nota { id:"manual".into(), tipo:"decision".into(), texto:"Conservar".into(), archivos:vec![], tarea:"uno".into(), caduca:None });
        for i in 0..64 { d.notas.push(notas::Nota { id:format!("auto-{i}"), tipo:"leccion".into(), texto:"Fallo".into(), archivos:vec![], tarea:"uno".into(), caduca:Some(lecciones::ahora() + 1000) }); }
        Ok(())
    }).unwrap();
    lecciones::pruebas(Some(&e.tarea("uno")), &[], &Err("fallo nuevo".into())).unwrap();
    let d = almacen::leer(&data, &ruta).unwrap();
    assert_eq!(d.notas.len(), 65);
    assert!(d.notas.iter().any(|n| n.id == "manual"));
    assert!(!d.notas.iter().any(|n| n.id == "auto-0"));
    fs::write(&ruta, b"{invalido").unwrap();
    let error = lecciones::auditoria(Some(&e.tarea("uno")), &[], &Err("rechazo".into())).unwrap_err();
    assert!(error.contains("CEREBRO_LECCION") && error.contains("\"nivel\":\"revisar\""));
    assert_eq!(fs::read(&ruta).unwrap(), b"{invalido");
}
