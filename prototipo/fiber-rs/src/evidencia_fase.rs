//! Evidencia generada sobre la copia de la fase y su candidato aislado.
use crate::{isolation::{Aislamiento, ModoAislamiento, SolicitudAislada}, planificacion_fases::{FasePrevista, ruta_local}};
use serde_json::{Value, json};
use std::{
    net::{TcpListener, TcpStream},
    path::Path,
    sync::{OnceLock, atomic::{AtomicBool, Ordering}},
    time::{Duration, Instant},
};

type Capturador = dyn Fn(&Path, &str, &str, Option<&str>, &str) -> Result<String, String> + Send + Sync;
static CAPTURADOR: OnceLock<Box<Capturador>> = OnceLock::new();

pub fn conectar_capturas(funcion: impl Fn(&Path, &str, &str, Option<&str>, &str) -> Result<String, String> + Send + Sync + 'static) {
    let _ = CAPTURADOR.set(Box::new(funcion));
}

pub fn plan(manifiesto: &crate::mission::ManifiestoMision) -> Option<FasePrevista> {
    serde_json::from_value(manifiesto.datos_proyecto.as_ref()?.get("plan_fase")?.clone()).ok()
}

pub fn recoger(
    repo: &Path, fase: &FasePrevista, proyecto: &str, momento: &str,
    aislamiento: &dyn Aislamiento, cancelado: &AtomicBool,
) -> Value {
    let obtener = || -> Result<Value, String> {
        if fase.ruta_captura.iter().chain(&fase.endpoints).any(|r| !ruta_local(r)) {
            return Err("Corrige la ruta de evidencia en el plan. Usa una ruta local como /api/salud.".into());
        }
        let mut evidencia = json!({});
        let tomar = |origen: Option<&str>| -> Result<Value, String> {
            let mut datos = json!({});
            if let Some(ruta) = &fase.ruta_captura {
                let capturador = CAPTURADOR.get().ok_or("Abre Quimera Escritorio para capturar esta fase.")?;
                datos["captura"] = match capturador(repo, proyecto, ruta, origen, momento) {
                    Ok(id) => json!(id),
                    Err(error) => { datos["aviso"] = json!(error); Value::Null }
                };
            }
            if let Some(origen) = origen {
                if !fase.endpoints.is_empty() {
                    datos["endpoints"] = json!(fase.endpoints.iter().take(12)
                        .map(|ruta| pedir(origen, ruta)).collect::<Vec<_>>());
                }
            }
            Ok(datos)
        };
        if fase.ruta_captura.is_none() && fase.endpoints.is_empty() {
            if fase.area == "backend" {
                evidencia["aviso"] = json!("El plan no declara rutas de lectura para esta fase. Agrega los endpoints a verificar.");
            }
            return Ok(evidencia);
        }
        let script = script_dev(repo);
        if fase.endpoints.is_empty() && repo.join("index.html").is_file() && script.is_none() {
            return tomar(None);
        }
        let Some(script) = script else {
            return Err("No hay vista previa para esta versión. Agrega index.html o un script dev en package.json que escuche en HOST y PORT.".into());
        };
        con_servidor(repo, &script, aislamiento, cancelado, |url| tomar(Some(url)))
    };
    match obtener() {
        Ok(datos) => datos,
        Err(error) => json!({"aviso": crate::secretos::redactar(&error)}),
    }
}

fn script_dev(repo: &Path) -> Option<String> {
    crate::scope_audit::ruta_segura(repo, "package.json").ok()
        .and_then(|p| std::fs::metadata(&p).ok().filter(|m| m.len() <= 128 * 1024).map(|_| p))
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .and_then(|pkg| pkg.pointer("/scripts/dev").and_then(Value::as_str)
            .map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned))
}

