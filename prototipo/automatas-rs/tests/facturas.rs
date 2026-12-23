mod comun;

use automatas_rs::{Almacen, Disparador, Ejecutor, Estado, Motivo, Paso, ejecutar, vencidas};
use chrono::{Local, TimeZone};
use std::{fs, path::PathBuf, sync::atomic::AtomicBool};

struct Facturador;

impl Ejecutor for Facturador {
    fn correr(&self, paso: &Paso, prompt: &str, _: &AtomicBool) -> Result<String, String> {
        assert!(prompt.contains("Resume las facturas de la carpeta."));
        assert!(prompt.contains("Trabajas en solo lectura"));
        let Paso::Agente { carpeta, .. } = paso else {
            panic!("Se esperaba un agente")
        };
        let mut archivos: Vec<_> = fs::read_dir(carpeta)
            .unwrap()
            .map(|archivo| archivo.unwrap().path())
            .collect();
        archivos.sort();
        let mut resumen = String::from("# Facturas encontradas\n");
        for archivo in archivos {
            let contenido = fs::read_to_string(archivo).unwrap();
            resumen.push_str(&format!(
                "- {}\n",
                contenido.lines().collect::<Vec<_>>().join(" · ")
            ));
        }
        Ok(resumen)
    }
}

#[test]
fn guarda_el_resumen_de_las_facturas_del_lunes() {
    let datos = comun::Datos::nuevos();
    let almacen = Almacen::nuevo(&datos.0);
    let carpeta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/datos/facturas");
    let entrada = comun::entrada(
        carpeta,
        Disparador::Semanal {
            dias: vec![1],
            hora: "08:00".into(),
        },
    );
    let domingo = Local
        .with_ymd_and_hms(2026, 1, 4, 15, 0, 0)
        .unwrap()
        .timestamp_millis();
    let lunes = Local
        .with_ymd_and_hms(2026, 1, 5, 8, 0, 0)
        .unwrap()
        .timestamp_millis();
    let a = almacen.guardar(entrada, domingo).unwrap();
    assert_eq!(a.proxima, Some(lunes));
    let ahora = lunes + 60_000;
    assert_eq!(
        vencidas(&almacen.listar(None).unwrap(), ahora),
        vec![(a.id.clone(), Motivo::Horario)]
    );
    let (a, corrida, error) = almacen
        .iniciar_programada("facturas", &a.id, ahora)
        .unwrap()
        .unwrap();
    assert!(error.is_none());
    let proximo_lunes = Local
        .with_ymd_and_hms(2026, 1, 12, 8, 0, 0)
        .unwrap()
        .timestamp_millis();
    assert_eq!(a.proxima, Some(proximo_lunes));
    let corrida = ejecutar(&a, &Facturador, corrida, &AtomicBool::new(false));
    almacen.terminar(corrida.clone()).unwrap();
    let historial = Almacen::nuevo(&datos.0).corridas(&a.id).unwrap();
    assert_eq!(historial, vec![corrida]);
    assert_eq!(historial[0].estado, Estado::Lista);
    let resumen = historial[0].resumen.as_ref().unwrap();
    assert!(resumen.starts_with("# Facturas encontradas"));
    for dato in [
        "Papelería El Nogal",
        "Mensajería Clara Paz",
        "Suministros Luna Verde",
        "CRC",
        "USD",
    ] {
        assert!(resumen.contains(dato));
    }
}
