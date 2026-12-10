use automatas_rs::{Almacen, Automatizacion, Corrida, Estado, ahora, validar_id, vencidas};
use serde::Serialize;
use std::{
    collections::{HashMap, VecDeque},
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard, Weak,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
    },
    thread,
    time::Duration,
};

const MAX_SIMULTANEAS: usize = 2;

#[derive(Clone, Serialize)]
pub(super) struct Cambio {
    automatizacion_id: String,
    corrida: Corrida,
}

struct Trabajo {
    automatizacion: Automatizacion,
    corrida: Corrida,
}

#[derive(Default)]
struct Trabajos {
    en_cola: VecDeque<Trabajo>,
    activos: HashMap<String, Arc<AtomicBool>>,
    por_guardar: Vec<Corrida>,
    cambios: Vec<Cambio>,
}

impl Trabajos {
    fn notificar(&mut self, corrida: Corrida) {
        self.cambios.push(Cambio {
            automatizacion_id: corrida.automatizacion_id.clone(),
            corrida,
        });
    }

    fn encolar(&mut self, automatizacion: Automatizacion, corrida: Corrida) {
        self.notificar(corrida.clone());
        self.en_cola.push_back(Trabajo {
            automatizacion,
            corrida,
        });
    }
}

type Ejecutar = dyn Fn(&Automatizacion, Corrida, &AtomicBool) -> Corrida + Send + Sync;

pub struct Motor {
    pub(super) almacen: Almacen,
    ejecutar: Box<Ejecutar>,
    trabajos: Mutex<Trabajos>,
    aviso: SyncSender<()>,
}

impl Motor {
    pub(super) fn nuevo(
        datos: &Path,
        ejecutar: impl Fn(&Automatizacion, Corrida, &AtomicBool) -> Corrida + Send + Sync + 'static,
    ) -> (Arc<Self>, Receiver<()>) {
        let (aviso, despertar) = mpsc::sync_channel(1);
        let motor = Self {
            almacen: Almacen::nuevo(datos),
            ejecutar: Box::new(ejecutar),
            trabajos: Mutex::default(),
            aviso,
        };
        (Arc::new(motor), despertar)
    }

