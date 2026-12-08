use super::modelos::{Modelo, instalado};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
use whisper_rs::{FullParams, SamplingStrategy, WhisperContext, WhisperContextParameters};

pub const FRECUENCIA: usize = 16_000;
pub const MAX_MUESTRAS: usize = 60 * FRECUENCIA;

#[derive(Debug, Serialize)]
pub struct Transcripcion {
    texto: String,
    segundos_audio: f64,
    segundos_proceso: f64,
}

pub trait Transcriptor {
    fn reconocer(&mut self, ruta: &Path, audio: &[f32]) -> Result<String, String>;
}
impl<F> Transcriptor for F
where
    F: FnMut(&Path, &[f32]) -> Result<String, String>,
{
    fn reconocer(&mut self, ruta: &Path, audio: &[f32]) -> Result<String, String> {
        self(ruta, audio)
    }
}

pub fn transcribir(
    ruta: &Path,
    modelo: Modelo,
    audio: &[f32],
    mut motor: impl Transcriptor,
) -> Result<Transcripcion, String> {
    if audio.len() > MAX_MUESTRAS || audio.iter().any(|m| !m.is_finite() || m.abs() > 1.) {
        return Err("El audio contiene muestras inválidas o dura más de 60 segundos.".into());
    }
    if !instalado(ruta, modelo) {
        return Err("El modelo de voz activo aún no está instalado.".into());
    }
    let inicio = Instant::now();
    let recortado = recortar(audio);
    let texto = if recortado.is_empty() {
        String::new()
    } else {
        motor.reconocer(ruta, recortado)?.trim().to_owned()
    };
    Ok(Transcripcion {
        texto,
        segundos_audio: audio.len() as f64 / FRECUENCIA as f64,
        segundos_proceso: inicio.elapsed().as_secs_f64(),
    })
}

fn recortar(audio: &[f32]) -> &[f32] {
    const VENTANA: usize = FRECUENCIA / 50;
    const MARGEN: usize = FRECUENCIA / 10;
    const UMBRAL: f32 = 0.006;
    let mut inicio = None;
    let mut fin = 0;
    let mut ventanas_con_voz = 0;
    for (i, ventana) in audio.chunks(VENTANA).enumerate() {
        let energia = ventana.iter().map(|m| m * m).sum::<f32>() / ventana.len() as f32;
        if energia >= UMBRAL * UMBRAL {
            inicio.get_or_insert(i * VENTANA);
            fin = (i + 1) * VENTANA;
            ventanas_con_voz += 1;
        }
    }
    match inicio {
        Some(inicio) if ventanas_con_voz >= 5 => {
            &audio[inicio.saturating_sub(MARGEN)..(fin + MARGEN).min(audio.len())]
        }
        _ => &[],
    }
}

pub struct Cache {
    archivo: PathBuf,
    contexto: WhisperContext,
    ultimo_uso: Instant,
}

impl Cache {
    pub fn vencido(&self) -> bool {
        self.ultimo_uso.elapsed() >= Duration::from_secs(600)
    }

    pub fn usar(cache: &mut Option<Self>, ruta: &Path, audio: &[f32]) -> Result<String, String> {
        if !cache
            .as_ref()
            .is_some_and(|c| c.archivo == ruta && !c.vencido())
        {
            let mut parametros = WhisperContextParameters::default();
            // Metal produce transcripciones incorrectas en Mac Intel.
            parametros.use_gpu(false);
            let contexto = WhisperContext::new_with_params(ruta, parametros)
                .map_err(|e| format!("No se pudo cargar el modelo de voz: {e}"))?;
            *cache = Some(Self {
                archivo: ruta.into(),
                contexto,
                ultimo_uso: Instant::now(),
            });
        }
        let cache = cache.as_mut().expect("contexto de voz cargado");
        let resultado = cache.reconocer(audio);
        cache.ultimo_uso = Instant::now();
        resultado
    }

    fn reconocer(&self, audio: &[f32]) -> Result<String, String> {
        let error = |e| format!("No se pudo transcribir el audio: {e}");
        let mut estado = self.contexto.create_state().map_err(error)?;
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(hilos());
        params.set_language(Some("es"));
        params.set_translate(false);
        params.set_no_context(true);
        params.set_no_timestamps(true);
        params.set_suppress_blank(true);
        params.set_suppress_nst(true);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        estado.full(params, audio).map_err(error)?;
        let mut texto = String::new();
        for segmento in estado.as_iter() {
            if segmento.no_speech_probability() < 0.6 {
                texto.push_str(segmento.to_str().map_err(error)?);
            }
        }
        Ok(texto)
    }
}

