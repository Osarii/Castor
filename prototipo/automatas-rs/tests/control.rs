mod comun;
use automatas_rs::*;
use serde_json::{Value, json};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, AtomicI64, Ordering},
};

#[test]
fn mismos_casos_de_validacion_que_typescript() {
    let casos: Vec<Value> = serde_json::from_str(include_str!("datos/control.json")).unwrap();
    let datos = comun::Datos::nuevos();
    for caso in casos {
        let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
        e.pasos = serde_json::from_value(caso["pasos"].clone()).unwrap();
        let error = e.validar().err();
        assert_eq!(
            error.as_deref(),
            caso["error"].as_str(),
            "{}",
            caso["nombre"]
        );
    }
}

struct Falso {
    llamadas: Mutex<Vec<String>>,
    respuestas: Mutex<Vec<Result<String, String>>>,
    cancelar_en: Option<usize>,
}
impl Ejecutor for Falso {
    fn correr(&self, _: &Paso, prompt: &str, cancelar: &AtomicBool) -> Result<String, String> {
        let mut llamadas = self.llamadas.lock().unwrap();
        llamadas.push(prompt.into());
        if self.cancelar_en == Some(llamadas.len()) {
            cancelar.store(true, Ordering::SeqCst);
        }
        self.respuestas.lock().unwrap().remove(0)
    }
}
fn falso(respuestas: &[Result<&str, &str>]) -> Falso {
    Falso {
        llamadas: Mutex::new(vec![]),
        respuestas: Mutex::new(
            respuestas
                .iter()
                .map(|r| r.map(str::to_owned).map_err(str::to_owned))
                .collect(),
        ),
        cancelar_en: None,
    }
}
fn agente(id: &str, texto: &str) -> Value {
    json!({"tipo":"agente","id":id,"agente":"codex","cuenta":null,"carpeta":"/","instruccion":texto})
}
fn repetir(id: &str, pasos: Vec<Value>, tope: u32) -> Value {
    json!({"tipo":"repetir","id":id,"lista":"{{disparador.items}}","pasos":pasos,"tope":tope})
}
fn condicion(op: &str, a: &str, b: &str, si: Vec<Value>, no: Vec<Value>) -> Value {
    json!({"tipo":"condicion","id":"cond","reglas":[{"operador":op,"valor":a,"comparar":b}],"si":si,"no":no})
}
fn preparar(pasos: Vec<Value>, datos: &comun::Datos) -> (Automatizacion, Corrida) {
    let mut e = comun::entrada(datos.0.clone(), Disparador::Manual);
    e.pasos = serde_json::from_value(json!(pasos)).unwrap();
    let a = Almacen::nuevo(&datos.0).guardar(e, 1000).unwrap();
    let mut c = Corrida::nueva(&a, Motivo::Manual, 1000);
    c.disparador = json!({"items":[{"nombre":"uno"},{"nombre":"dos"},{"nombre":"tres"}]});
    (a, c)
}
fn correr(a: &Automatizacion, c: Corrida, f: &Falso) -> Corrida {
    ejecutar_con_espera(
        a,
        f,
        c,
        &AtomicBool::new(false),
        || 1000,
        |_| {},
        |_, _| panic!("No debía esperar"),
    )
}

