use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
};

#[derive(Default)]
struct Estado {
    cerrando: bool,
    proyectos: BTreeMap<String, Ejecucion>,
}

struct Ejecucion {
    id: String,
    cancelar: Arc<AtomicBool>,
}

pub(crate) struct MisionesActivas {
    limite: usize,
    estado: Mutex<Estado>,
}

pub(crate) struct Reserva<'a> {
    cola: &'a MisionesActivas,
    proyecto: String,
    pub(crate) cancelar: Arc<AtomicBool>,
    _archivo: File,
}

impl MisionesActivas {
    pub(crate) fn nueva(limite: usize) -> Self {
        Self {
            limite: limite.clamp(1, 4),
            estado: Mutex::new(Estado::default()),
        }
    }

    pub(crate) fn limite(&self) -> usize {
        self.limite
    }

    pub(crate) fn disponible(&self, proyecto: &str) -> bool {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        !estado.cerrando
            && estado.proyectos.len() < self.limite
            && !estado.proyectos.contains_key(proyecto)
    }

    pub(crate) fn reservar(
        &self,
        proyecto: &str,
        raiz: &Path,
        id: &str,
    ) -> Result<Reserva<'_>, &'static str> {
        let mut estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if estado.cerrando
            || estado.proyectos.len() >= self.limite
            || estado.proyectos.contains_key(proyecto)
        {
            return Err("RUN_ALREADY_ACTIVE");
        }
        if estado.proyectos.values().any(|m| m.id == id) {
            return Err("RUN_ID_IN_USE");
        }
        let archivo = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(raiz.join(".weir-mision.lock"))
            .map_err(|_| "PROJECT_LOCK_UNAVAILABLE")?;
        fs2::FileExt::try_lock_exclusive(&archivo).map_err(|_| "PROJECT_ALREADY_ACTIVE")?;
        let cancelar = Arc::new(AtomicBool::new(false));
        estado.proyectos.insert(
            proyecto.to_owned(),
            Ejecucion {
                id: id.to_owned(),
                cancelar: cancelar.clone(),
            },
        );
        Ok(Reserva {
            cola: self,
            proyecto: proyecto.to_owned(),
            cancelar,
            _archivo: archivo,
        })
    }

    pub(crate) fn id_activo(&self) -> Option<String> {
        self.estado
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .proyectos
            .values()
            .next()
            .map(|m| m.id.clone())
    }

    pub(crate) fn cancelar(&self, id: &str) -> bool {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mision) = estado.proyectos.values().find(|mision| mision.id == id) {
            mision.cancelar.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    /// Keep shared resources alive while active missions unwind.
    pub(crate) fn cerrar(&self) -> bool {
        let mut estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        estado.cerrando = true;
        for mision in estado.proyectos.values() {
            mision.cancelar.store(true, Ordering::SeqCst);
        }
        estado.proyectos.is_empty()
    }
}

impl Drop for Reserva<'_> {
    fn drop(&mut self) {
        let mut estado = self.cola.estado.lock().unwrap_or_else(|e| e.into_inner());
        let _ = fs2::FileExt::unlock(&self._archivo);
        estado.proyectos.remove(&self.proyecto);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protege_proyecto_entre_instancias_y_cancela_solo_la_mision_indicada() {
        let a = tempfile::tempdir().unwrap();
        let b = tempfile::tempdir().unwrap();
        let cola = MisionesActivas::nueva(2);
        let otra_instancia = MisionesActivas::nueva(2);
        let primera = cola.reservar("a", a.path(), "run-a").unwrap();
        assert!(otra_instancia
            .reservar("alias", a.path(), "run-otro")
            .is_err());
        let segunda = cola.reservar("b", b.path(), "run-b").unwrap();
        assert!(!cola.disponible("c"));
        assert!(cola.cancelar("run-a"));
        assert!(primera.cancelar.load(Ordering::SeqCst));
        assert!(!segunda.cancelar.load(Ordering::SeqCst));
        drop(primera);
        assert!(otra_instancia.reservar("a", a.path(), "run-a").is_ok());
        assert!(!cola.cerrar());
        assert!(segunda.cancelar.load(Ordering::SeqCst));
        assert!(!cola.disponible("c"));
    }
}