fn hilos() -> i32 {
    #[cfg(target_os = "macos")]
    {
        use std::ffi::{c_char, c_int, c_void};
        unsafe extern "C" {
            fn sysctlbyname(
                name: *const c_char,
                oldp: *mut c_void,
                oldlenp: *mut usize,
                newp: *mut c_void,
                newlen: usize,
            ) -> c_int;
        }
        let mut fisicos = 0i32;
        let mut tamano = size_of::<i32>();
        // hw.physicalcpu devuelve un entero de 32 bits en macOS.
        let resultado = unsafe {
            sysctlbyname(
                c"hw.physicalcpu".as_ptr(),
                (&mut fisicos as *mut i32).cast(),
                &mut tamano,
                std::ptr::null_mut(),
                0,
            )
        };
        return if resultado == 0 && tamano == size_of::<i32>() {
            fisicos.clamp(1, 6)
        } else {
            1
        };
    }
    #[cfg(not(target_os = "macos"))]
    std::thread::available_parallelism().map_or(1, |n| n.get().min(6) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Simulado<'a> {
        llamado: &'a mut bool,
        salida: &'a str,
    }
    impl Transcriptor for Simulado<'_> {
        fn reconocer(&mut self, _: &Path, audio: &[f32]) -> Result<String, String> {
            *self.llamado = true;
            assert!(audio.iter().any(|m| *m != 0.));
            Ok(self.salida.into())
        }
    }

    struct Archivo(PathBuf);
    impl Drop for Archivo {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }
    fn modelo_de_prueba() -> Archivo {
        let archivo = Archivo(std::env::temp_dir().join(uuid::Uuid::new_v4().to_string()));
        std::fs::File::create_new(&archivo.0)
            .unwrap()
            .set_len(Modelo::Rapido.bytes())
            .unwrap();
        archivo
    }

    #[test]
    fn devuelve_exactamente_la_salida_del_motor() {
        let ruta = modelo_de_prueba();
        let mut llamado = false;
        let audio = vec![0.1; FRECUENCIA];
        let r = transcribir(
            &ruta.0,
            Modelo::Rapido,
            &audio,
            Simulado {
                llamado: &mut llamado,
                salida: " Un resultado. ",
            },
        )
        .unwrap();
        assert!(llamado);
        assert_eq!(r.texto, "Un resultado.");
        assert_eq!(r.segundos_audio, 1.);
    }

    #[test]
    fn rechaza_un_modelo_ausente() {
        let ruta = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut llamado = false;
        assert!(
            transcribir(
                &ruta,
                Modelo::Rapido,
                &[],
                Simulado {
                    llamado: &mut llamado,
                    salida: ""
                }
            )
            .unwrap_err()
            .contains("no está instalado")
        );
        assert!(!llamado);
    }

    #[test]
    fn recorta_ambos_extremos_y_conserva_el_margen() {
        let mut audio = vec![0.; FRECUENCIA * 3];
        audio[FRECUENCIA..2 * FRECUENCIA].fill(0.1);
        assert_eq!(recortar(&audio), &audio[14_400..33_600]);
    }

    #[test]
    fn jamas_rellena_silencio_ni_resultados_vacios() {
        let ruta = modelo_de_prueba();
        let mut llamado = false;
        let mut audio = vec![0.; FRECUENCIA];
        assert!(
            transcribir(
                &ruta.0,
                Modelo::Rapido,
                &audio,
                Simulado {
                    llamado: &mut llamado,
                    salida: "Texto espurio"
                }
            )
            .unwrap()
            .texto
            .is_empty()
        );
        assert!(!llamado);
        audio.fill(0.1);
        assert!(
            transcribir(
                &ruta.0,
                Modelo::Rapido,
                &audio,
                Simulado {
                    llamado: &mut llamado,
                    salida: ""
                }
            )
            .unwrap()
            .texto
            .is_empty()
        );
        assert!(llamado);
    }
}
