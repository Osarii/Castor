//! Evidencia generada sobre la copia de la fase y su candidato aislado.
use crate::{isolation::{Aislamiento, ModoAislamiento, SolicitudAislada}, planificacion_fases::{FasePrevista, codificar_ruta_url, ruta_local}};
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

pub struct CapturaAuditoria {
    pub png: Vec<u8>,
    pub png_movil: Option<Vec<u8>>,
    pub rasgos: Value,
    pub defecto: Option<String>,
}

type LectorCaptura = dyn Fn(&str, &str) -> Result<CapturaAuditoria, String> + Send + Sync;
static LECTOR_CAPTURA: OnceLock<Box<LectorCaptura>> = OnceLock::new();

pub fn conectar_lectura_visual(funcion: impl Fn(&str, &str) -> Result<CapturaAuditoria, String> + Send + Sync + 'static) {
    let _ = LECTOR_CAPTURA.set(Box::new(funcion));
}

pub(crate) fn lector_captura() -> Option<&'static LectorCaptura> {
    LECTOR_CAPTURA.get().map(Box::as_ref)
}

pub fn plan(manifiesto: &crate::mission::ManifiestoMision) -> Option<FasePrevista> {
    serde_json::from_value(manifiesto.datos_proyecto.as_ref()?.get("plan_fase")?.clone()).ok()
}

pub fn recoger(
    repo: &Path, fase: &FasePrevista, proyecto: &str, momento: &str,
    aislamiento: &dyn Aislamiento, cancelado: &AtomicBool,
) -> Value {
    recoger_preparada(repo, fase, proyecto, momento, aislamiento, cancelado, false)
}

pub(crate) fn recoger_con_actividad(
    repo: &Path, fase: &FasePrevista, proyecto: &str, momento: &str,
    aislamiento: &dyn Aislamiento, cancelado: &AtomicBool, dependencias_autorizadas: bool,
    registro: Option<&(std::path::PathBuf, String)>,
) -> Value {
    let etapa = registro.filter(|_| fase.ruta_captura.is_some() || fase.area == "frontend" || !fase.endpoints.is_empty())
        .map(|(data, run)| crate::actividad_corrida::EtapaActividad::iniciar(data, run,
            if momento == "antes" { "captura_antes" } else { "captura_despues" }, None));
    let datos = recoger_preparada(repo, fase, proyecto, momento, aislamiento, cancelado, dependencias_autorizadas);
    if let Some(etapa) = etapa {
        let causa = datos["aviso"].as_str().or_else(|| datos["error_contrato_arranque"].as_str());
        etapa.registrar_fin_con_causa("Levantó la app para la captura", causa.is_some(), causa);
    }
    datos
}

