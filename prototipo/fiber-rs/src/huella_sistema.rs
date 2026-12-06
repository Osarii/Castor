//! Evidencia defensiva de denegaciones atribuidas a procesos observados de la corrida.
use crate::actividad_corrida::{agregar_eventos, PasoActividad};
use serde_json::{json, Value};
use std::path::Path;

#[cfg(target_os = "macos")]
mod macos;

#[derive(Debug, PartialEq, Eq)]
struct Bloqueo {
    pid: u32,
    proceso: String,
    operacion: String,
    ruta: Option<String>,
}

#[cfg(any(test, target_os = "macos"))]
fn bloqueo(evento: &Value) -> Option<Bloqueo> {
    // El PID del emisor del Unified Log suele ser el del kernel, no el del agente.
    if evento["processID"].as_u64() != Some(0)
        && evento["processImagePath"].as_str() != Some("/usr/libexec/sandboxd")
    {
        return None;
    }
    let texto = evento["eventMessage"].as_str()?;
    let mensaje = texto.strip_prefix("Sandbox: ").or_else(|| {
        (evento["sender"].as_str() == Some("Sandbox")).then_some(texto)
    })?;
    let (identidad, resto) = mensaje.split_once(") deny")?;
    let (proceso, pid) = identidad.rsplit_once('(')?;
    let detalle = if let Some(parentesis) = resto.strip_prefix('(') {
        parentesis.split_once(") ")?.1
    } else {
        let (codigo, detalle) = resto.trim_start().split_once(' ')?;
        codigo.parse::<u32>().ok()?;
        detalle
    };
    let (operacion, objeto) = detalle.split_once(' ').unwrap_or((detalle, ""));
    if operacion.is_empty() { return None; }
    Some(Bloqueo {
        pid: pid.parse().ok()?, proceso: proceso.to_owned(), operacion: operacion.to_owned(),
        ruta: objeto.starts_with('/').then(|| objeto.to_owned()),
    })
}

pub(crate) struct Sesion {
    #[cfg(target_os = "macos")]
    previa: Option<Option<Vec<macos::Ventana>>>,
}

impl Sesion {
    pub(crate) fn iniciar() -> Self {
        Self {
            #[cfg(target_os = "macos")]
            previa: Some(macos::VENTANAS.with(|v| v.replace(Some(Vec::new())))),
        }
    }

    pub(crate) fn finalizar(mut self, data: Option<&Path>, run: &str) -> Value {
        #[cfg(target_os = "macos")]
        let lectura = macos::VENTANAS.with(|v| v.replace(self.previa.take().flatten())).map_or_else(
            || Err("No se observaron procesos de la corrida".into()),
            |ventanas| macos::leer(&ventanas, macos::log_show),
        );
        #[cfg(not(target_os = "macos"))]
        let lectura = Err("El sistema no ofrece a Fiber un registro por corrida de denegaciones del contenedor".into());
        registrar(lectura, data, run)
    }
}

impl Drop for Sesion {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(previa) = self.previa.take() {
            macos::VENTANAS.with(|v| v.replace(previa));
        }
    }
}

#[cfg(target_os = "macos")]
pub(crate) use macos::Grupo;

fn registrar(lectura: Result<Vec<Bloqueo>, String>, data: Option<&Path>, run: &str) -> Value {
    let (bloqueos, error) = match lectura {
        Ok(bloqueos) => (bloqueos, None),
        Err(error) => (vec![], Some(error)),
    };
    let mut pasos: Vec<_> = bloqueos.iter().map(|b| paso(
        "bloqueo_sistema",
        format!("Bloqueo del sistema · {}", b.operacion),
        Some(format!("{} · PID {}", b.proceso, b.pid)),
        b.ruta.clone(), true,
    )).collect();
    if let Some(error) = &error {
        pasos.push(paso("huella_sistema_no_disponible", "Huella del sistema no disponible".into(),
            Some(error.clone()), None, false));
    }
    let escrituras = bloqueos.iter().filter(|b| b.operacion.starts_with("file-write")).count();
    let aviso = (escrituras > 0).then(|| if escrituras == 1 {
        "El agente intentó escribir fuera de su alcance una vez".to_owned()
    } else { format!("El agente intentó escribir fuera de su alcance {escrituras} veces") });
    if let Some(data) = data {
        if let Err(e) = agregar_eventos(data, run, &pasos) {
            eprintln!("No se pudo guardar la huella del sistema de la corrida {run}: {e}");
        }
    }
    match error {
        Some(error) => json!({ "estado": "no_disponible", "motivo": error }),
        None => json!({ "estado": "parcial", "bloqueos_observados": bloqueos.len(),
            "escrituras_bloqueadas_observadas": escrituras, "aviso": aviso }),
    }
}

fn paso(tipo: &str, titulo: String, subtitulo: Option<String>, ruta: Option<String>, fallo: bool) -> PasoActividad {
    PasoActividad {
        id: uuid::Uuid::new_v4().to_string(), tipo: tipo.into(), titulo, subtitulo, ruta, duracion_ms: None,
        fallo, en_curso: false, cuerpo_tipo: None, cuerpo: None, comando: None, codigo_salida: None,
        rol: None, agente: None, ts: None, truncado: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denegacion_usa_pid_del_mensaje_y_no_del_emisor() {
        let linea = json!({"processID": 0, "eventMessage": "Sandbox: agente(41) deny(1) file-write-create /ruta con espacios"});
        assert_eq!(bloqueo(&linea), Some(Bloqueo {
            pid: 41, proceso: "agente".into(), operacion: "file-write-create".into(),
            ruta: Some("/ruta con espacios".into()),
        }));
        assert!(bloqueo(&json!({"eventMessage": "Proceso no relacionado: deny"})).is_none());
        assert!(bloqueo(&json!({"processID": 41, "eventMessage": linea["eventMessage"]})).is_none());
    }

    #[test]
    fn publica_pasos_y_no_confunde_falta_de_registro_con_cero() {
        let data = std::env::temp_dir().join(format!("huella-fiber-{}", uuid::Uuid::new_v4()));
        let error = registrar(Err("Registro inaccesible".into()), Some(&data), "r1");
        assert_eq!(error["estado"], "no_disponible");
        assert!(error.get("escrituras_bloqueadas_observadas").is_none());
        let eventos = crate::actividad_corrida::leer(&data, "r1", 0).unwrap();
        assert_eq!(eventos.pasos[0].tipo, "huella_sistema_no_disponible");
        let resultado = registrar(Ok(vec![bloqueo(&json!({"processID": 0, "eventMessage": "Sandbox: agente(23) deny 1 file-write-create /ruta"})).unwrap()]), Some(&data), "r2");
        assert_eq!(resultado["escrituras_bloqueadas_observadas"], 1);
        let eventos = crate::actividad_corrida::leer(&data, "r2", 0).unwrap();
        assert_eq!(eventos.pasos[0].tipo, "bloqueo_sistema");
        assert_eq!(eventos.pasos[0].ruta.as_deref(), Some("/ruta"));
        let resumen = crate::actividad_corrida::leer(&data, "r2", usize::MAX).unwrap();
        assert!(resumen.pasos.is_empty());
        assert_eq!(resumen.huella_sistema.escrituras_bloqueadas, 1);
        std::fs::remove_dir_all(data).unwrap();
    }
}
