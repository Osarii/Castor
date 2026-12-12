#[cfg(unix)]
use fiber_rs::actividad_corrida::{self, AlcanceActividad, ActividadCorrida, PasoActividad};
#[cfg(unix)]
use std::{collections::HashMap, fs, io::{BufRead, BufReader, Write}, path::Path, time::{Duration, Instant}};

#[cfg(unix)]
fn leer_antes(ruta: &Path, desde: usize, patrones: &[String]) -> ActividadCorrida {
    let mut lector = BufReader::new(fs::File::open(ruta).unwrap());
    let mut linea = String::new();
    let mut pasos = Vec::new();
    let mut total = 0;
    let mut ultimos = HashMap::new();
    loop {
        linea.clear();
        if lector.read_line(&mut linea).unwrap() == 0 { break; }
        let Ok(paso) = serde_json::from_str::<PasoActividad>(&linea) else { continue };
        if paso.tipo == "archivo" {
            if let Some(ruta) = &paso.ruta {
                ultimos.insert(ruta.clone(), paso.cuerpo.as_deref().is_some_and(|c| !c.is_empty()));
            }
        }
        if total >= desde { pasos.push(paso); }
        total += 1;
    }
    let mut fuera: Vec<_> = ultimos.into_iter().filter_map(|(ruta, con_cuerpo)| {
        (con_cuerpo && !fiber_rs::scope_audit::ruta_autorizada(&ruta, patrones)).then_some(ruta)
    }).collect();
    fuera.sort();
    ActividadCorrida { pasos, total, alcance: AlcanceActividad { definido: true, fuera }, huella_sistema: Default::default(), paso_vivo: None, ultimo_evento_ms: None, uso_en_curso: Default::default() }
}

#[cfg(unix)]
fn cpu() -> f64 {
    let mut r = unsafe { std::mem::zeroed::<libc::rusage>() };
    assert_eq!(unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut r) }, 0);
    (r.ru_utime.tv_sec + r.ru_stime.tv_sec) as f64
        + (r.ru_utime.tv_usec + r.ru_stime.tv_usec) as f64 / 1_000_000.0
}

#[cfg(unix)]
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let antes = args[1] == "antes";
    let bytes = fs::read(&args[2]).unwrap();
    let lineas: Vec<_> = bytes.split_inclusive(|b| *b == b'\n').collect();
    let dir = Path::new(&args[3]);
    fs::create_dir_all(dir.join("objetivos-actividad")).unwrap();
    let ruta = dir.join("objetivos-actividad/medicion.jsonl");
    let mut salida = fs::File::create(&ruta).unwrap();
    let patrones = vec!["src/**".to_owned()];
    let mut cursor = 0;
    let mut n = 0;
    let mut parseados = 0;
    let mut leer = || {
        let resultado = if antes {
            let resultado = leer_antes(&ruta, cursor, &patrones);
            parseados += resultado.total;
            resultado
        } else {
            actividad_corrida::leer_con_alcance(dir, "medicion", cursor, &patrones).unwrap()
        };
        assert_eq!(resultado.total, cursor + resultado.pasos.len());
        cursor = resultado.total;
        std::hint::black_box(resultado);
        n += 1;
    };
    for (escenario, pasos) in [("corrida", 40), ("reposo", 20)] {
        let inicio = Instant::now();
        let cpu_inicio = cpu();
        for paso in 0..pasos {
            if escenario == "corrida" {
                let parte = &lineas[paso * lineas.len() / pasos..(paso + 1) * lineas.len() / pasos];
                salida.write_all(&parte.concat()).unwrap();
            }
            leer();
            std::thread::sleep(Duration::from_millis(250).saturating_sub(inicio.elapsed().saturating_sub(Duration::from_millis(paso as u64 * 250))));
        }
        let duracion = inicio.elapsed().as_secs_f64();
        println!("{escenario}: CPU {:.4} %, {:.3} s", (cpu() - cpu_inicio) * 100.0 / duracion, duracion);
    }
    drop(leer);
    println!("{n} lecturas, {} bytes, {} líneas, {parseados} parseos (base), {cursor} pasos válidos (caché)", bytes.len(), lineas.len());
    fs::remove_file(ruta).unwrap();
}

#[cfg(not(unix))]
fn main() {
    eprintln!("La medición usa getrusage y requiere un sistema Unix.");
}
