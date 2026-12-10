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
        let Paso::Agente { instruccion, .. } = paso;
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
