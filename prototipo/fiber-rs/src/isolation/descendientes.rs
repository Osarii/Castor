//! Rastreo de descendientes que abandonan el grupo de procesos del hijo.
//!
//! `killpg` solo alcanza al grupo propio; un lanzador que abre procesos con
//! `detached: true` (setsid) deja nietos en otra sesión que heredan la tubería
//! de salida. Se observa el árbol mientras el hijo vive para poder cerrarlos.

use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Cada cuánto se recorre la tabla de procesos mientras el hijo vive.
const INTERVALO: Duration = Duration::from_millis(100);

#[derive(Clone, Copy, PartialEq, Eq)]
struct Info {
    ppid: i32,
    pgid: i32,
    /// Instante de arranque, para no confundir un pid reutilizado.
    inicio: (u64, u64),
}

fn info(pid: i32) -> Option<Info> {
    let mut bsd: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let tam = std::mem::size_of::<libc::proc_bsdinfo>() as i32;
    let leido = unsafe {
        libc::proc_pidinfo(pid, libc::PROC_PIDTBSDINFO, 0, (&mut bsd as *mut libc::proc_bsdinfo).cast(), tam)
    };
    (leido == tam).then(|| Info {
        ppid: bsd.pbi_ppid as i32,
        pgid: bsd.pbi_pgid as i32,
        inicio: (bsd.pbi_start_tvsec, bsd.pbi_start_tvusec),
    })
}

fn todos_los_pids() -> Vec<i32> {
    let mut capacidad = 4096usize;
    loop {
        let mut pids = vec![0i32; capacidad];
        let n = unsafe {
            libc::proc_listallpids(pids.as_mut_ptr().cast(), (capacidad * std::mem::size_of::<i32>()) as i32)
        };
        if n <= 0 { return Vec::new(); }
        let n = n as usize;
        if n < capacidad {
            pids.truncate(n);
            return pids;
        }
        capacidad *= 2;
    }
}

/// Descendientes de `raiz` vistos desde que se creó, incluidos los que cambiaron de grupo.
pub(crate) struct Arbol {
    pgid: i32,
    conocidos: HashMap<i32, Info>,
    ultima: Option<Instant>,
}

impl Arbol {
    pub(crate) fn nuevo(raiz: i32) -> Self {
        let mut conocidos = HashMap::new();
        if let Some(i) = info(raiz) { conocidos.insert(raiz, i); }
        Arbol { pgid: raiz, conocidos, ultima: None }
    }

    /// Recorre la tabla de procesos como máximo cada `INTERVALO`.
    pub(crate) fn observar(&mut self) {
        if self.ultima.is_some_and(|t| t.elapsed() < INTERVALO) { return; }
        self.observar_ahora();
    }

    pub(crate) fn observar_ahora(&mut self) {
        self.ultima = Some(Instant::now());
        let tabla: HashMap<i32, Info> = todos_los_pids().into_iter()
            .filter(|&pid| pid > 1)
            .filter_map(|pid| info(pid).map(|i| (pid, i)))
            .collect();
        loop {
            let antes = self.conocidos.len();
            for (pid, i) in &tabla {
                if self.conocidos.contains_key(pid) { continue; }
                let padre_conocido = self.conocidos.get(&i.ppid)
                    .is_some_and(|p| tabla.get(&i.ppid).is_some_and(|a| a.inicio == p.inicio));
                if padre_conocido || i.pgid == self.pgid {
                    self.conocidos.insert(*pid, *i);
                }
            }
            if self.conocidos.len() == antes { break; }
        }
    }

    /// Descendientes vivos fuera del grupo del hijo (los de dentro los cierra `killpg`).
    fn escapados(&self) -> Vec<(i32, Info)> {
        self.conocidos.iter()
            .filter(|(pid, i)| **pid != self.pgid && i.pgid != self.pgid)
            .filter(|(pid, i)| info(**pid).is_some_and(|actual| actual.inicio == i.inicio))
            .map(|(pid, i)| (*pid, *i))
            .collect()
    }

    pub(crate) fn hay_escapados(&self) -> bool {
        !self.escapados().is_empty()
    }

    fn senalar(&self, senal: i32) {
        for (pid, i) in self.escapados() {
            // Solo se cierra el grupo entero si su líder es también descendiente.
            let lider_propio = i.pgid == pid
                || self.conocidos.get(&i.pgid).is_some_and(|l| info(i.pgid).is_some_and(|a| a.inicio == l.inicio));
            unsafe {
                if lider_propio { libc::kill(-i.pgid, senal); }
                libc::kill(pid, senal);
            }
        }
    }

    /// Termina a los descendientes escapados: SIGTERM, espera breve y SIGKILL.
    /// Devuelve si había alguno.
    pub(crate) fn terminar_escapados(&self) -> bool {
        if !self.hay_escapados() { return false; }
        self.senalar(libc::SIGTERM);
        let inicio = Instant::now();
        while self.hay_escapados() && inicio.elapsed() < Duration::from_secs(2) {
            std::thread::sleep(Duration::from_millis(20));
        }
        if self.hay_escapados() { self.senalar(libc::SIGKILL); }
        let inicio = Instant::now();
        while self.hay_escapados() && inicio.elapsed() < Duration::from_secs(1) {
            std::thread::sleep(Duration::from_millis(20));
        }
        true
    }
}
