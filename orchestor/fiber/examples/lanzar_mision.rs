// Herramienta de desarrollo (sin UI): lanza una misión real por el backend de Weir y muestra sus eventos.
// Uso: WEIR_EJECUTOR=real WEIR_DATA_DIR=<dir> cargo run -p fiber --example lanzar_mision -- manifiesto.json
// Gasta cuota de los proveedores configurados (ORCHESTOR_*_MODEL).
use fiber::backend::FiberBackend;
use fiber::real_backend::RealFiberBackend;
use std::{thread, time::Duration};
fn main() {
    let path = std::env::args().nth(1).expect("ruta del manifiesto");
    let json = std::fs::read_to_string(path).unwrap();
    let b = RealFiberBackend::new();
    // WEIR_PUENTE_CASTOR=1 enciende el puente Fiber -> Castor (Run C: reparación con guía de Castor).
    if std::env::var("WEIR_PUENTE_CASTOR").as_deref() == Ok("1") {
        match b.configurar_puente_castor(true) {
            Ok(_) => println!("puente_castor=activo"),
            Err(e) => println!("puente_castor ERROR {e:?}"),
        }
    }
    println!("real={}", b.is_real_executor());
    let d = match b.crear_mision(&json) {
        Ok(d) => d,
        Err(e) => {
            println!("ERROR crear: {e:?}");
            return;
        }
    };
    let id = d.resumen.id.clone();
    println!("run_id={id}");
    let mut visto = 0usize;
    loop {
        thread::sleep(Duration::from_secs(5));
        let Ok(d) = b.detalle_mision(&id) else {
            println!("detalle no disponible");
            continue;
        };
        for e in d.eventos.iter().skip(visto) {
            println!("[{}] {} {:?} {}", e.en, e.tipo, e.agente, e.resumen);
        }
        visto = d.eventos.len();
        if d.resumen.estado != "RUNNING" {
            println!(
                "FIN estado={} veredicto={} verificado={}",
                d.resumen.estado, d.resumen.veredicto, d.veredicto.verificado
            );
            println!(
                "castor habilitado={} consultado={} consultas={:?}",
                d.castor.habilitado, d.castor.consultado, d.castor.consultas
            );
            break;
        }
    }
}
