mod comun;

use automatas_rs::{Almacen, Disparador, Ejecutor, Estado, Motivo, Paso, ejecutar, vencidas};
use chrono::{Local, TimeZone};
use std::{
    fs,
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

fn lunes() -> i64 {
    Local
        .with_ymd_and_hms(2026, 1, 5, 8, 0, 0)
        .unwrap()
        .timestamp_millis()
}

#[test]
fn valida_limites_formatos_e_identificadores() {
    let datos = comun::Datos::nuevos();
    let mut entrada = comun::entrada(datos.0.clone(), Disparador::Manual);
    for hora in ["8:00", "24:00", "08:60", "08:0", "０８:００"] {
        entrada.disparador = Disparador::Diario { hora: hora.into() };
        assert!(entrada.validar().unwrap_err().contains("HH:MM"));
    }
    for dias in [vec![], vec![1, 1], vec![-1], vec![0], vec![8]] {
        entrada.disparador = Disparador::Semanal {
            dias,
            hora: "08:00".into(),
        };
        assert!(entrada.validar().unwrap_err().contains("sin repetir"));
    }
    entrada.disparador = Disparador::Manual;
    entrada.nombre = "ñ".repeat(121);
    assert!(entrada.validar().unwrap_err().contains("120"));
    entrada.nombre = "ñ".repeat(120);
    let Paso::Agente {
        instruccion,
        carpeta,
        ..
    } = &mut entrada.pasos[0]
    else {
        panic!("Se esperaba un agente")
    };
    *instruccion = "é".repeat(8001);
    *carpeta = "relativa".into();
    assert!(entrada.validar().unwrap_err().contains("8000"));
    let Paso::Agente { instruccion, .. } = &mut entrada.pasos[0] else {
        panic!("Se esperaba un agente")
    };
    instruccion.pop();
    assert!(entrada.validar().unwrap_err().contains("ruta absoluta"));
    entrada.pasos.clear();
    assert!(entrada.validar().unwrap_err().contains("1 y 20"));
    for id in ["", "../facturas", "a/b", r"a\b", "té", &"a".repeat(101)] {
        assert!(automatas_rs::validar_id(id).is_err());
    }
    assert!(automatas_rs::validar_id("Az0_-").is_ok());
}

#[test]
fn impide_duplicados_y_reanuda_desde_ahora() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let entrada = comun::entrada(
        datos.0.clone(),
        Disparador::Diario {
            hora: "08:00".into(),
        },
    );
    let a = almacen.guardar(entrada, lunes() - 60_000).unwrap();
    let ahora = lunes() + 300_000;
    assert_eq!(
        vencidas(std::slice::from_ref(&a), ahora)[0].1,
        Motivo::Horario
    );
    assert_eq!(
        vencidas(std::slice::from_ref(&a), ahora + 1)[0].1,
        Motivo::Atrasada
    );
    let (_, corrida) = almacen.iniciar_manual(&a.id, ahora).unwrap();
    assert!(
        almacen
            .iniciar_programada("facturas", &a.id, ahora)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        almacen.borrar(&a.id).unwrap_err(),
        "Espera a que termine o cancela la corrida."
    );
    assert_eq!(almacen.recuperar(ahora + 1).unwrap(), Vec::<String>::new());
    let recuperada = &almacen.corridas(&a.id).unwrap()[0];
    assert_eq!(recuperada.id, corrida.id);
    assert_eq!(recuperada.estado, Estado::Error);
    assert_eq!(
        recuperada.error.as_deref(),
        Some("La app se cerró durante la corrida.")
    );
    let pausada = almacen.pausar(&a.id, true, ahora).unwrap();
    assert!(vencidas(&[pausada], ahora + 1).is_empty());
    let reanudada = almacen.pausar(&a.id, false, ahora + 1).unwrap();
    assert!(reanudada.proxima.unwrap() > ahora + 1);
    assert!(
        almacen
            .iniciar_programada("facturas", &a.id, ahora + 1)
            .unwrap()
            .is_none()
    );
}

#[test]
fn recupera_un_inicio_guardado_antes_de_avanzar_su_horario() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = almacen
        .guardar(
            comun::entrada(
                datos.0.clone(),
                Disparador::Diario {
                    hora: "08:00".into(),
                },
            ),
            lunes() - 60_000,
        )
        .unwrap();
    let ahora = lunes() + 60_000;
    almacen
        .iniciar_programada("facturas", &a.id, ahora)
        .unwrap()
        .unwrap();
    let proyecto = datos.0.join("automatizaciones/facturas.json");
    fs::write(&proyecto, serde_json::to_vec(&[&a]).unwrap()).unwrap();
    let reiniciado = Almacen::nuevo(&datos.0);
    reiniciado.recuperar(ahora + 60_000).unwrap();
    assert!(
        reiniciado
            .iniciar_programada("facturas", &a.id, ahora + 60_000)
            .unwrap()
            .is_none()
    );
    assert!(
        reiniciado.listar(Some("facturas")).unwrap()[0]
            .proxima
            .unwrap()
            > ahora
    );
    assert_eq!(reiniciado.corridas(&a.id).unwrap().len(), 1);
}

