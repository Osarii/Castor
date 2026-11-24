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
        for _ in 0..20 {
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
