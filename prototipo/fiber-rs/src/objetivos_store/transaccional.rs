//! Abre el bloqueo solo durante cada operación; nunca durante una misión.
use super::{JsonObjetivosStore, ObjetivosStore};
use crate::objetivos::{NuevoObjetivo, Objetivo};
use serde_json::Value;
use std::path::PathBuf;

pub struct StorePorOperacion {
    data: PathBuf,
}

impl StorePorOperacion {
    pub fn nuevo(data: PathBuf) -> Self { Self { data } }
    fn abrir(&self) -> Result<JsonObjetivosStore, String> {
        // Hasta 5 s: perder el resultado de una fase por un candado ocupado es peor que esperar.
        for _ in 0..250 {
            match JsonObjetivosStore::abrir(&self.data) {
                Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(20)),
                resultado => return resultado,
            }
        }
        JsonObjetivosStore::abrir(&self.data)
    }
}

impl ObjetivosStore for StorePorOperacion {
    fn listar(&self) -> Result<Vec<Objetivo>, String> { self.abrir()?.listar() }
    fn obtener(&self, id: &str) -> Result<Objetivo, String> { self.abrir()?.obtener(id) }
    fn crear(&mut self, objetivo: &Objetivo) -> Result<(), String> { self.abrir()?.crear(objetivo) }
    fn cambiar(&mut self, id: &str, evento: &str, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> {
        self.abrir()?.cambiar(id, evento, f)
    }
    fn cambiar_con_detalle(&mut self, id: &str, evento: &str, detalle: Value, f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>) -> Result<Objetivo, String> {
        self.abrir()?.cambiar_con_detalle(id, evento, detalle, f)
    }
    fn eliminar(&mut self, id: &str) -> Result<(), String> { self.abrir()?.eliminar(id) }
    fn eventos(&self, id: &str) -> Result<Value, String> { self.abrir()?.eventos(id) }
    fn reporte(&self, id: &str) -> Result<Value, String> { self.abrir()?.reporte(id) }
    fn guardar_plantilla(&mut self, nombre: &str, objetivo: &Objetivo) -> Result<Value, String> { self.abrir()?.guardar_plantilla(nombre, objetivo) }
    fn listar_plantillas(&self) -> Result<Value, String> { self.abrir()?.listar_plantillas() }
    fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String> { self.abrir()?.obtener_plantilla(id) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acceso_denegado_al_crear_el_candado_solo_se_reintenta_en_windows() {
        let denegado = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        assert_eq!(super::super::candado_en_transito(&denegado), cfg!(windows));
        assert!(!super::super::candado_en_transito(&std::io::Error::from(std::io::ErrorKind::NotFound)));
    }

    #[test]
    fn espera_a_un_candado_ocupado_mas_de_medio_segundo() {
        let data = std::env::temp_dir().join(format!("quimera-candado-{}", uuid::Uuid::new_v4()));
        let ocupado = JsonObjetivosStore::abrir(&data).unwrap();
        let soltar = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(900));
            drop(ocupado);
        });
        assert!(StorePorOperacion::nuevo(data.clone()).listar().is_ok());
        soltar.join().unwrap();
        let _ = std::fs::remove_dir_all(data);
    }
}
