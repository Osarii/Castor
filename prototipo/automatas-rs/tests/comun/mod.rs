use automatas_rs::{Disparador, EntradaAutomatizacion, Paso, Salida};
use std::{fs, path::PathBuf};

pub struct Datos(pub PathBuf);

impl Datos {
    pub fn nuevos() -> Self {
        let ruta = std::env::temp_dir().join(format!("quimera-prueba-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&ruta).unwrap();
        Self(ruta)
    }
}

impl Drop for Datos {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub fn entrada(carpeta: PathBuf, disparador: Disparador) -> EntradaAutomatizacion {
    EntradaAutomatizacion {
        id: None,
        proyecto_id: "facturas".into(),
        nombre: "Resumen semanal de facturas".into(),
        disparador,
        pasos: vec![Paso::Agente {
            fallos: Default::default(),
            id: String::new(),
            nombre: None,
            agente: "codex".into(),
            cuenta: None,
            instruccion: "Resume las facturas de la carpeta.".into(),
            carpeta,
        }],
        salida: Salida {
            aviso: true,
            chat_proyecto: true,
        },
        pausada: false,
    }
}