#[test]
fn cada_operador_y_los_dos_caminos() {
    for (op, a, b, si) in [
        ("igual", "x", "x", true),
        ("igual", "x", "y", false),
        ("distinto", "x", "y", true),
        ("distinto", "x", "x", false),
        ("contiene", "café", "fé", true),
        ("contiene", "café", "z", false),
        ("no_contiene", "café", "z", true),
        ("no_contiene", "café", "fé", false),
        ("vacio", " ", "", true),
        ("vacio", "x", "", false),
        ("no_vacio", "x", "", true),
        ("no_vacio", "", "", false),
        ("mayor", "10", "2", true),
        ("mayor", "2", "10", false),
        ("menor", "2", "10", true),
        ("menor", "10", "2", false),
    ] {
        let datos = comun::Datos::nuevos();
        let (a, c) = preparar(
            vec![
                condicion(op, a, b, vec![agente("si", "sí")], vec![agente("no", "no")]),
                agente("fin", "Final"),
            ],
            &datos,
        );
        let f = falso(&[Ok("rama"), Ok("fin")]);
        let c = correr(&a, c, &f);
        assert_eq!(c.estado, Estado::Lista);
        let tomada = if si { "si" } else { "no" };
        let otra = if si { "no" } else { "si" };
        assert!(c.pasos.iter().any(|p| p.id == tomada
            && p.estado == Estado::Lista
            && p.ruta == format!("cond/{tomada}/")));
        assert!(
            c.pasos
                .iter()
                .any(|p| p.id == otra && p.estado == Estado::Omitida)
        );
        assert_eq!(c.pasos.last().unwrap().id, "fin");
    }
}
#[test]
fn reglas_todas_alguna_y_numero_invalido() {
    let datos = comun::Datos::nuevos();
    for (union, esperado) in [("todas", false), ("alguna", true)] {
        let mut paso = condicion("igual", "a", "a", vec![], vec![]);
        paso["union"] = json!(union);
        paso["reglas"]
            .as_array_mut()
            .unwrap()
            .push(json!({"operador":"igual","valor":"a","comparar":"b"}));
        let (a, c) = preparar(vec![paso], &datos);
        assert_eq!(
            correr(&a, c, &falso(&[])).pasos[0].salida_json,
            Some(json!(esperado))
        );
    }
    for numero in ["NaN", "inf", "nada", ""] {
        let (a, c) = preparar(
            vec![condicion("mayor", numero, "1", vec![], vec![])],
            &datos,
        );
        let c = correr(&a, c, &falso(&[]));
        assert_eq!(c.estado, Estado::Error);
        assert!(c.error.unwrap().contains("números válidos"));
    }
}
#[test]
fn repetir_tope_lista_vacia_anidacion_y_json_envuelto() {
    let datos = comun::Datos::nuevos();
    let (a, c) = preparar(
        vec![repetir(
            "r",
            vec![condicion(
                "no_vacio",
                "{{elemento.nombre}}",
                "",
                vec![agente("a", "{{indice}} {{elemento.nombre}}")],
                vec![],
            )],
            2,
        )],
        &datos,
    );
    let f = falso(&[Ok("```json\n{\"m\":1}\n```"), Ok("texto {\"m\":2}")]);
    let fin = correr(&a, c.clone(), &f);
    assert_eq!(fin.estado, Estado::ListaConAvisos);
    assert_eq!(
        fin.pasos[0].salida_json,
        Some(json!([{"m":1},"texto {\"m\":2}"]))
    );
    assert!(fin.pasos[0].entrada.contains("primeros 2 de 3"));
    let llamadas = f.llamadas.lock().unwrap();
    assert!(llamadas[0].contains("uno") && llamadas[1].contains("dos"));
    assert!(llamadas.iter().all(|s| s.contains("<datos-")));
    let mut vacia = c;
    vacia.disparador = json!({"items":[]});
    let fin = correr(&a, vacia, &falso(&[]));
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.pasos[0].salida_json, Some(json!([])));
}
#[test]
fn reintento_segundo_intento_seguir_y_cancelar_en_espera() {
    let datos = comun::Datos::nuevos();
    let mut primero = agente("a", "Primero");
    primero["reintentos"] = json!(1);
    primero["si_falla"] = json!("seguir");
    let (a, c) = preparar(vec![primero, agente("b", "Siguiente")], &datos);
    let reloj = AtomicI64::new(1000);
    let cancelar = AtomicBool::new(false);
    let f = falso(&[Err("falló"), Ok("bien"), Ok("fin")]);
    let fin = ejecutar_con_espera(
        &a,
        &f,
        c.clone(),
        &cancelar,
        || reloj.load(Ordering::SeqCst),
        |_| {},
        |s, _| {
            assert_eq!(s, std::time::Duration::from_secs(5));
            reloj.fetch_add(5000, Ordering::SeqCst);
        },
    );
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.pasos[1].intento, 2);
    assert_eq!(fin.pasos[1].reintentos, 1);
    let f = falso(&[Err("falló"), Err("falló"), Ok("fin")]);
    let fin = ejecutar_con_espera(&a, &f, c.clone(), &cancelar, || 1000, |_| {}, |_, _| {});
    assert_eq!(fin.estado, Estado::ListaConAvisos);
    assert!(fin.pasos[1].salida.is_none());
    let f = falso(&[Err("falló")]);
    let fin = ejecutar_con_espera(
        &a,
        &f,
        c,
        &cancelar,
        || 1000,
        |_| {},
        |_, s| s.store(true, Ordering::SeqCst),
    );
    assert_eq!(fin.estado, Estado::Cancelada);
    assert_eq!(f.llamadas.lock().unwrap().len(), 1);
}
#[test]
fn cancelar_en_vuelta_y_presupuesto_antes_del_agente() {
    let datos = comun::Datos::nuevos();
    let (a, c) = preparar(vec![repetir("r", vec![agente("a", "Hola")], 3)], &datos);
    let mut f = falso(&[Ok("uno")]);
    f.cancelar_en = Some(1);
    let fin = correr(&a, c, &f);
    assert_eq!(fin.estado, Estado::Cancelada);
    assert!(fin.pasos.iter().all(|p| p.estado == Estado::Cancelada));
    let (a, c) = preparar(
        vec![repetir("r", vec![agente("a", "a"), agente("b", "b")], 100)],
        &datos,
    );
    let fin = correr(&a, c, &falso(&[]));
    assert_eq!(fin.estado, Estado::Error);
    assert!(fin.error.unwrap().contains("100 ejecuciones"));
}
#[test]
fn cierre_en_vuelta_y_compatibilidad_tipo_desconocido() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let (a, _) = preparar(vec![repetir("r", vec![agente("a", "Hola")], 3)], &datos);
    let (_, mut c) = almacen.iniciar_manual(&a.id, 1000).unwrap();
    c.disparador = json!({"items":[1]});
    let f = falso(&[Ok("bien")]);
    let _ = ejecutar_con_espera(
        &a,
        &f,
        c,
        &AtomicBool::new(false),
        || 1000,
        |c| {
            if c.pasos.len() == 2 && c.pasos[1].estado == Estado::Corriendo {
                almacen.terminar(c.clone()).unwrap();
            }
        },
        |_, _| {},
    );
    almacen.recuperar(2000).unwrap();
    let c = almacen.corridas(&a.id).unwrap().remove(0);
    assert_eq!(c.estado, Estado::Error);
    assert!(c.pasos.iter().all(|p| p.estado == Estado::Error));
    let literal = r#"{"tipo":"futuro","id":"nuevo","datos":{"x":3}}"#;
    let futuro: Value = serde_json::from_str(literal).unwrap();
    let (a, _) = preparar(
        vec![condicion("igual", "a", "a", vec![futuro.clone()], vec![])],
        &datos,
    );
    let lista = almacen.listar(None).unwrap();
    assert!(lista.iter().any(|x| x.id == a.id));
    almacen.pausar(&a.id, true, 2000).unwrap();
    let a = almacen
        .listar(None)
        .unwrap()
        .into_iter()
        .find(|x| x.id == a.id)
        .unwrap();
    assert_eq!(serde_json::to_value(&a.pasos[0]).unwrap()["si"][0], futuro);
}

