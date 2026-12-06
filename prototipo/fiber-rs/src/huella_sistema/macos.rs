use super::{bloqueo, Bloqueo, Value};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(super) struct Ventana {
    pids: BTreeSet<u32>,
    inicio: u64,
    fin: u64,
}

thread_local! {
    pub(super) static VENTANAS: RefCell<Option<Vec<Ventana>>> = const { RefCell::new(None) };
}

fn ahora() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

pub(crate) struct Grupo {
    pgid: i32,
    ventana: Ventana,
    proxima_muestra: Instant,
}

impl Grupo {
    pub(crate) fn nuevo(pgid: i32) -> Option<Self> {
        VENTANAS.with(|v| v.borrow().as_ref().map(|_| Self {
            pgid, ventana: Ventana { pids: BTreeSet::from([pgid as u32]), inicio: ahora(), fin: 0 },
            proxima_muestra: Instant::now(),
        }))
    }

    pub(crate) fn observar(&mut self) {
        let instante = Instant::now();
        if instante < self.proxima_muestra { return; }
        self.proxima_muestra = instante + Duration::from_millis(15);
        // PROC_PGRP_ONLY (sys/proc_info.h). El kernel devuelve bytes escritos.
        let mut pids = [0i32; 512];
        let bytes = unsafe { libc::proc_listpids(2, self.pgid as u32, pids.as_mut_ptr().cast(),
            std::mem::size_of_val(&pids) as i32) };
        let n = (bytes.max(0) as usize / std::mem::size_of::<i32>()).min(pids.len());
        self.ventana.pids.extend(pids[..n].iter().filter(|p| **p > 0).map(|p| *p as u32));
    }
}

impl Drop for Grupo {
    fn drop(&mut self) {
        self.ventana.fin = ahora();
        VENTANAS.with(|v| {
            if let Some(ventanas) = v.borrow_mut().as_mut() {
                ventanas.push(Ventana {
                    pids: std::mem::take(&mut self.ventana.pids), inicio: self.ventana.inicio, fin: self.ventana.fin,
                });
            }
        });
    }
}

pub(super) fn leer(ventanas: &[Ventana], lector: impl FnOnce(&str, &str, &BTreeSet<u32>) -> Result<Vec<Value>, String>) -> Result<Vec<Bloqueo>, String> {
    let mut pids = BTreeSet::new();
    let mut limites = Vec::with_capacity(ventanas.len());
    for v in ventanas {
        pids.extend(&v.pids);
        limites.push((fecha(v.inicio)?, fecha(v.fin)?, &v.pids));
    }
    let inicio = limites.iter().map(|x| x.0.as_str()).min().ok_or("No se observaron procesos de la corrida")?;
    let fin = ventanas.iter().map(|v| v.fin).max().unwrap_or_default();
    let eventos = lector(inicio, &fecha(fin + 1)?, &pids)?;
    Ok(eventos.iter().filter_map(|evento| {
        let b = bloqueo(evento)?;
        let fecha = evento["timestamp"].as_str()?.get(..19)?;
        limites.iter().any(|(inicio, fin, pids)| fecha >= inicio && fecha <= fin && pids.contains(&b.pid)).then_some(b)
    }).collect())
}

fn fecha(s: u64) -> Result<String, String> {
    let segundos: libc::time_t = s.try_into().map_err(|_| "Hora fuera del rango del sistema")?;
    let mut fecha = std::mem::MaybeUninit::<libc::tm>::uninit();
    if unsafe { libc::gmtime_r(&segundos, fecha.as_mut_ptr()) }.is_null() {
        return Err("No se pudo formatear la ventana del registro".into());
    }
    let fecha = unsafe { fecha.assume_init() };
    Ok(format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        fecha.tm_year + 1900, fecha.tm_mon + 1, fecha.tm_mday, fecha.tm_hour, fecha.tm_min, fecha.tm_sec))
}

pub(super) fn log_show(inicio: &str, fin: &str, pids: &BTreeSet<u32>) -> Result<Vec<Value>, String> {
    if pids.len() > 256 { return Err("Demasiados procesos observados para consultar el registro".into()); }
    let filtro = pids.iter().map(|pid| format!(r#"eventMessage CONTAINS "({pid}) deny""#))
        .collect::<Vec<_>>().join(" OR ");
    let predicado = format!(r#"(process == "kernel" OR process == "sandboxd") AND eventMessage CONTAINS "deny" AND ({filtro})"#);
    let mut hijo = Command::new("/usr/bin/log")
        .args(["show", "--style", "json", "--timezone", "UTC", "--start", inicio, "--end", fin, "--predicate", &predicado])
        .stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| "No se pudo iniciar la lectura del registro de macOS")?;
    const LIMITE_BYTES: u64 = 8 * 1024 * 1024;
    let salida = hijo.stdout.take().ok_or("No se pudo abrir la salida del registro de macOS")?;
    let lector = std::thread::spawn(move || {
        let mut bytes = Vec::new();
        salida.take(LIMITE_BYTES + 1).read_to_end(&mut bytes).map(|_| bytes)
    });
    let plazo = Instant::now() + Duration::from_secs(5);
    let estado = loop {
        match hijo.try_wait() {
            Ok(Some(estado)) => break Ok(estado),
            Ok(None) if Instant::now() < plazo => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = hijo.kill();
                let _ = hijo.wait();
                break Err("La consulta del registro de macOS no terminó dentro del plazo");
            }
        }
    };
    let bytes = lector.join().map_err(|_| "Falló la lectura del registro de macOS")?
        .map_err(|_| "Registro de macOS ilegible")?;
    if bytes.len() as u64 > LIMITE_BYTES { return Err("El registro de macOS excedió el límite de lectura".into()); }
    if !estado?.success() { return Err("macOS denegó o no pudo completar la consulta del registro".into()); }
    serde_json::from_slice(&bytes).map_err(|_| "Registro de macOS ilegible".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn correlaciona_proceso_padre_e_hijo_por_ventana_y_excluye_otras_corridas() {
        let ventanas = [Ventana { pids: BTreeSet::from([40, 41]), inicio: 100, fin: 105 }];
        let filas = leer(&ventanas, |_, _, pids| {
            assert_eq!(pids, &BTreeSet::from([40, 41]));
            Ok([(40, 101), (41, 104), (50, 103), (41, 110)].map(|(pid, s)| json!({
                "eventMessage": format!("Sandbox: agente({pid}) deny 1 file-write-create /ruta"),
                "processID": 0,
                "timestamp": format!("{}.000+0000", fecha(s).unwrap())
            })).to_vec())
        }).unwrap();
        assert_eq!(filas.iter().map(|b| b.pid).collect::<Vec<_>>(), [40, 41]);
    }
}
