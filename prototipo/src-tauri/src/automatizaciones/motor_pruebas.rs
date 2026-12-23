use super::*;
use automatas_rs::{Disparador, Ejecutor, EntradaAutomatizacion, Motivo, Paso, Salida, ejecutar};
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicI64, AtomicUsize},
};

struct Datos(PathBuf);

impl Datos {
    fn nuevos() -> Self {
        let ruta = std::env::temp_dir().join(format!("quimera-prueba-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&ruta).unwrap();
        Self(ruta)
    }
}

impl Drop for Datos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn entrada(
    datos: &Datos,
    proyecto: &str,
    instruccion: &str,
    disparador: Disparador,
) -> EntradaAutomatizacion {
    EntradaAutomatizacion {
        id: None,
        proyecto_id: proyecto.into(),
        nombre: instruccion.into(),
        disparador,
        pasos: vec![Paso::Agente {
            fallos: Default::default(),
            id: String::new(),
            nombre: None,
            agente: "codex".into(),
            cuenta: None,
            carpeta: datos.0.clone(),
            instruccion: instruccion.into(),
        }],
        salida: Salida {
            aviso: true,
            chat_proyecto: true,
        },
        pausada: false,
    }
}

fn motor(
    datos: &Datos,
    ejecutor: impl Ejecutor + Send + Sync + 'static,
) -> (Arc<Motor>, Receiver<()>) {
    Motor::nuevo(&datos.0, move |a, corrida, cancelar| {
        ejecutar(a, &ejecutor, corrida, cancelar)
    })
}

struct Ocupado {
    inicio: mpsc::Sender<String>,
    simultaneas: AtomicUsize,
    maximo: Arc<AtomicUsize>,
    liberar: Arc<AtomicBool>,
}

impl Ejecutor for Ocupado {
    fn correr(&self, paso: &Paso, _: &str, cancelar: &AtomicBool) -> Result<String, String> {
        let Paso::Agente { instruccion, .. } = paso else {
            panic!("Se esperaba un agente")
        };
        let activas = self.simultaneas.fetch_add(1, Ordering::SeqCst) + 1;
        self.maximo.fetch_max(activas, Ordering::SeqCst);
        self.inicio.send(instruccion.clone()).unwrap();
        let plazo = std::time::Instant::now() + Duration::from_secs(5);
        while !self.liberar.load(Ordering::SeqCst)
            && !cancelar.load(Ordering::SeqCst)
            && std::time::Instant::now() < plazo
        {
            thread::sleep(Duration::from_millis(5));
        }
        self.simultaneas.fetch_sub(1, Ordering::SeqCst);
        Ok("# Resumen".into())
    }
}

#[test]
fn limita_a_dos_espera_su_turno_y_cancela_corridas_activas_y_en_cola() {
    let datos = Datos::nuevos();
    let (inicio, inicios) = mpsc::channel();
    let maximo = Arc::new(AtomicUsize::new(0));
    let liberar = Arc::new(AtomicBool::new(false));
    let (motor, despertar) = motor(
        &datos,
        Ocupado {
            inicio,
            simultaneas: AtomicUsize::new(0),
            maximo: maximo.clone(),
            liberar: liberar.clone(),
        },
    );
    let (emitir, cambios) = mpsc::channel();
    motor
        .vigilar(despertar, ahora, move |cambio| {
            let _ = emitir.send(cambio);
        })
        .unwrap();
    let mut corridas = Vec::new();
    for (proyecto, nombre) in [("uno", "A"), ("dos", "B"), ("uno", "C"), ("dos", "D")] {
        let a = motor
            .almacen
            .guardar(
                entrada(&datos, proyecto, nombre, Disparador::Manual),
                ahora(),
            )
            .unwrap();
        let corrida = motor.manual(&a.id, ahora()).unwrap();
        assert_eq!(corrida.estado, Estado::Corriendo);
        assert!(motor.manual(&a.id, ahora()).is_err());
        assert_eq!(
            motor.almacen.borrar(&a.id).unwrap_err(),
            "Espera a que termine o cancela la corrida."
        );
        corridas.push(corrida);
    }
    let plazo = Duration::from_secs(3);
    let mut primeras = vec![
        inicios.recv_timeout(plazo).unwrap(),
        inicios.recv_timeout(plazo).unwrap(),
    ];
    primeras.sort();
    assert_eq!(primeras, ["A", "B"]);
    assert!(inicios.recv_timeout(Duration::from_millis(50)).is_err());
    motor.cancelar(&corridas[3].id).unwrap();
    motor.cancelar(&corridas[0].id).unwrap();
    assert_eq!(inicios.recv_timeout(plazo).unwrap(), "C");
    liberar.store(true, Ordering::SeqCst);
    let mut estados = HashMap::<String, Vec<Estado>>::new();
    for _ in 0..8 {
        let Cambio {
            automatizacion_id,
            corrida,
        } = cambios.recv_timeout(plazo).unwrap();
        assert_eq!(automatizacion_id, corrida.automatizacion_id);
        estados.entry(corrida.id).or_default().push(corrida.estado);
    }
    assert!(inicios.try_recv().is_err());
    assert_eq!(maximo.load(Ordering::SeqCst), 2);
    for (i, corrida) in corridas.iter().enumerate() {
        let finalizado = if i == 0 || i == 3 {
            Estado::Cancelada
        } else {
            Estado::Lista
        };
        assert_eq!(estados[&corrida.id], [Estado::Corriendo, finalizado]);
        assert_eq!(
            motor.almacen.corridas(&corrida.automatizacion_id).unwrap()[0].estado,
            finalizado
        );
    }
}

struct Resumen;

impl Ejecutor for Resumen {
    fn correr(&self, _: &Paso, _: &str, _: &AtomicBool) -> Result<String, String> {
        Ok("# Resumen".into())
    }
}

#[test]
fn al_arrancar_recupera_el_cierre_y_ejecuta_una_sola_vez_lo_atrasado() {
    let datos = Datos::nuevos();
    let (motor, despertar) = motor(&datos, Resumen);
    let hace_dias = ahora() - 7 * 24 * 60 * 60 * 1000;
    let pendiente = motor
        .almacen
        .guardar(
            entrada(
                &datos,
                "uno",
                "Informe",
                Disparador::Diario {
                    hora: "08:00".into(),
                },
            ),
            hace_dias,
        )
        .unwrap();
    let interrumpida = motor
        .almacen
        .guardar(
            entrada(&datos, "dos", "Consulta", Disparador::Manual),
            hace_dias,
        )
        .unwrap();
    motor
        .almacen
        .iniciar_manual(&interrumpida.id, hace_dias)
        .unwrap();
    let instante = ahora();
    motor.recuperar(instante).unwrap();
    let recuperada = &motor.almacen.corridas(&interrumpida.id).unwrap()[0];
    assert_eq!(recuperada.estado, Estado::Error);
    assert_eq!(
        recuperada.error.as_deref(),
        Some("La app se cerró durante la corrida.")
    );
    let (emitir, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            move || instante,
            move |cambio| {
                let _ = emitir.send(cambio);
            },
        )
        .unwrap();
    let plazo = Duration::from_secs(3);
    let inicio = cambios.recv_timeout(plazo).unwrap().corrida;
    let fin = cambios.recv_timeout(plazo).unwrap().corrida;
    assert_eq!(inicio.estado, Estado::Corriendo);
    assert_eq!(inicio.motivo, Motivo::Atrasada);
    assert_eq!(inicio.automatizacion_id, pendiente.id);
    assert_eq!(fin.id, inicio.id);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(motor.almacen.corridas(&pendiente.id).unwrap().len(), 1);
    assert!(
        motor.almacen.listar(Some("uno")).unwrap()[0]
            .proxima
            .unwrap()
            > instante
    );
    assert!(motor.revisar(instante).unwrap().is_empty());
}

#[test]
fn el_aviso_de_despertar_revisa_sin_esperar_el_intervalo() {
    let datos = Datos::nuevos();
    let (motor, despertar) = motor(&datos, Resumen);
    let instante = ahora();
    let a = motor
        .almacen
        .guardar(
            entrada(
                &datos,
                "uno",
                "Informe",
                Disparador::Diario {
                    hora: "08:00".into(),
                },
            ),
            instante,
        )
        .unwrap();
    let reloj = Arc::new(AtomicI64::new(instante));
    let vigilante = reloj.clone();
    let (leer, lecturas) = mpsc::channel();
    let (emitir, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            move || {
                let ahora = vigilante.load(Ordering::SeqCst);
                let _ = leer.send(ahora);
                ahora
            },
            move |cambio| {
                let _ = emitir.send(cambio);
            },
        )
        .unwrap();
    assert_eq!(
        lecturas.recv_timeout(Duration::from_secs(3)).unwrap(),
        instante
    );
    reloj.store(a.proxima.unwrap() + 60_000, Ordering::SeqCst);
    let _ = motor.aviso().try_send(());
    let inicio = cambios
        .recv_timeout(Duration::from_secs(3))
        .unwrap()
        .corrida;
    assert_eq!(inicio.motivo, Motivo::Horario);
    assert_eq!(inicio.automatizacion_id, a.id);
    assert_eq!(
        cambios
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .corrida
            .estado,
        Estado::Lista
    );
}

#[test]
fn progreso_de_pasos_se_emite_y_se_guarda_antes_del_final() {
    let datos = Datos::nuevos();
    let (iniciado, inicio) = mpsc::channel();
    let liberar = Arc::new(AtomicBool::new(false));
    let senal = liberar.clone();
    let (motor, despertar) = Motor::con_progreso(
        &datos.0,
        move |a, c, cancelar, cambio| {
            struct Bloqueado<'a>(&'a mpsc::Sender<()>, &'a AtomicBool);
            impl Ejecutor for Bloqueado<'_> {
                fn correr(&self, _: &Paso, _: &str, _: &AtomicBool) -> Result<String, String> {
                    self.0.send(()).unwrap();
                    let limite = std::time::Instant::now() + Duration::from_secs(3);
                    while !self.1.load(Ordering::SeqCst) && std::time::Instant::now() < limite {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Ok("Salida".into())
                }
            }
            automatas_rs::ejecutar_con(
                a,
                &Bloqueado(&iniciado, &senal),
                c,
                cancelar,
                || 1001,
                cambio,
            )
        },
        || Ok(Default::default()),
    );
    let a = motor
        .almacen
        .guardar(entrada(&datos, "uno", "Progreso", Disparador::Manual), 1000)
        .unwrap();
    let c = motor.manual(&a.id, 1000).unwrap();
    let (enviar, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            || 1000,
            move |c| {
                let _ = enviar.send(c);
            },
        )
        .unwrap();
    inicio.recv_timeout(Duration::from_secs(3)).unwrap();
    let guardada = motor.almacen.corridas(&a.id).unwrap().remove(0);
    assert_eq!(guardada.pasos[0].estado, Estado::Corriendo);
    assert_eq!(guardada.pasos[0].inicio, 1001);
    liberar.store(true, Ordering::SeqCst);
    let mut recibidos = vec![];
    for _ in 0..4 {
        recibidos.push(
            cambios
                .recv_timeout(Duration::from_secs(3))
                .unwrap()
                .corrida,
        );
    }
    assert_eq!(recibidos[0].id, c.id);
    assert!(recibidos[0].pasos.is_empty());
    assert_eq!(recibidos[1].pasos[0].estado, Estado::Corriendo);
    assert_eq!(recibidos[2].pasos[0].estado, Estado::Lista);
    assert_eq!(recibidos[3].estado, Estado::Lista);
    assert_eq!(motor.almacen.corridas(&a.id).unwrap()[0], recibidos[3]);
}

#[test]
fn prueba_aislada_usa_ejemplo_y_no_toca_historial_ni_horario() {
    let datos = Datos::nuevos();
    struct Ejemplo;
    impl Ejecutor for Ejemplo {
        fn correr(&self, _: &Paso, prompt: &str, _: &AtomicBool) -> Result<String, String> {
            assert!(prompt.contains("CRC"));
            assert!(prompt.contains("<datos-"));
            Ok("Probado".into())
        }
    }
    let (motor, despertar) = Motor::con_progreso(
        &datos.0,
        |a, c, s, cambio| automatas_rs::ejecutar_con(a, &Ejemplo, c, s, || 1001, cambio),
        || Ok(Default::default()),
    );
    let mut e = entrada(
        &datos,
        "uno",
        "Primero",
        Disparador::Intervalo { minutos: 60 },
    );
    e.pasos.push(Paso::Agente {
        fallos: Default::default(),
        id: "segundo".into(),
        nombre: None,
        agente: "codex".into(),
        cuenta: None,
        instruccion: "{{pasos.paso_1.salida.moneda}}".into(),
        carpeta: datos.0.clone(),
    });
    let a = motor.almacen.guardar(e.clone(), 1000).unwrap();
    let c = motor
        .probar(e, "segundo", r#"{"moneda":"CRC"}"#.into(), 1000)
        .unwrap();
    assert!(c.prueba);
    assert!(motor.almacen.corridas(&a.id).unwrap().is_empty());
    let (enviar, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            || 1000,
            move |c| {
                let _ = enviar.send(c);
            },
        )
        .unwrap();
    let fin = loop {
        let c = cambios
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .corrida;
        if c.estado != Estado::Corriendo {
            break c;
        }
    };
    assert!(fin.prueba);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.pasos.last().unwrap().salida.as_deref(), Some("Probado"));
    assert_eq!(motor.almacen.listar(None).unwrap(), vec![a.clone()]);
    assert!(motor.almacen.corridas(&a.id).unwrap().is_empty());
    assert!(
        motor
            .almacen
            .corridas(&c.automatizacion_id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn prueba_aislada_se_puede_cancelar_en_cola_sin_guardarla() {
    let datos = Datos::nuevos();
    let (motor, _) = motor(&datos, Resumen);
    let e = entrada(&datos, "uno", "Prueba", Disparador::Manual);
    let c = motor.probar(e, "paso_1", "dato".into(), 1000).unwrap();
    motor.cancelar(&c.id).unwrap();
    let mut trabajos = motor.bloquear().unwrap();
    assert!(trabajos.en_cola.is_empty());
    assert_eq!(
        trabajos.cambios.pop().unwrap().corrida.estado,
        Estado::Cancelada
    );
    assert!(
        motor
            .almacen
            .corridas(&c.automatizacion_id)
            .unwrap()
            .is_empty()
    );
}

#[test]
fn prueba_del_primer_paso_recibe_json_y_permite_un_borrador_incompleto() {
    let datos = Datos::nuevos();
    struct SoloEjemplo;
    impl Ejecutor for SoloEjemplo {
        fn correr(&self, _: &Paso, prompt: &str, _: &AtomicBool) -> Result<String, String> {
            assert!(prompt.contains("CRC"));
            assert!(prompt.contains("<datos-"));
            Ok("Listo".into())
        }
    }
    let (motor, despertar) = Motor::con_progreso(
        &datos.0,
        |a, c, s, cambio| automatas_rs::ejecutar_con(a, &SoloEjemplo, c, s, || 1001, cambio),
        || Ok(Default::default()),
    );
    let mut e = entrada(&datos, "uno", "Leé los datos", Disparador::Manual);
    e.nombre.clear();
    e.proyecto_id.clear();
    e.pasos.push(Paso::Agente {
        fallos: Default::default(),
        id: "pendiente".into(),
        nombre: None,
        agente: "codex".into(),
        cuenta: None,
        instruccion: String::new(),
        carpeta: PathBuf::new(),
    });
    let c = motor
        .probar(e, "paso_1", r#"{"moneda":"CRC"}"#.into(), 1000)
        .unwrap();
    let (enviar, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            || 1000,
            move |c| {
                let _ = enviar.send(c);
            },
        )
        .unwrap();
    let fin = loop {
        let c = cambios
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .corrida;
        if c.estado != Estado::Corriendo {
            break c;
        }
    };
    assert_eq!(fin.id, c.id);
    assert_eq!(fin.estado, Estado::Lista);
    assert_eq!(fin.pasos.len(), 1);
    assert!(motor.almacen.listar(None).unwrap().is_empty());
}

#[test]
fn prueba_aislada_de_repetir_y_condicion() {
    let datos = Datos::nuevos();
    let (motor, despertar) = Motor::con_progreso(
        &datos.0,
        |a, c, s, cambio| automatas_rs::ejecutar_con(a, &Resumen, c, s, || 1001, cambio),
        || Ok(Default::default()),
    );
    let mut e = entrada(&datos, "uno", "Ejemplo", Disparador::Manual);
    e.pasos = serde_json::from_value(serde_json::json!([{
        "tipo":"repetir","id":"r","lista":"{{disparador.items}}",
        "pasos":[{"tipo":"condicion","id":"c","reglas":[{"valor":"{{elemento}}","operador":"igual","comparar":"CRC"}],"si":[],"no":[]}]
    }])).unwrap();
    let primera = motor
        .probar(e.clone(), "r", r#"{"items":["CRC","USD"]}"#.into(), 1000)
        .unwrap();
    let segunda = motor
        .probar(e, "c", r#"{"elemento":"CRC","indice":1}"#.into(), 1000)
        .unwrap();
    let (enviar, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            || 1000,
            move |c| {
                let _ = enviar.send(c);
            },
        )
        .unwrap();
    let mut resultados = std::collections::HashMap::new();
    while resultados.len() < 2 {
        let c = cambios
            .recv_timeout(Duration::from_secs(3))
            .unwrap()
            .corrida;
        if c.estado != Estado::Corriendo {
            resultados.insert(c.id.clone(), c);
        }
    }
    assert_eq!(
        resultados[&primera.id].pasos[0].salida_json,
        Some(serde_json::json!([true, false]))
    );
    assert_eq!(
        resultados[&segunda.id].pasos[0].salida_json,
        Some(serde_json::json!(true))
    );
    assert!(
        resultados
            .values()
            .all(|c| c.estado == Estado::Lista && c.prueba)
    );
}

#[test]
fn las_corridas_en_espera_liberan_los_trabajadores_y_se_reanudan() {
    let datos = Datos::nuevos();
    let (motor, despertar) = motor(&datos, Resumen);
    let carpeta = fs::canonicalize(&datos.0).unwrap();
    let instante = ahora();
    let mut e = entrada(&datos, "uno", "Archivo", Disparador::Manual);
    e.pasos = vec![Paso::Archivo {
        id: "archivo".into(),
        titulo: None,
        carpeta: carpeta.clone(),
        nombre: "resultado.txt".into(),
        contenido: "Texto aprobado".into(),
        reemplazar: false,
        fallos: Default::default(),
    }];
    let a = motor.almacen.guardar(e.clone(), instante).unwrap();
    let (enviar, cambios) = mpsc::channel();
    motor
        .vigilar(
            despertar,
            move || instante,
            move |c| {
                let _ = enviar.send(c);
            },
        )
        .unwrap();
    let plazo = Duration::from_secs(3);
    let mut solicitudes = Vec::new();
    for _ in 0..3 {
        let c = motor.manual(&a.id, instante).unwrap();
        loop {
            let cambio = cambios.recv_timeout(plazo).unwrap().corrida;
            if cambio.id == c.id && cambio.estado == Estado::EsperaAprobacion {
                solicitudes.push(cambio.solicitud.unwrap());
                break;
            }
        }
    }
    assert!(motor.bloquear().unwrap().activos.is_empty());
    assert!(!carpeta.join("resultado.txt").exists());
    motor
        .aprobar(&solicitudes[0].id, &solicitudes[0].huella)
        .unwrap();
    loop {
        let cambio = cambios.recv_timeout(plazo).unwrap().corrida;
        if cambio.id == solicitudes[0].corrida_id && cambio.estado == Estado::Lista {
            break;
        }
    }
    assert_eq!(
        fs::read_to_string(carpeta.join("resultado.txt")).unwrap(),
        "Texto aprobado"
    );
    assert!(
        motor
            .aprobar(&solicitudes[0].id, &solicitudes[0].huella)
            .is_err()
    );
    motor.rechazar(&solicitudes[1].id).unwrap();
    motor.cancelar(&solicitudes[2].corrida_id).unwrap();
    assert!(motor.almacen.solicitudes().unwrap().is_empty());
}