#[test]
fn formato_del_encargo_diez_con_referencia_json_y_nombre() {
    let datos = comun::Datos::nuevos();
    let pasos: Vec<Value> = serde_json::from_str(r#"[
      {"tipo":"agente","id":"uno","nombre":"Primero","agente":"codex","cuenta":null,"instruccion":"Leé","carpeta":"/"},
      {"tipo":"agente","id":"dos","nombre":"Segundo","agente":"codex","cuenta":null,"instruccion":"Usá {{pasos.uno.salida.total}}","carpeta":"/"}
    ]"#).unwrap();
    let (a, c) = preparar(pasos, &datos);
    let f = falso(&[Ok("{\"total\":12}"), Ok("Listo")]);
    let fin = correr(&a, c, &f);
    assert_eq!(fin.estado, Estado::Lista);
    assert!(f.llamadas.lock().unwrap()[1].contains("12"));
    assert_eq!(fin.pasos[1].nombre.as_deref(), Some("Segundo"));
}

#[test]
fn tiempo_agotado_no_reintenta_ni_sigue() {
    let datos = comun::Datos::nuevos();
    let mut paso = agente("a", "Hola");
    paso["reintentos"] = json!(3);
    paso["si_falla"] = json!("seguir");
    let (a, c) = preparar(vec![paso, agente("b", "Siguiente")], &datos);
    let reloj = AtomicI64::new(1000);
    let f = falso(&[Err("falló")]);
    let fin = ejecutar_con_espera(
        &a,
        &f,
        c,
        &AtomicBool::new(false),
        || reloj.load(Ordering::SeqCst),
        |_| {},
        |_, _| {
            reloj.store(30 * 60 * 1000 + 1000, Ordering::SeqCst);
        },
    );
    assert_eq!(fin.estado, Estado::Error);
    assert!(fin.error.unwrap().contains("tiempo"));
    assert_eq!(f.llamadas.lock().unwrap().len(), 1);
}

#[test]
fn recorta_registro_persistido_sin_perder_las_rutas_ni_romper_utf8() {
    let datos = comun::Datos::nuevos();
    let (a, mut c) = preparar(
        vec![repetir("r", vec![agente("a", "{{elemento}}")], 20)],
        &datos,
    );
    c.disparador = json!({"items":(0..20).collect::<Vec<_>>()});
    let respuesta = "€".repeat(21844);
    let f = falso(&vec![Ok(respuesta.as_str()); 20]);
    let fin = correr(&a, c, &f);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.pasos.len(), 21);
    assert!(serde_json::to_vec(&fin).unwrap().len() <= 1_000_000);
    assert!(fin.pasos.iter().skip(1).all(|p| p.ruta.starts_with("r/")));
}

#[test]
fn repetir_desde_salida_json_y_referencias_locales_por_vuelta() {
    let datos = comun::Datos::nuevos();
    let mut r = repetir(
        "r",
        vec![
            agente("a", "{{elemento}}"),
            agente("b", "{{pasos.a.salida}} + {{indice}}"),
        ],
        2,
    );
    r["lista"] = json!("{{pasos.origen.salida.items}}");
    let (a, c) = preparar(vec![agente("origen", "Obtener lista"), r], &datos);
    let f = falso(&[
        Ok("```json\n{\"items\":[\"uno\",\"dos\"]}\n```"),
        Ok("A"),
        Ok("primero"),
        Ok("B"),
        Ok("segundo"),
    ]);
    let fin = correr(&a, c, &f);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(
        fin.pasos[1].salida_json,
        Some(json!(["primero", "segundo"]))
    );
    let llamadas = f.llamadas.lock().unwrap();
    assert!(llamadas[2].contains("\"A\"") && llamadas[2].contains("\"1\""));
    assert!(llamadas[4].contains("\"B\"") && llamadas[4].contains("\"2\""));
}