    fn bloquear(&self) -> Result<MutexGuard<'_, Trabajos>, String> {
        self.trabajos
            .lock()
            .map_err(|_| "No se pudo bloquear la cola de automatizaciones.".into())
    }

    pub(super) fn recuperar(&self, ahora: i64) -> Result<(), String> {
        for error in self.almacen.recuperar(ahora)? {
            log::warn!("{error}");
        }
        Ok(())
    }

    pub(super) fn aviso(&self) -> SyncSender<()> {
        self.aviso.clone()
    }

    pub(super) fn vigilar(
        self: &Arc<Self>,
        despertar: Receiver<()>,
        reloj: impl Fn() -> i64 + Send + 'static,
        emitir: impl Fn(Cambio) + Send + 'static,
    ) -> Result<(), String> {
        let motor = Arc::downgrade(self);
        thread::Builder::new()
            .name("quimera-automatizaciones".into())
            .spawn(move || {
                while let Some(motor) = Weak::upgrade(&motor) {
                    let cambios = motor.revisar(reloj());
                    drop(motor);
                    match cambios {
                        Ok(cambios) => cambios.into_iter().for_each(&emitir),
                        Err(error) => log::warn!("{error}"),
                    }
                    if despertar.recv_timeout(Duration::from_secs(30))
                        == Err(RecvTimeoutError::Disconnected)
                    {
                        break;
                    }
                }
            })
            .map_err(|_| "No se pudo iniciar el vigilante de automatizaciones.")?;
        Ok(())
    }

    pub(super) fn manual(&self, id: &str, ahora: i64) -> Result<Corrida, String> {
        let mut trabajos = self.bloquear()?;
        let (automatizacion, corrida) = self.almacen.iniciar_manual(id, ahora)?;
        trabajos.encolar(automatizacion, corrida.clone());
        let _ = self.aviso.try_send(());
        Ok(corrida)
    }

    pub(super) fn cancelar(&self, id: &str) -> Result<(), String> {
        validar_id(id)?;
        let mut trabajos = self.bloquear()?;
        if let Some(cancelar) = trabajos.activos.get(id) {
            cancelar.store(true, Ordering::SeqCst);
        } else if let Some(i) = trabajos.en_cola.iter().position(|t| t.corrida.id == id) {
            let mut corrida = trabajos.en_cola[i].corrida.clone();
            corrida.estado = Estado::Cancelada;
            corrida.fin = Some(ahora().max(corrida.inicio));
            self.almacen.terminar(corrida.clone())?;
            trabajos.en_cola.remove(i);
            trabajos.notificar(corrida);
        } else {
            return Err("No se encontró la corrida activa.".into());
        }
        let _ = self.aviso.try_send(());
        Ok(())
    }

    fn revisar(self: &Arc<Self>, ahora: i64) -> Result<Vec<Cambio>, String> {
        let mut trabajos = self.bloquear()?;
        for corrida in std::mem::take(&mut trabajos.por_guardar) {
            self.guardar_resultado(&mut trabajos, corrida);
        }
        self.despachar(&mut trabajos);
        if trabajos.activos.len() < MAX_SIMULTANEAS {
            if let Err(error) = self.programadas(&mut trabajos, ahora) {
                log::warn!("{error}");
            }
            self.despachar(&mut trabajos);
        }
        Ok(std::mem::take(&mut trabajos.cambios))
    }

    fn programadas(&self, trabajos: &mut Trabajos, ahora: i64) -> Result<(), String> {
        let mut pendientes = Vec::new();
        for proyecto in self.almacen.proyectos()? {
            match self.almacen.listar(Some(&proyecto)) {
                Ok(lista) => pendientes.extend(
                    lista
                        .into_iter()
                        .filter(|a| a.proxima.is_some_and(|p| p <= ahora)),
                ),
                Err(error) => log::warn!("{error}"),
            }
        }
        let proyectos: HashMap<_, _> = pendientes
            .iter()
            .map(|a| (a.id.as_str(), a.proyecto_id.as_str()))
            .collect();
        for (id, _) in vencidas(&pendientes, ahora) {
            if trabajos.activos.len() + trabajos.en_cola.len() >= MAX_SIMULTANEAS {
                break;
            }
            match self
                .almacen
                .iniciar_programada(proyectos[id.as_str()], &id, ahora)
            {
                Ok(Some((automatizacion, corrida, error))) => {
                    if let Some(error) = error {
                        log::warn!("{error}");
                    }
                    trabajos.encolar(automatizacion, corrida);
                }
                Ok(None) => {}
                Err(error) => log::warn!("{error}"),
            }
        }
        Ok(())
    }

    fn despachar(self: &Arc<Self>, trabajos: &mut Trabajos) {
        while trabajos.activos.len() < MAX_SIMULTANEAS {
            let Some(trabajo) = trabajos.en_cola.pop_front() else {
                break;
            };
            let mut corrida = trabajo.corrida.clone();
            let cancelar = Arc::new(AtomicBool::new(false));
            let senal = cancelar.clone();
            let motor = self.clone();
            let hilo = thread::Builder::new()
                .name("quimera-corrida".into())
                .spawn(move || {
                    let resultado =
                        (motor.ejecutar)(&trabajo.automatizacion, trabajo.corrida, &senal);
                    motor.terminar(resultado);
                });
            if hilo.is_ok() {
                trabajos.activos.insert(corrida.id, cancelar);
            } else {
                corrida.fin = Some(ahora().max(corrida.inicio));
                corrida.estado = Estado::Error;
                corrida.error = Some("No se pudo iniciar el hilo de la corrida.".into());
                self.guardar_resultado(trabajos, corrida);
            }
        }
    }

    fn terminar(&self, mut corrida: Corrida) {
        let Ok(mut trabajos) = self.bloquear() else {
            return;
        };
        if trabajos
            .activos
            .remove(&corrida.id)
            .is_some_and(|senal| senal.load(Ordering::SeqCst))
        {
            corrida.estado = Estado::Cancelada;
            corrida.resumen = None;
            corrida.error = None;
        }
        self.guardar_resultado(&mut trabajos, corrida);
        let _ = self.aviso.try_send(());
    }

    fn guardar_resultado(&self, trabajos: &mut Trabajos, corrida: Corrida) {
        match self.almacen.terminar(corrida.clone()) {
            Ok(()) => trabajos.notificar(corrida),
            Err(error) => {
                log::warn!("{error}");
                trabajos.por_guardar.push(corrida);
            }
        }
    }
}

#[cfg(test)]
#[path = "motor_pruebas.rs"]
mod pruebas;
