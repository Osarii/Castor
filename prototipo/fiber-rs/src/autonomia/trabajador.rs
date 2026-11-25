//! Bucle de objetivos persistentes.
use super::{paso, EjecutorMision, MisionesActivas};
use crate::objetivo_reinicio::recuperar;
use crate::objetivos_store::{JsonObjetivosStore, StorePorOperacion};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Trabajador en segundo plano que corre el bucle de ejecución de objetivos.
pub struct Trabajador {
    parar: Arc<AtomicBool>,
    hilo: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Trabajador {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::SeqCst);
        if let Some(h) = self.hilo.take() {
            let _ = h.join();
        }
    }
}

/// Inicia el trabajador en segundo plano con el ejecutor indicado.
pub fn iniciar(
    data_dir: PathBuf,
    ejecutor: Arc<dyn EjecutorMision>,
    concurrencia: usize,
) -> Result<Trabajador, String> {
    let mut store = JsonObjetivosStore::abrir(&data_dir)?;
    recuperar(&mut store, &data_dir)?;
    crate::fases_reconciliar::reconciliar(&mut store, &data_dir)?;

    let parar = Arc::new(AtomicBool::new(false));
    let parar_hilo = parar.clone();
    let data_dir_hilo = data_dir.clone();
    let ejecutor_hilo = ejecutor;

    let hilo = std::thread::spawn(move || {
        let misiones = MisionesActivas::nueva(concurrencia);
        while !parar_hilo.load(Ordering::SeqCst) {
            let mut st = StorePorOperacion::nuevo(data_dir_hilo.clone());
            let _ = paso(&mut st, ejecutor_hilo.as_ref(), &data_dir_hilo, &misiones);
            std::thread::sleep(Duration::from_millis(400));
        }
    });

    Ok(Trabajador {
        parar,
        hilo: Some(hilo),
    })
}
