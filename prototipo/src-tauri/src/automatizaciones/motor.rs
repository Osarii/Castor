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
    pub(super) corrida: Corrida,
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
    puntos_por_guardar: Vec<(Automatizacion, Corrida)>,
    cambios: Vec<Cambio>,
    ultima_foto: Option<i64>,
}

impl Trabajos {
    fn notificar(&mut self, mut corrida: Corrida) {
        if !corrida.prueba {
            automatas_rs::acotar_corrida(&mut corrida);
        }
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

type Ejecutar =
    dyn Fn(&Automatizacion, Corrida, &AtomicBool, &dyn Fn(&Corrida)) -> Corrida + Send + Sync;
type LeerFases =
    dyn Fn() -> Result<std::collections::BTreeMap<String, serde_json::Value>, String> + Send + Sync;

pub struct Motor {
    pub(super) almacen: Almacen,
    ejecutar: Box<Ejecutar>,
    trabajos: Mutex<Trabajos>,
    aviso: SyncSender<()>,
    fases: Box<LeerFases>,
}

impl Motor {
    #[cfg(test)]
    pub(super) fn nuevo(
        datos: &Path,
        ejecutar: impl Fn(&Automatizacion, Corrida, &AtomicBool) -> Corrida + Send + Sync + 'static,
    ) -> (Arc<Self>, Receiver<()>) {
        Self::con_progreso(
            datos,
            move |a, c, cancelar, _| ejecutar(a, c, cancelar),
            || Ok(Default::default()),
        )
    }

    pub(super) fn con_progreso(
        datos: &Path,
        ejecutar: impl Fn(&Automatizacion, Corrida, &AtomicBool, &dyn Fn(&Corrida)) -> Corrida
        + Send
        + Sync
        + 'static,
        fases: impl Fn() -> Result<std::collections::BTreeMap<String, serde_json::Value>, String>
        + Send
        + Sync
        + 'static,
    ) -> (Arc<Self>, Receiver<()>) {
        let (aviso, despertar) = mpsc::sync_channel(1);
        let motor = Self {
            almacen: Almacen::nuevo(datos).con_registro(|mensaje| log::warn!("{mensaje}")),
            ejecutar: Box::new(ejecutar),
            trabajos: Mutex::default(),
            aviso,
            fases: Box::new(fases),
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
        let mut trabajos = self.bloquear()?;
        for (a, c) in self.almacen.recuperar_puntos(ahora)? {
            trabajos.encolar(a, c);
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

    pub(super) fn probar(
        &self,
        mut entrada: automatas_rs::EntradaAutomatizacion,
        paso_id: &str,
        mut ejemplo: String,
        instante: i64,
    ) -> Result<Corrida, String> {
        if !(1..=20).contains(&entrada.pasos.len()) {
            return Err("La automatización debe tener entre 1 y 20 pasos.".into());
        }
        automatas_rs::Paso::normalizar(&mut entrada.pasos);
        let (paso, anteriores) = automatas_rs::preparar_prueba(&entrada.pasos, paso_id)?;
        if paso.cambia() {
            if ejemplo.len() > 512 * 1024 {
                return Err("El ejemplo supera los 512 KB.".into());
            }
        } else {
            automatas_rs::recortar_resumen(&mut ejemplo);
        }
        let a = Automatizacion {
            id: format!("prueba-{}", uuid::Uuid::new_v4()),
            proyecto_id: entrada.proyecto_id,
            nombre: entrada.nombre,
            disparador: automatas_rs::Disparador::Manual,
            pasos: vec![paso],
            salida: entrada.salida,
            pausada: false,
            creada: instante,
            proxima: None,
        };
        let mut corrida = Corrida::nueva(&a, automatas_rs::Motivo::Manual, instante);
        corrida.prueba = true;
        corrida.disparador = match serde_json::from_str::<serde_json::Value>(&ejemplo) {
            Ok(serde_json::Value::Object(mut campos)) => {
                campos
                    .entry("entrada")
                    .or_insert_with(|| ejemplo.clone().into());
                serde_json::Value::Object(campos)
            }
            _ => serde_json::json!({"entrada": ejemplo}),
        };
        for id in anteriores {
            corrida.pasos.push(automatas_rs::RegistroPaso {
                id,
                nombre: None,
                estado: Estado::Lista,
                inicio: instante,
                fin: Some(instante),
                ruta: String::new(),
                intento: 1,
                reintentos: 0,
                entrada: String::new(),
                salida: Some(ejemplo.clone()),
                salida_json: serde_json::from_str(&ejemplo).ok(),
                error: None,
            });
        }
        let mut trabajos = self.bloquear()?;
        if trabajos.en_cola.len() >= 50 {
            return Err("Esperá a que termine alguna prueba.".into());
        }
        trabajos.encolar(a, corrida.clone());
        let _ = self.aviso.try_send(());
        Ok(corrida)
    }

    fn progreso(&self, a: &Automatizacion, corrida: &Corrida) -> Result<(), String> {
        let mut trabajos = self.bloquear()?;
        if !corrida.prueba {
            if a.pasos.iter().any(automatas_rs::Paso::cambia) && corrida.reanudada {
                self.almacen.guardar_punto(a, corrida)?;
            }
            self.almacen.terminar(corrida.clone())?;
        }
        trabajos.notificar(corrida.clone());
        let _ = self.aviso.try_send(());
        Ok(())
    }

    pub(super) fn cancelar(&self, id: &str) -> Result<(), String> {
        validar_id(id)?;
        let mut trabajos = self.bloquear()?;
        if let Some(cancelar) = trabajos.activos.get(id) {
            cancelar.store(true, Ordering::SeqCst);
        } else if let Some(i) = trabajos.en_cola.iter().position(|t| t.corrida.id == id) {
            let mut corrida = trabajos.en_cola[i].corrida.clone();
            corrida.revision += 1;
            corrida.estado = Estado::Cancelada;
            corrida.fin = Some(ahora().max(corrida.inicio));
            if !corrida.prueba {
                if corrida.reanudada {
                    self.almacen
                        .guardar_punto(&trabajos.en_cola[i].automatizacion, &corrida)?;
                }
                self.almacen.terminar(corrida.clone())?;
                self.almacen.cerrar_punto(&corrida.id)?;
            }
            trabajos.en_cola.remove(i);
            trabajos.notificar(corrida);
        } else {
            trabajos.notificar(self.almacen.cancelar_espera(id, ahora())?);
        }
        let _ = self.aviso.try_send(());
        Ok(())
    }

    pub(super) fn aprobar(&self, id: &str, huella: &str) -> Result<(), String> {
        let mut trabajos = self.bloquear()?;
        let solicitud = self.almacen.solicitudes()?.into_iter().find(|s| s.id == id);
        let (a, c) = match self.almacen.aprobar(id, huella, ahora()) {
            Ok(trabajo) => trabajo,
            Err(e) => {
                if let Some(s) = solicitud {
                    if let Some(c) = self
                        .almacen
                        .corridas(&s.automatizacion_id)?
                        .into_iter()
                        .find(|c| c.id == s.corrida_id)
                    {
                        if c.estado != Estado::EsperaAprobacion {
                            trabajos.notificar(c);
                        }
                    }
                }
                let _ = self.aviso.try_send(());
                return Err(e);
            }
        };
        trabajos.encolar(a, c);
        let _ = self.aviso.try_send(());
        Ok(())
    }
    pub(super) fn rechazar(&self, id: &str) -> Result<(), String> {
        let mut trabajos = self.bloquear()?;
        trabajos.notificar(self.almacen.rechazar(id, ahora())?);
        let _ = self.aviso.try_send(());
        Ok(())
    }

    fn revisar(self: &Arc<Self>, ahora: i64) -> Result<Vec<Cambio>, String> {
        let mut trabajos = self.bloquear()?;
        for corrida in self.almacen.vencer(ahora)? {
            trabajos.notificar(corrida);
        }
        for (a, c) in std::mem::take(&mut trabajos.puntos_por_guardar) {
            match self.almacen.guardar_punto(&a, &c) {
                Ok(()) => self.guardar_resultado(&mut trabajos, c),
                Err(e) => {
                    log::warn!("{e}");
                    trabajos.puntos_por_guardar.push((a, c));
                }
            }
        }
        for corrida in std::mem::take(&mut trabajos.por_guardar) {
            self.guardar_resultado(&mut trabajos, corrida);
        }
        self.despachar(&mut trabajos);
        // Las fotos se actualizan aun si todos los trabajadores están ocupados.
        if trabajos
            .ultima_foto
            .is_none_or(|t| ahora.saturating_sub(t) >= 30_000)
        {
            trabajos.ultima_foto = Some(ahora);
            let mut lista = Vec::new();
            for proyecto in self.almacen.proyectos()? {
                match self.almacen.listar(Some(&proyecto)) {
                    Ok(entradas) => lista.extend(entradas),
                    Err(error) => log::warn!("{error}"),
                }
            }
            let fases = if lista
                .iter()
                .any(|a| matches!(a.disparador, automatas_rs::Disparador::Fase { .. }))
            {
                (self.fases)()
            } else {
                Ok(Default::default())
            };
            if let Err(error) = &fases {
                log::warn!("No se pudieron revisar las fases: {error}");
            }
            for a in lista {
                if matches!(a.disparador, automatas_rs::Disparador::Fase { .. }) && fases.is_err() {
                    continue;
                }
                match self.almacen.revisar_disparador(
                    &a,
                    fases.as_ref().unwrap_or(&Default::default()),
                    ahora,
                ) {
                    Ok(Some((a, c))) => trabajos.encolar(a, c),
                    Ok(None) => {}
                    Err(e) => log::warn!("{e}"),
                }
            }
        }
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
                        (motor.ejecutar)(&trabajo.automatizacion, trabajo.corrida, &senal, &|c| {
                            if let Err(e) = motor.progreso(&trabajo.automatizacion, c) {
                                log::warn!("{e}");
                                if c.reanudada {
                                    senal.store(true, Ordering::SeqCst);
                                }
                            }
                        });
                    motor.terminar(&trabajo.automatizacion, resultado);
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

    fn terminar(&self, a: &Automatizacion, mut corrida: Corrida) {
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
            corrida.solicitud = None;
            corrida.fin.get_or_insert_with(ahora);
            for paso in &mut corrida.pasos {
                if matches!(paso.estado, Estado::Corriendo | Estado::EsperaAprobacion) {
                    paso.estado = Estado::Cancelada;
                    paso.fin = corrida.fin;
                }
            }
        }
        if !corrida.prueba && a.pasos.iter().any(automatas_rs::Paso::cambia) {
            if let Err(e) = self.almacen.guardar_punto(a, &corrida) {
                log::warn!("{e}");
                trabajos.puntos_por_guardar.push((a.clone(), corrida));
                return;
            }
        }
        self.guardar_resultado(&mut trabajos, corrida);
        let _ = self.aviso.try_send(());
    }

    fn guardar_resultado(&self, trabajos: &mut Trabajos, corrida: Corrida) {
        if corrida.prueba {
            trabajos.notificar(corrida);
            return;
        }
        match self.almacen.terminar(corrida.clone()) {
            Ok(()) => {
                if !matches!(corrida.estado, Estado::EsperaAprobacion | Estado::Corriendo) {
                    let _ = self.almacen.cerrar_punto(&corrida.id);
                }
                trabajos.notificar(corrida);
            }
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
