//! Concurrencia por proyecto y reservas de misiones activas.
//!
//! Controla que no se ejecuten más de `limite` misiones simultáneas (entre 1 y 4)
//! y que un mismo proyecto nunca tenga dos ejecuciones en paralelo.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Estado {
    cerrando: bool,
    proyectos: BTreeMap<String, EjecucionActiva>,
    /// Fases concurrentes del mismo proyecto, indexadas por su `run_id`.
    fases: BTreeMap<String, FaseActiva>,
}

struct FaseActiva {
    proyecto: String,
    cancelar: Arc<AtomicBool>,
}

impl Estado {
    fn total(&self) -> usize {
        self.proyectos.len() + self.fases.len()
    }
}

struct EjecucionActiva {
    id: String,
    cancelar: Arc<AtomicBool>,
}

/// Administrador de concurrencia de misiones por proyecto.
pub struct MisionesActivas {
    limite: AtomicUsize,
    estado: Mutex<Estado>,
}

/// Reserva activa de un proyecto. Al hacer Drop, libera el lock y la reserva.
pub struct ReservaMision<'a> {
    cola: &'a MisionesActivas,
    proyecto: String,
    /// Presente solo en reservas de fase: la clave es el `run_id`, no el proyecto.
    fase: Option<String>,
    pub cancelar: Arc<AtomicBool>,
    lock_path: Option<PathBuf>,
}

impl MisionesActivas {
    pub fn nueva(limite: usize) -> Self {
        Self {
            limite: AtomicUsize::new(limite.clamp(1, 4)),
            estado: Mutex::new(Estado::default()),
        }
    }

    pub fn limite(&self) -> usize {
        self.limite.load(Ordering::SeqCst)
    }

    pub fn fijar_limite(&self, limite: usize) {
        self.limite.store(limite.clamp(1, 4), Ordering::SeqCst);
    }

    pub fn disponible(&self, proyecto: &str) -> bool {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        !estado.cerrando
            && estado.total() < self.limite()
            && !estado.proyectos.contains_key(proyecto)
            && !estado.fases.values().any(|f| f.proyecto == proyecto)
    }


    /// Reserva una plaza para una fase. Varias fases pueden compartir proyecto, cada una
    /// con su propio worktree; no toma el candado de carpeta de la reserva exclusiva.
    pub fn reservar_fase<'a>(&'a self, proyecto: &str, id: &str) -> Result<ReservaMision<'a>, &'static str> {
        let mut estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if estado.cerrando || estado.total() >= self.limite() || estado.proyectos.contains_key(proyecto) {
            return Err("RUN_ALREADY_ACTIVE");
        }
        if estado.fases.contains_key(id) || estado.proyectos.values().any(|m| m.id == id) {
            return Err("RUN_ID_IN_USE");
        }
        let cancelar = Arc::new(AtomicBool::new(false));
        estado.fases.insert(id.to_owned(), FaseActiva { proyecto: proyecto.to_owned(), cancelar: cancelar.clone() });
        Ok(ReservaMision { cola: self, proyecto: proyecto.to_owned(), fase: Some(id.to_owned()), cancelar, lock_path: None })
    }

    /// Candado por proyecto, fuera del checkout para no alterar las evidencias Git.
    pub fn reservar_en_almacen<'a>(
        &'a self, proyecto: &str, data: &Path, id: &str,
    ) -> Result<ReservaMision<'a>, String> {
        let clave = crate::contracts::sha256_hex(proyecto);
        let raiz = data.join("locks-misiones").join(clave);
        fs::create_dir_all(&raiz).map_err(|e| format!("No se pudo preparar el candado de misión: {e}"))?;
        self.reservar(proyecto, &raiz, id).map_err(str::to_owned)
    }

    pub fn reservar<'a>(
        &'a self,
        proyecto: &str,
        raiz: &Path,
        id: &str,
    ) -> Result<ReservaMision<'a>, &'static str> {
        let mut estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if estado.cerrando || estado.total() >= self.limite() || estado.proyectos.contains_key(proyecto)
            || estado.fases.values().any(|f| f.proyecto == proyecto)
        {
            return Err("RUN_ALREADY_ACTIVE");
        }
        if estado.proyectos.values().any(|m| m.id == id) || estado.fases.contains_key(id) {
            return Err("RUN_ID_IN_USE");
        }

        // Bloqueo de proyecto a nivel de sistema de archivos
        let lock_path = raiz.join(".castor-mision.lock");
        let pid = std::process::id();
        let adquirio_lock = match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&lock_path)
        {
            Ok(mut file) => {
                let _ = writeln!(file, "{pid}");
                let _ = file.sync_all();
                Some(lock_path)
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                // Comprobar si es un lock huérfano
                if let Ok(contenido) = fs::read_to_string(&lock_path) {
                    if let Ok(_bloqueo_pid) = contenido.trim().parse::<u32>() {
                        let vivo = crate::proceso::vivo(_bloqueo_pid);

                        if !vivo {
                            let _ = fs::remove_file(&lock_path);
                            if let Ok(mut file) = OpenOptions::new()
                                .write(true)
                                .create_new(true)
                                .open(&lock_path)
                            {
                                let _ = writeln!(file, "{pid}");
                                let _ = file.sync_all();
                                Some(lock_path)
                            } else {
                                return Err("PROJECT_ALREADY_ACTIVE");
                            }
                        } else {
                            return Err("PROJECT_ALREADY_ACTIVE");
                        }
                    } else {
                        return Err("PROJECT_ALREADY_ACTIVE");
                    }
                } else {
                    return Err("PROJECT_ALREADY_ACTIVE");
                }
            }
            Err(_) => return Err("PROJECT_LOCK_FAILED"),
        };

        let cancelar = Arc::new(AtomicBool::new(false));
        estado.proyectos.insert(
            proyecto.to_owned(),
            EjecucionActiva {
                id: id.to_owned(),
                cancelar: cancelar.clone(),
            },
        );

        Ok(ReservaMision {
            cola: self,
            proyecto: proyecto.to_owned(),
            fase: None,
            cancelar,
            lock_path: adquirio_lock,
        })
    }


    pub fn cancelar(&self, id: &str) -> bool {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mision) = estado.proyectos.values().find(|m| m.id == id) {
            mision.cancelar.store(true, Ordering::SeqCst);
            true
        } else if let Some(fase) = estado.fases.get(id) {
            fase.cancelar.store(true, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    pub fn cerrar(&self) -> bool {
        let mut estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        estado.cerrando = true;
        for mision in estado.proyectos.values() {
            mision.cancelar.store(true, Ordering::SeqCst);
        }
        for fase in estado.fases.values() {
            fase.cancelar.store(true, Ordering::SeqCst);
        }
        estado.proyectos.is_empty() && estado.fases.is_empty()
    }
}

impl Drop for ReservaMision<'_> {
    fn drop(&mut self) {
        if let Some(ref lock_path) = self.lock_path {
            let _ = fs::remove_file(lock_path);
        }
        let mut estado = self.cola.estado.lock().unwrap_or_else(|e| e.into_inner());
        match &self.fase {
            Some(id) => { estado.fases.remove(id); }
            None => { estado.proyectos.remove(&self.proyecto); }
        }
    }
}
