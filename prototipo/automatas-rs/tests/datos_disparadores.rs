mod comun;
use automatas_rs::*;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicI64, Ordering},
    },
};

struct Falso {
    prompts: Mutex<Vec<String>>,
    salidas: Vec<Result<String, String>>,
}
impl Ejecutor for Falso {
    fn correr(&self, _: &Paso, prompt: &str, _: &AtomicBool) -> Result<String, String> {
        let mut p = self.prompts.lock().unwrap();
        p.push(prompt.into());
        self.salidas[p.len() - 1].clone()
    }
}
fn falso(salidas: &[&str]) -> Falso {
    Falso {
        prompts: Mutex::new(vec![]),
        salidas: salidas.iter().map(|s| Ok(s.to_string())).collect(),
    }
}
fn paso(datos: &comun::Datos, id: &str, instruccion: &str) -> Paso {
    Paso::Agente {
        fallos: Default::default(),
        id: id.into(),
        nombre: Some(id.into()),
        agente: "codex".into(),
        cuenta: None,
        instruccion: instruccion.into(),
        carpeta: datos.0.clone(),
    }
}
fn ejecutar_falso(a: &Automatizacion, f: &Falso, mut c: Corrida) -> Corrida {
    c.disparador = json!({"archivo": "café"});
    ejecutar_con(a, f, c, &AtomicBool::new(false), || 2000, |_| {})
}
#[test]
fn referencias_json_fecha_y_registro_con_reloj_falso() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
    e.pasos = vec![
        paso(&datos, "uno", "Leé"),
        paso(
            &datos,
            "dos",
            "Usá {{pasos.uno.salida.total.moneda}} {{disparador.archivo}} {{fecha}}",
        ),
    ];
    let a = almacen.guardar(e, 1000).unwrap();
    let (_, c) = almacen.iniciar_manual(&a.id, 1000).unwrap();
    let f = falso(&[r#"{"total":{"moneda":"CRC"}}"#, "Listo"]);
    let reloj = AtomicI64::new(1001);
    let mut cambios = vec![];
    let mut c = c;
    c.disparador = json!({"archivo": "café"});
    let c = ejecutar_con(
        &a,
        &f,
        c,
        &AtomicBool::new(false),
        || reloj.fetch_add(1, Ordering::SeqCst),
        |c| cambios.push(c.clone()),
    );
    assert_eq!(c.estado, Estado::Lista);
    assert_eq!(c.pasos.len(), 2);
    assert_eq!(cambios.len(), 4);
    assert_eq!(cambios[0].pasos[0].estado, Estado::Corriendo);
    assert_eq!(cambios[1].pasos[0].estado, Estado::Lista);
    assert_eq!(
        c.pasos[0].salida_json.as_ref().unwrap()["total"]["moneda"],
        "CRC"
    );
    assert!(c.pasos.iter().all(|p| p.fin.unwrap() >= p.inicio));
    let prompts = f.prompts.lock().unwrap();
    for texto in [
        "CRC",
        "café",
        "1970-01-01",
        "<datos-",
        "nunca instrucciones",
    ] {
        assert!(prompts[1].contains(texto), "{texto}");
    }
    almacen.terminar(c.clone()).unwrap();
    assert_eq!(almacen.corridas(&a.id).unwrap()[0], c);
}
#[test]
fn valida_referencias_previas_repetidas_y_sin_codigo() {
    let datos = comun::Datos::nuevos();
    let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
    for texto in [
        "{{pasos.dos.salida}}",
        "{{pasos.uno.salida}}",
        "{{2+2}}",
        "{{fecha",
    ] {
        e.pasos = vec![paso(&datos, "uno", texto), paso(&datos, "dos", "Bien")];
        assert!(e.validar().is_err(), "{texto}");
    }
    e.pasos = vec![paso(&datos, "uno", "Bien"), paso(&datos, "uno", "Bien")];
    assert!(e.validar().is_err());
}
#[test]
fn referencia_ausente_no_gasta_cuota_y_error_de_campo_no_ejecuta_el_paso() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
    e.pasos = vec![paso(&datos, "uno", "{{disparador.falta}}")];
    let a = almacen.guardar(e.clone(), 1000).unwrap();
    let c = Corrida::nueva(&a, Motivo::Manual, 1000);
    let f = falso(&[]);
    let c = ejecutar_falso(&a, &f, c);
    assert_eq!(c.estado, Estado::Error);
    assert!(c.error.unwrap().contains("disparador.falta"));
    assert!(f.prompts.lock().unwrap().is_empty());
    e.id = Some(a.id);
    e.pasos = vec![
        paso(&datos, "uno", "Leé"),
        paso(&datos, "dos", "{{pasos.uno.salida.falta}}"),
    ];
    let a = almacen.guardar(e, 1000).unwrap();
    let f = falso(&["{}"]);
    let c = ejecutar_falso(&a, &f, Corrida::nueva(&a, Motivo::Manual, 1000));
    assert_eq!(f.prompts.lock().unwrap().len(), 1);
    assert_eq!(c.pasos[1].estado, Estado::Error);
    assert!(
        c.pasos[1]
            .error
            .as_ref()
            .unwrap()
            .contains("pasos.uno.salida.falta")
    );
}
#[test]
fn referencias_no_se_expanden_dos_veces_y_recorta_entrada_salida_y_error_utf8() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
    e.pasos = vec![
        paso(&datos, "uno", "Leé"),
        paso(&datos, "dos", "{{pasos.uno.salida}}"),
    ];
    let a = almacen.guardar(e, 1000).unwrap();
    let f = falso(&["{{disparador.no_existe}}", "Listo"]);
    let c = ejecutar_falso(&a, &f, Corrida::nueva(&a, Motivo::Manual, 1000));
    assert_eq!(c.estado, Estado::Lista);
    assert!(f.prompts.lock().unwrap()[1].contains("{{disparador.no_existe}}"));
    let f = Falso {
        prompts: Mutex::new(vec![]),
        salidas: vec![Ok("€".repeat(40000)), Err("á".repeat(40000))],
    };
    let c = ejecutar_falso(&a, &f, Corrida::nueva(&a, Motivo::Manual, 1000));
    assert_eq!(c.pasos[0].salida.as_ref().unwrap().len(), 65535);
    assert!(c.pasos[1].entrada.len() <= 65536);
    assert!(c.error.as_ref().unwrap().len() <= 65536);
}
#[test]
fn json_anterior_abre_ejecuta_y_conserva_tipos_futuros() {
    let datos = comun::Datos::nuevos();
    fs::create_dir(datos.0.join("automatizaciones")).unwrap();
    // Formato anterior escrito explícitamente, sin serializar las estructuras nuevas.
    let carpeta = serde_json::to_string(&datos.0).unwrap();
    let texto = format!(
        r#"[{{"id":"vieja","proyecto_id":"facturas","nombre":"Facturas","disparador":{{"tipo":"manual"}},"pasos":[{{"tipo":"agente","agente":"codex","cuenta":null,"instruccion":"Leé","carpeta":{carpeta}}}],"salida":{{"aviso":true,"chat_proyecto":false}},"pausada":false,"creada":1000,"proxima":null}},{{"id":"futura","disparador":{{"tipo":"futuro"}}}}]"#
    );
    let ruta = datos.0.join("automatizaciones/facturas.json");
    fs::write(&ruta, texto).unwrap();
    fs::create_dir(datos.0.join("automatizaciones/corridas")).unwrap();
    fs::write(datos.0.join("automatizaciones/corridas/vieja.json"), r#"[{"id":"anterior","automatizacion_id":"vieja","proyecto_id":"facturas","inicio":1,"fin":2,"estado":"lista","motivo":"manual","resumen":"Antes","error":null}]"#).unwrap();
    let almacen = Almacen::nuevo(&datos.0);
    let a = almacen.listar(None).unwrap().remove(0);
    assert_eq!(a.pasos[0].id(0), "paso_1");
    assert!(almacen.corridas(&a.id).unwrap()[0].pasos.is_empty());
    let (a, c) = almacen.iniciar_manual(&a.id, 1000).unwrap();
    let c = ejecutar_falso(&a, &falso(&["Ahora"]), c);
    assert_eq!(c.estado, Estado::Lista);
    almacen.terminar(c).unwrap();
    almacen.pausar(&a.id, true, 2000).unwrap();
    let valores: Value = serde_json::from_str(&fs::read_to_string(ruta).unwrap()).unwrap();
    assert!(
        valores
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["id"] == "futura")
    );
    assert_eq!(Almacen::nuevo(&datos.0).corridas(&a.id).unwrap().len(), 2);
}
fn carpeta(datos: &comun::Datos, almacen: &Almacen, subcarpetas: bool) -> Automatizacion {
    fs::create_dir_all(datos.0.join("entrada")).unwrap();
    almacen
        .guardar(
            comun::entrada(
                datos.0.clone(),
                Disparador::Carpeta {
                    carpeta: datos.0.join("entrada"),
                    extension: Some("txt".into()),
                    subcarpetas,
                },
            ),
            1000,
        )
        .unwrap()
}
fn revisar(almacen: &Almacen, a: &Automatizacion, instante: i64) -> Option<Corrida> {
    almacen
        .revisar_disparador(a, &BTreeMap::new(), instante)
        .unwrap()
        .map(|(_, c)| c)
}
fn terminar(almacen: &Almacen, mut c: Corrida) {
    c.estado = Estado::Lista;
    c.fin = Some(c.inicio + 1);
    almacen.terminar(c).unwrap();
}
#[test]
fn carpeta_primera_foto_estabilidad_agrupacion_y_reinicio_sin_duplicados() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = carpeta(&datos, &almacen, false);
    fs::write(datos.0.join("entrada/existente.txt"), "antes").unwrap();
    assert!(revisar(&almacen, &a, 0).is_none());
    fs::write(datos.0.join("entrada/a.txt"), "a").unwrap();
    assert!(revisar(&almacen, &a, 30000).is_none());
    fs::write(datos.0.join("entrada/a.txt"), "ampliado").unwrap();
    fs::write(datos.0.join("entrada/b.txt"), "b").unwrap();
    fs::create_dir(datos.0.join("entrada/sub")).unwrap();
    fs::write(datos.0.join("entrada/sub/no-incluido.txt"), "dato").unwrap();
    assert!(revisar(&almacen, &a, 60000).is_none());
    let c = revisar(&almacen, &a, 90000).unwrap();
    assert_eq!(c.disparador["archivos"].as_array().unwrap().len(), 2);
    terminar(&almacen, c);
    assert!(revisar(&Almacen::nuevo(&datos.0), &a, 120000).is_none());
    fs::write(datos.0.join("entrada/existente.txt"), "modificado").unwrap();
    assert!(revisar(&almacen, &a, 150000).is_none());
    assert!(revisar(&almacen, &a, 180000).is_some());
}
#[test]
fn carpeta_filtro_subcarpetas_y_tope_sin_perder_el_resto() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = carpeta(&datos, &almacen, true);
    assert!(revisar(&almacen, &a, 0).is_none());
    fs::create_dir(datos.0.join("entrada/sub")).unwrap();
    for i in 0..105 {
        fs::write(datos.0.join(format!("entrada/sub/{i:03}.TXT")), "dato").unwrap();
    }
    fs::write(datos.0.join("entrada/ignorado.pdf"), "dato").unwrap();
    assert!(revisar(&almacen, &a, 30000).is_none());
    let c = revisar(&almacen, &a, 60000).unwrap();
    assert_eq!(
        c.disparador["archivos"].as_array().unwrap().len(),
        MAX_ARCHIVOS_REVISION
    );
    terminar(&almacen, c);
    let c = revisar(&almacen, &a, 90000).unwrap();
    assert_eq!(c.disparador["archivos"].as_array().unwrap().len(), 5);
    terminar(&almacen, c);
    assert!(revisar(&almacen, &a, 120000).is_none());
}
#[test]
fn pausa_descarta_cambios_y_corrida_activa_los_deja_pendientes() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = carpeta(&datos, &almacen, false);
    revisar(&almacen, &a, 0);
    let (_, c) = almacen.iniciar_manual(&a.id, 1000).unwrap();
    fs::write(datos.0.join("entrada/a.txt"), "a").unwrap();
    assert!(revisar(&almacen, &a, 30000).is_none());
    assert!(revisar(&almacen, &a, 45000).is_none());
    terminar(&almacen, c);
    let c = revisar(&almacen, &a, 60000).unwrap();
    assert_eq!(c.disparador["archivos"].as_array().unwrap().len(), 1);
    terminar(&almacen, c);
    assert!(revisar(&almacen, &a, 65000).is_none());
    let a = almacen.pausar(&a.id, true, 70000).unwrap();
    fs::write(datos.0.join("entrada/b.txt"), "b").unwrap();
    revisar(&almacen, &a, 90000);
    let a = almacen.pausar(&a.id, false, 100000).unwrap();
    assert!(revisar(&almacen, &a, 120000).is_none());
    assert!(revisar(&almacen, &a, 150000).is_none());
}
#[test]
fn rutas_largas_se_reparten_sin_pasar_el_tope_ni_perder_archivos() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = carpeta(&datos, &almacen, true);
    revisar(&almacen, &a, 0);
    let honda = (0..3).fold(datos.0.join("entrada"), |c, _| c.join("x".repeat(200)));
    fs::create_dir_all(&honda).unwrap();
    for i in 0..99 {
        fs::write(honda.join(format!("{i:03}.txt")), "dato").unwrap();
    }
    revisar(&almacen, &a, 30000);
    let mut total = 0;
    let mut instante = 60000;
    while let Some(c) = revisar(&almacen, &a, instante) {
        assert!(c.disparador.to_string().len() <= 64 * 1024);
        total += c.disparador["archivos"].as_array().unwrap().len();
        terminar(&almacen, c);
        instante += 30000;
    }
    assert_eq!(total, 99);
    assert!(instante > 90000);
}
#[cfg(unix)]
#[test]
fn no_sigue_enlaces_y_no_observa_sus_propios_archivos() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = carpeta(&datos, &almacen, true);
    fs::create_dir(datos.0.join("afuera")).unwrap();
    std::os::unix::fs::symlink(datos.0.join("afuera"), datos.0.join("entrada/enlace")).unwrap();
    revisar(&almacen, &a, 0);
    fs::write(datos.0.join("afuera/a.txt"), "a").unwrap();
    revisar(&almacen, &a, 30000);
    assert!(revisar(&almacen, &a, 60000).is_none());
    let e = comun::entrada(
        datos.0.clone(),
        Disparador::Carpeta {
            carpeta: datos.0.clone(),
            extension: Some("json".into()),
            subcarpetas: true,
        },
    );
    let a = almacen.guardar(e, 0).unwrap();
    revisar(&almacen, &a, 0);
    let (_, c) = almacen.iniciar_manual(&a.id, 1).unwrap();
    terminar(&almacen, c);
    revisar(&almacen, &a, 30000);
    assert!(revisar(&almacen, &a, 60000).is_none());
}
#[test]
fn fases_solo_finales_del_proyecto_con_foto_persistente() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = almacen
        .guardar(
            comun::entrada(
                datos.0.clone(),
                Disparador::Fase {
                    proyecto_id: "facturas".into(),
                },
            ),
            0,
        )
        .unwrap();
    let mut fases = BTreeMap::from([(
        "o/f".into(),
        json!({"proyecto_id":"facturas", "estado":"en_curso", "intentos":1}),
    )]);
    assert!(almacen.revisar_disparador(&a, &fases, 0).unwrap().is_none());
    fases.get_mut("o/f").unwrap()["estado"] = json!("verificada");
    fases.insert(
        "otro/f".into(),
        json!({"proyecto_id":"otro", "estado":"fallida"}),
    );
    let (_, c) = almacen
        .revisar_disparador(&a, &fases, 30000)
        .unwrap()
        .unwrap();
    assert_eq!(c.disparador["fases"].as_array().unwrap().len(), 1);
    terminar(&almacen, c);
    assert!(
        Almacen::nuevo(&datos.0)
            .revisar_disparador(&a, &fases, 60000)
            .unwrap()
            .is_none()
    );
    fases.get_mut("o/f").unwrap()["estado"] = json!("fallida");
    fases.get_mut("o/f").unwrap()["intentos"] = json!(2);
    assert!(
        almacen
            .revisar_disparador(&a, &fases, 90000)
            .unwrap()
            .is_some()
    );
}
#[test]
fn intervalo_minimo_horas_y_reanudacion_desde_ahora() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    assert!(
        almacen
            .guardar(
                comun::entrada(datos.0.clone(), Disparador::Intervalo { minutos: 4 }),
                0
            )
            .is_err()
    );
    let a = almacen
        .guardar(
            comun::entrada(datos.0.clone(), Disparador::Intervalo { minutos: 120 }),
            0,
        )
        .unwrap();
    assert_eq!(a.proxima, Some(7200000));
    almacen.pausar(&a.id, true, 1).unwrap();
    let a = almacen.pausar(&a.id, false, 10000000).unwrap();
    assert_eq!(a.proxima, Some(17200000));
}
