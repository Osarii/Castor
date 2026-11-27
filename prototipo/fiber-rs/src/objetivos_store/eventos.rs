use super::RegistroEvento;
use serde::de::{Deserializer, SeqAccess, Visitor};
use std::{fmt, fs::File, io::BufReader, path::Path};

pub(super) fn recorrer(ruta: &Path, visitar: impl FnMut(RegistroEvento)) -> Result<(), String> {
    if !ruta.exists() { return Ok(()); }
    let archivo = File::open(ruta).map_err(|e| format!("STORE_READ_EVENTS: {e}"))?;
    struct Eventos<F>(F);
    impl<'de, F: FnMut(RegistroEvento)> Visitor<'de> for Eventos<F> {
        type Value = ();
        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("un arreglo de eventos de objetivos")
        }
        fn visit_seq<A: SeqAccess<'de>>(mut self, mut seq: A) -> Result<(), A::Error> {
            while let Some(evento) = seq.next_element::<RegistroEvento>()? {
                (self.0)(evento);
            }
            Ok(())
        }
    }
    let mut deserializer = serde_json::Deserializer::from_reader(BufReader::new(archivo));
    deserializer.deserialize_seq(Eventos(visitar)).and_then(|()| deserializer.end())
        .map_err(|e| format!("STORE_EVENTS_CORRUPTED: el archivo de eventos está corrupto ({e}). Conservado sin cambios."))
}
