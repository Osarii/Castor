use crate::{Automatizacion, Corrida, Estado, Paso, ahora};
use std::sync::atomic::{AtomicBool, Ordering};

const SOLO_LECTURA: &str = "Trabajas en solo lectura sobre la carpeta indicada: no crees, modifiques ni borres archivos. Al terminar, responde solo con un resumen en Markdown, en español.";

pub trait Ejecutor {
    fn correr(&self, paso: &Paso, prompt: &str, cancelar: &AtomicBool) -> Result<String, String>;
}

pub fn recortar_resumen(resumen: &mut String) {
    let mut limite = resumen.len().min(64 * 1024);
    while !resumen.is_char_boundary(limite) {
        limite -= 1;
    }
    resumen.truncate(limite);
}

pub fn ejecutar(
    automatizacion: &Automatizacion,
    ejecutor: &(impl Ejecutor + ?Sized),
    mut corrida: Corrida,
    cancelar: &AtomicBool,
) -> Corrida {
    let resultado = automatizacion
        .pasos
        .iter()
        .try_fold(None::<String>, |anterior, paso| {
            if cancelar.load(Ordering::SeqCst) {
                return Err("La corrida se canceló.".into());
            }
            paso.validar()?;
            let Paso::Agente { instruccion, .. } = paso;
            let mut prompt = format!("{instruccion}\n\n{SOLO_LECTURA}");
            if let Some(anterior) = anterior {
                prompt.push_str("\n\nResultado del paso anterior: ");
                prompt.push_str(&anterior);
            }
            let mut resumen = ejecutor.correr(paso, &prompt, cancelar)?;
            recortar_resumen(&mut resumen);
            Ok(Some(resumen))
        });
    corrida.fin = Some(ahora().max(corrida.inicio));
    if cancelar.load(Ordering::SeqCst) {
        corrida.estado = Estado::Cancelada;
    } else {
        match resultado {
            Ok(Some(resumen)) => {
                corrida.estado = Estado::Lista;
                corrida.resumen = Some(resumen);
            }
            Ok(None) => {
                corrida.estado = Estado::Error;
                corrida.error = Some("La automatización no tiene pasos.".into());
            }
            Err(error) => {
                corrida.estado = Estado::Error;
                corrida.error = Some(error);
            }
        }
    }
    corrida
}
