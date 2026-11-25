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

    /// Plazas libres para fases concurrentes (0 si se está cerrando).
    pub fn plazas_libres(&self) -> usize {
        let estado = self.estado.lock().unwrap_or_else(|e| e.into_inner());
        if estado.cerrando { 0 } else { self.limite().saturating_sub(estado.total()) }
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
                        #[cfg(unix)]
                        let vivo = std::process::Command::new("kill")
                            .arg("-0")
                            .arg(_bloqueo_pid.to_string())
                            .stdout(std::process::Stdio::null())
                            .stderr(std::process::Stdio::null())
                            .status()
                            .map(|s| s.success())
                            .unwrap_or(false);
                        #[cfg(not(unix))]
                        let vivo = true;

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

    pub fn id_activo(&self) -> Option<String> {
        self.estado
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .proyectos
            .values()
            .next()
            .map(|m| m.id.clone())
            .or_else(|| {
                self.estado.lock().unwrap_or_else(|e| e.into_inner()).fases.keys().next().cloned()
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