pub(crate) fn recoger_preparada(
    repo: &Path, fase: &FasePrevista, proyecto: &str, momento: &str,
    aislamiento: &dyn Aislamiento, cancelado: &AtomicBool, dependencias_autorizadas: bool,
) -> Value {
    let ruta_captura = fase.ruta_captura.as_deref().or_else(|| (fase.area == "frontend").then_some("/"));
    let obtener = || -> Result<Value, String> {
        if ruta_captura.into_iter().chain(fase.endpoints.iter().map(String::as_str)).any(|r| !ruta_local(r)) {
            return Err("Corrige la ruta de evidencia en el plan. Usa una ruta local como /api/salud.".into());
        }
        let mut evidencia = json!({});
        let tomar = |origen: Option<&str>| -> Result<Value, String> {
            let mut datos = json!({});
            if let Some(ruta) = ruta_captura {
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
        if ruta_captura.is_none() && fase.endpoints.is_empty() {
            if fase.area == "backend" {
                evidencia["aviso"] = json!("El plan no declara rutas de lectura para esta fase. Agrega los endpoints a verificar.");
            }
            return Ok(evidencia);
        }
        // Con lanzador propio, el «antes» también necesita el backend: solo con `dev` la app sale rota.
        if (momento == "despues" || crate::arranque_proyecto::tiene_lanzador(repo))
            && ruta_captura.is_some() && CAPTURADOR.get().is_some()
            && crate::arranque_proyecto::requiere_arranque(repo)
        {
            let capturar = |copia: &Path| {
                crate::arranque_proyecto::con_app_preparada(copia, cancelado, 90_000, dependencias_autorizadas, |web, api| {
                    let mut datos = tomar(Some(web))?;
                    if let Some(api) = api.filter(|api| *api != web) {
                        if !fase.endpoints.is_empty() {
                            datos["endpoints"] = json!(fase.endpoints.iter().map(|ruta| pedir(api, ruta)).collect::<Vec<_>>());
                        }
                    }
                    Ok(datos)
                })
            };
            return if dependencias_autorizadas {
                crate::arranque_proyecto::con_copia_fase_preparada(repo, true, capturar)
            } else {
                crate::arranque_proyecto::con_copia_fase(repo, capturar)
            };
        }
        let raiz = crate::arranque_proyecto::raiz_js(repo, ruta_captura.is_some()).unwrap_or_else(|| repo.to_owned());
        let paquete = leer_paquete(&raiz);
        let script = paquete.as_ref().and_then(script_dev);
        if fase.endpoints.is_empty() && script.is_none() {
            if let Some(html) = crate::arranque_proyecto::raiz_estatica(repo) {
                let capturador = CAPTURADOR.get().ok_or("Abre Quimera Escritorio para capturar esta fase.")?;
                if let Some(ruta) = ruta_captura {
                    let prefijo = html.strip_prefix(repo).unwrap_or(Path::new("")).to_string_lossy();
                    let ruta = if prefijo.is_empty() { ruta.to_owned() } else { format!("/{prefijo}{ruta}") };
                    return capturador(repo, proyecto, &ruta, None, momento).map(|id| json!({"captura": id}));
                }
            }
        }
        let Some(script) = script else {
            return Err("No hay vista previa para esta versión. Agrega index.html o un script dev en package.json que escuche en HOST y PORT.".into());
        };
        let modulos = crate::scope_audit::ruta_segura(&raiz, "node_modules").ok();
        if paquete.as_ref().is_some_and(usa_dependencias) && !modulos.as_ref().is_some_and(|ruta| ruta.is_dir()) {
            return Err("Faltan las dependencias del proyecto en esta copia. La evidencia de la vista previa se omitió.".into());
        }
        con_servidor(&raiz, script, aislamiento, cancelado, 45_000, |url| tomar(Some(url)))
    };
    let avisos = crate::arranque_proyecto::comprobar_requisitos(repo);
    let mut datos = match obtener() {
        Ok(datos) => datos,
        Err(error) => json!({"aviso": crate::secretos::redactar(&error)}),
    };
    match avisos {
        Ok(avisos) if !avisos.is_empty() => datos["avisos_arranque"] = json!(avisos),
        Err(error) => datos["error_contrato_arranque"] = json!(crate::secretos::redactar(&error)),
        _ => {}
    }
    datos
}

pub(crate) fn leer_paquete(repo: &Path) -> Option<Value> {
    crate::scope_audit::ruta_segura(repo, "package.json").ok()
        .and_then(|p| std::fs::metadata(&p).ok().filter(|m| m.len() <= 128 * 1024).map(|_| p))
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

pub(crate) fn script_dev(paquete: &Value) -> Option<&str> {
    paquete.pointer("/scripts/dev").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
}

pub(crate) fn usa_dependencias(paquete: &Value) -> bool {
    ["dependencies", "devDependencies", "optionalDependencies"].iter()
        .any(|campo| paquete[*campo].as_object().is_some_and(|deps| !deps.is_empty()))
}

pub(crate) fn con_servidor<T>(
    repo: &Path, script: &str, aislamiento: &dyn Aislamiento, cancelado: &AtomicBool, tiempo_ms: u64,
    usar: impl FnOnce(&str) -> Result<T, String>,
) -> Result<T, String> {
    if aislamiento.nombre() != "macos-sandbox-exec" {
        return Err("La vista previa automática requiere el aislamiento de puertos de macOS.".into());
    }
    let oyente = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("No se pudo abrir un puerto local: {e}. Revisa los permisos del entorno."))?;
    let direccion = oyente.local_addr().map_err(|e| e.to_string())?;
    drop(oyente);
    let vite = crate::arranque_proyecto::es_script_vite(script);
    let args = crate::arranque_proyecto::args_bun_script(repo, repo, "dev", script, vite, direccion.port());
    let caches = if vite { caches_vite(repo) } else { vec![] };
    let solicitud = SolicitudAislada {
        limpiar_descendientes: false,
        programa: "bun".into(), args,
        cwd: repo.into(), lectura_rx: vec![repo.into()], escritura_rw: caches,
        denegadas: vec![], permitir_red: false, modo: ModoAislamiento::VistaLocal(direccion.port()),
        permitir_llavero_agy: false,
        env: vec![("HOST".into(), "127.0.0.1".into()), ("PORT".into(), direccion.port().to_string())],
        timeout_ms: Some(tiempo_ms), silence_timeout_ms: None,
    };
    let detener = AtomicBool::new(false);
    let comando = format!("bun {}", solicitud.args.join(" "));
    std::thread::scope(|scope| {
        let proceso = scope.spawn(|| aislamiento.ejecutar_cancelable(&solicitud, &detener));
        let limite = Instant::now() + Duration::from_secs(8);
        let resultado = loop {
            if cancelado.load(Ordering::Relaxed) {
                break Err("CANCELLED".to_string());
            }
            if proceso.is_finished() || Instant::now() >= limite {
                let causa = if proceso.is_finished() { "sin_puerto" } else { "timeout" };
                break Err(causa.to_string());
            }
            if TcpStream::connect_timeout(&direccion, Duration::from_millis(80)).is_ok() {
                break usar(&format!("http://{direccion}"));
            }
            std::thread::sleep(Duration::from_millis(80));
        };
        let termino = proceso.is_finished();
        detener.store(true, Ordering::Relaxed);
        let salida = proceso.join().map_err(|_| "Falló el hilo de la vista previa.")?;
        match salida {
            Err(error) if error.contains("TERMINATION_UNCONFIRMED") => return Err(error),
            Ok(salida) => return resultado.map_err(|causa| {
                if causa == "CANCELLED" { return causa; }
                let causa = if termino && salida.exit_code != 0 { format!("exit {}", salida.exit_code) } else { causa };
                fallo_de_vista(&comando, &causa, &format!("{}\n{}", salida.stdout, salida.stderr))
            }),
            Err(error) => return resultado.map_err(|causa| fallo_de_vista(&comando, &causa, &error)),
        }
    })
}

/// El mensaje del servidor va primero: es lo que dice qué hay que arreglar y no debe quedar cortado.
fn fallo_de_vista(comando: &str, causa: &str, salida: &str) -> String {
    let lineas = || salida.lines().map(str::trim).filter(|l| !l.is_empty());
    // «error: script "dev" exited» solo repite el código de salida: no explica nada.
    let propia = |l: &&str| !l.starts_with("error: script ");
    let codigo = |l: &str| l.split_once(':').is_some_and(|(c, _)| c.len() > 2 && c.starts_with('E') && c.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'));
    let motivo = lineas().filter(propia).find(|l| l.to_lowercase().starts_with("error:") || codigo(l))
        .or_else(|| lineas().filter(propia).find(|l| l.to_lowercase().contains("error")))
        .or_else(|| lineas().last())
        .unwrap_or("El proceso no mostró ningún mensaje.");
    let motivo: String = crate::secretos::redactar(motivo).chars().take(400).collect();
    format!("ARRANQUE_FALLIDO: El script dev no dejó un servidor disponible. {motivo}\ncomando={comando}; causa={causa}\n{}",
        crate::arranque_proyecto::diagnostico(salida))
}

fn caches_vite(repo: &Path) -> Vec<std::path::PathBuf> {
    // Vite escribe la configuración temporal y los módulos precompilados en estas carpetas.
    ["node_modules/.vite", "node_modules/.vite-temp"].into_iter().filter_map(|ruta| {
        let ruta_segura = crate::scope_audit::ruta_segura(repo, ruta).ok()?;
        crate::safe_git::git_seguro(repo, &["check-ignore", "--", &format!("{ruta}/")]).ok()?;
        let versionados = crate::safe_git::git_seguro(repo, &["ls-files", "--", ruta]).ok()?;
        versionados.is_empty().then_some(ruta_segura)
    }).collect()
}

pub fn pedir(origen: &str, ruta: &str) -> Value {
    let url = format!("{origen}{}", codificar_ruta_url(ruta));
    let salida = std::process::Command::new("/usr/bin/curl")
        .args(["-q", "--noproxy", "*", "--globoff", "--max-time", "2", "--max-filesize", "8192",
            "--silent", "--show-error", "--write-out", "\n%{http_code}", &url])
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
        Ok(salida) => evidencia["aviso"] = json!(crate::runner::diagnostic_text(&String::from_utf8_lossy(&salida.stderr), 500)),
        Err(error) => evidencia["aviso"] = json!(format!("No se pudo consultar el endpoint: {error}")),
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
    fn dependencias_ausentes_omiten_antes_sin_iniciar_dev() {
        let raiz = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        std::fs::create_dir(&raiz).unwrap();
        std::fs::write(raiz.join("package.json"),
            r#"{"scripts":{"dev":"vite frontend"},"devDependencies":{"vite":"7.2.2"}}"#).unwrap();
        let fase = FasePrevista { ruta_captura: Some("/".into()), ..Default::default() };
        let evidencia = recoger(&raiz, &fase, "temporal", "antes",
            &*crate::isolation::aislamiento_nativo(), &AtomicBool::new(false));
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(evidencia["captura"].is_null());
        assert!(evidencia["aviso"].as_str().unwrap().starts_with("Faltan las dependencias"));
    }

    #[test]
    fn el_fallo_de_la_vista_empieza_por_el_mensaje_real() {
        let salida = "failed to load config\nerror when starting dev server:\nError: EPERM: operation not permitted, mkdir 'x'\n    at mkdir";
        let fallo = fallo_de_vista("bun vite.js", "exit 1", salida);
        assert!(fallo.lines().next().unwrap().ends_with("Error: EPERM: operation not permitted, mkdir 'x'"), "{fallo}");
        assert!(fallo.contains("comando=bun vite.js; causa=exit 1"));
        assert!(fallo.contains("    at mkdir") || fallo.contains("at mkdir"));
        assert!(fallo_de_vista("bun x", "timeout", "").contains("no mostró ningún mensaje"));
        let bun = "$ bun server.ts\nEPERM: operation not permitted, mkdir 'x'\nerror: script \"dev\" exited with code 1";
        assert!(fallo_de_vista("bun x", "exit 1", bun).lines().next().unwrap().ends_with("mkdir 'x'"));
    }

    #[test]
    fn vite_solo_puede_escribir_en_sus_caches_ignoradas() {
        let raiz = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        crate::safe_git::inicializar_repo_desechable(&raiz).unwrap();
        assert!(caches_vite(&raiz).is_empty());
        std::fs::write(raiz.join(".gitignore"), "node_modules/.vite/\n").unwrap();
        assert_eq!(caches_vite(&raiz), vec![raiz.join("node_modules/.vite")]);
        std::fs::create_dir_all(raiz.join("node_modules/.vite")).unwrap();
        std::fs::write(raiz.join("node_modules/.vite/versionado"), "").unwrap();
        crate::safe_git::git_seguro(&raiz, &["add", "-f", "--", "node_modules/.vite/versionado"]).unwrap();
        assert!(caches_vite(&raiz).is_empty());
        std::fs::remove_dir_all(raiz).unwrap();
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