fn con_servidor<T>(
    repo: &Path, script: &str, aislamiento: &dyn Aislamiento, cancelado: &AtomicBool, usar: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    if aislamiento.nombre() != "macos-sandbox-exec" {
        return Err("La vista previa automática requiere el aislamiento de puertos de macOS.".into());
    }
    let oyente = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("No se pudo abrir un puerto local: {e}. Revisa los permisos del entorno."))?;
    let direccion = oyente.local_addr().map_err(|e| e.to_string())?;
    drop(oyente);
    let mut args = vec!["--bun".into(), "run".into(), "dev".into()];
    if script.split_whitespace().next() == Some("vite") {
        args.extend(["--host".into(), "127.0.0.1".into(), "--port".into(), direccion.port().to_string(), "--strictPort".into()]);
    }
    let solicitud = SolicitudAislada {
        programa: "bun".into(), args,
        cwd: repo.into(), lectura_rx: vec![repo.into()], escritura_rw: vec![],
        denegadas: vec![], permitir_red: false, modo: ModoAislamiento::VistaLocal(direccion.port()),
        permitir_llavero_agy: false,
        env: vec![("HOST".into(), "127.0.0.1".into()), ("PORT".into(), direccion.port().to_string())],
        timeout_ms: Some(45000), silence_timeout_ms: None,
    };
    let detener = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let proceso = scope.spawn(|| aislamiento.ejecutar_cancelable(&solicitud, &detener));
        let limite = Instant::now() + Duration::from_secs(8);
        let resultado = loop {
            if cancelado.load(Ordering::Relaxed) || proceso.is_finished() || Instant::now() >= limite {
                break Err("El script dev no dejó un servidor disponible. Verifica las dependencias y que el script escuche en 127.0.0.1 con el PORT asignado.".into());
            }
            if TcpStream::connect_timeout(&direccion, Duration::from_millis(80)).is_ok() {
                break usar(&format!("http://{direccion}"));
            }
            std::thread::sleep(Duration::from_millis(80));
        };
        detener.store(true, Ordering::Relaxed);
        let salida = proceso.join().map_err(|_| "Falló el hilo de la vista previa.")?;
        match salida {
            Err(error) if error.contains("TERMINATION_UNCONFIRMED") => return Err(error),
            Ok(salida) if resultado.is_err() && salida.exit_code != 0 => {
                let detalle = crate::runner::diagnostic_text(&salida.stderr, 300);
                return resultado.map_err(|e| format!("{e} El proceso terminó con código {}. {detalle}", salida.exit_code));
            }
            _ => {}
        }
        resultado
    })
}

fn pedir(origen: &str, ruta: &str) -> Value {
    let salida = std::process::Command::new("/usr/bin/curl")
        .args(["-q", "--noproxy", "*", "--globoff", "--max-time", "2", "--max-filesize", "8192",
            "--silent", "--show-error", "--write-out", "\n%{http_code}", &format!("{origen}{ruta}")])
        .output();
    let mut evidencia = json!({"metodo":"GET", "ruta":ruta});
    match salida {
        Ok(salida) if salida.status.success() => {
            let texto = String::from_utf8_lossy(&salida.stdout);
            if let Some((cuerpo, estado)) = texto.rsplit_once('\n') {
                evidencia["estado"] = json!(estado.parse::<u16>().ok());
                evidencia["respuesta"] = json!(crate::secretos::redactar(cuerpo));
            }
        }
        _ => evidencia["aviso"] = json!("No se obtuvo una respuesta de hasta 8 KiB. Revisa el endpoint y el servidor local."),
    }
    evidencia
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ausencia_de_preview_explica_como_corregirla() {
        let fase = FasePrevista { ruta_captura: Some("/".into()), ..Default::default() };
        let raiz = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let evidencia = recoger(&raiz, &fase, "temporal", "antes", &*crate::isolation::aislamiento_nativo(), &AtomicBool::new(false));
        assert!(evidencia["aviso"].as_str().unwrap().contains("index.html"));
    }

    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "requiere Bun, permiso de loopback y sandbox-exec nativo"]
    fn api_temporal_guarda_las_respuestas_antes_y_despues() {
        let raiz = std::env::temp_dir().join(format!("api-fase-{}", uuid::Uuid::new_v4()));
        crate::safe_git::inicializar_repo_desechable(&raiz).unwrap();
        std::fs::write(raiz.join("package.json"), r#"{"scripts":{"dev":"bun server.ts"}}"#).unwrap();
        let fase = FasePrevista { area: "backend".into(), endpoints: vec!["/api/salud".into()], ..Default::default() };
        let aislamiento = crate::isolation::aislamiento_nativo();
        let resultados: Vec<_> = ["inicial", "actualizado"].iter().map(|estado| {
            std::fs::write(raiz.join("server.ts"), format!(
                "Bun.serve({{hostname:Bun.env.HOST,port:Number(Bun.env.PORT),fetch:()=>Response.json({{estado:'{estado}'}})}});"
            )).unwrap();
            recoger(&raiz, &fase, "temporal", "prueba", &*aislamiento, &AtomicBool::new(false))
        }).collect();
        std::fs::remove_dir_all(&raiz).unwrap();
        for (evidencia, estado) in resultados.iter().zip(["inicial", "actualizado"]) {
            assert_eq!(evidencia["endpoints"][0]["estado"], 200, "{evidencia}");
            assert!(evidencia["endpoints"][0]["respuesta"].as_str().unwrap().contains(estado), "{evidencia}");
        }
    }
}