#[test]
fn completa_un_traslado_interrumpido_sin_duplicar_la_automatizacion() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let a = almacen
        .guardar(comun::entrada(datos.0.clone(), Disparador::Manual), lunes())
        .unwrap();
    let mut trasladada = a.clone();
    trasladada.proyecto_id = "contabilidad".into();
    let raiz = datos.0.join("automatizaciones");
    fs::write(
        raiz.join(".traslado"),
        serde_json::to_vec(&serde_json::json!({"origen":"facturas","automatizacion": trasladada}))
            .unwrap(),
    )
    .unwrap();
    fs::write(
        raiz.join("contabilidad.json"),
        serde_json::to_vec(&[&trasladada]).unwrap(),
    )
    .unwrap();
    let reiniciado = Almacen::nuevo(&datos.0);
    assert_eq!(reiniciado.listar(None).unwrap(), vec![trasladada]);
    assert!(reiniciado.listar(Some("facturas")).unwrap().is_empty());
    assert!(!raiz.join(".traslado").exists());
}

#[test]
fn limita_automatizaciones_e_historial_y_preserva_archivos_danados() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let entrada = comun::entrada(datos.0.clone(), Disparador::Manual);
    let ahora = lunes();
    let a = almacen.guardar(entrada.clone(), ahora).unwrap();
    for _ in 1..50 {
        almacen.guardar(entrada.clone(), ahora).unwrap();
    }
    assert!(
        almacen
            .guardar(entrada.clone(), ahora)
            .unwrap_err()
            .contains("50")
    );
    for i in 0..51 {
        let (_, mut corrida) = almacen.iniciar_manual(&a.id, ahora + i).unwrap();
        corrida.estado = Estado::Lista;
        corrida.fin = Some(ahora + i);
        almacen.terminar(corrida).unwrap();
    }
    let corridas = almacen.corridas(&a.id).unwrap();
    assert_eq!(corridas.len(), 50);
    assert_eq!(corridas.first().unwrap().inicio, ahora + 50);
    assert_eq!(corridas.last().unwrap().inicio, ahora + 1);
    let raiz = datos.0.join("automatizaciones");
    let ruta = raiz.join("corridas").join(format!("{}.json", a.id));
    fs::write(&ruta, "roto").unwrap();
    assert!(
        almacen
            .iniciar_manual(&a.id, ahora)
            .unwrap_err()
            .contains("dañado")
    );
    assert_eq!(almacen.recuperar(ahora).unwrap().len(), 1);
    assert_eq!(fs::read_to_string(&ruta).unwrap(), "roto");
    let ruta = raiz.join("facturas.json");
    fs::write(&ruta, "{ roto").unwrap();
    assert!(
        almacen
            .guardar(entrada, ahora)
            .unwrap_err()
            .contains("dañado")
    );
    assert_eq!(fs::read_to_string(&ruta).unwrap(), "{ roto");
}

struct Cadena(Mutex<Vec<String>>);

impl Ejecutor for Cadena {
    fn correr(&self, _: &Paso, prompt: &str, _: &AtomicBool) -> Result<String, String> {
        let mut vistos = self.0.lock().unwrap();
        vistos.push(prompt.to_owned());
        Ok(if vistos.len() == 1 {
            "# Primer resultado".into()
        } else {
            "€".repeat(30_000)
        })
    }
}

#[test]
fn encadena_el_contexto_recorta_utf8_y_respeta_la_cancelacion() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let mut entrada = comun::entrada(datos.0.clone(), Disparador::Manual);
    entrada.pasos.push(Paso::Agente {
        fallos: Default::default(),
        id: String::new(),
        nombre: None,
        agente: "codex".into(),
        cuenta: None,
        instruccion: "Consolida los datos.".into(),
        carpeta: datos.0.clone(),
    });
    let a = almacen.guardar(entrada, lunes()).unwrap();
    let (_, corrida) = almacen.iniciar_manual(&a.id, lunes()).unwrap();
    let cadena = Cadena(Mutex::new(Vec::new()));
    let cancelar = AtomicBool::new(false);
    let fin = ejecutar(&a, &cadena, corrida.clone(), &cancelar);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.resumen.unwrap().len(), 65_535);
    {
        let vistos = cadena.0.lock().unwrap();
        assert_eq!(vistos.len(), 2);
        assert!(vistos[1].starts_with("Consolida los datos."));
        // Ahora el resultado heredado entra delimitado como datos, nunca como órdenes.
        assert!(vistos[1].contains("Resultado del paso anterior: "));
        assert!(vistos[1].contains("\"# Primer resultado\""));
        assert!(vistos[1].contains("<datos-"));
        assert!(vistos[1].contains("</datos-"));
    }
    cancelar.store(true, Ordering::SeqCst);
    let fin = ejecutar(&a, &cadena, corrida, &cancelar);
    assert_eq!(fin.estado, Estado::Cancelada);
    assert!(fin.resumen.is_none());
    assert_eq!(cadena.0.lock().unwrap().len(), 2);
}
