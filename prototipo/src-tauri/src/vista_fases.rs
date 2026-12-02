use fiber_rs::{
    actividad_corrida,
    agents::{ConfigAgentes, RolAgente, construir_solicitud_rol},
    isolation::aislamiento_nativo,
    safe_git::head_sha,
};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::atomic::AtomicBool,
};
use tauri::Manager;

#[tauri::command]
pub async fn detectar_contexto_proyecto(
    repo: String,
) -> Result<fiber_rs::contexto_proyecto::ContextoProyecto, String> {
    tauri::async_runtime::spawn_blocking(move || {
        fiber_rs::contexto_proyecto::detectar_contexto(&PathBuf::from(repo))
    })
        .await
        .map_err(|e| format!("Fallo interno al detectar el contexto del proyecto: {e}"))?
}

#[tauri::command]
pub async fn git_head(repo: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || head_sha(&PathBuf::from(repo)))
        .await
        .map_err(|e| format!("Fallo interno al leer HEAD: {e}"))?
        .map_err(|e| format!("No se pudo obtener HEAD: {e}"))
}

#[tauri::command]
pub async fn actividad_corrida(
    app: tauri::AppHandle,
    mision: String,
    desde: usize,
    objetivo_id: Option<String>,
    tarea_id: Option<String>,
) -> Result<fiber_rs::actividad_corrida::ActividadCorrida, String> {
    let data = directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let patrones = match (objetivo_id, tarea_id) {
            (Some(objetivo_id), Some(tarea_id)) => {
                let objetivo = fiber_rs::objetivos_store::JsonObjetivosStore::obtener_solo_lectura(&data, &objetivo_id)?;
                let tarea = objetivo
                    .tareas
                    .iter()
                    .find(|t| t.entrada.id == tarea_id)
                    .ok_or_else(|| format!("Tarea con id '{tarea_id}' no encontrada"))?;
                let variante = tarea
                    .entrada
                    .variantes
                    .get(tarea.variante)
                    .ok_or_else(|| "La variante actual de la tarea no existe".to_string())?;
                let manifiesto: fiber_rs::mission::ManifiestoMision =
                    serde_json::from_value(variante.manifiesto.clone())
                        .map_err(|e| format!("Manifiesto de la variante actual inválido: {e}"))?;
                let mut patrones = manifiesto.authorized_files;
                for asignacion in manifiesto.assignments {
                    patrones.extend(asignacion.write_scope);
                }
                patrones.sort();
                patrones.dedup();
                patrones
            }
            _ => vec![],
        };
        actividad_corrida::leer_con_alcance(&data, &mision, desde, &patrones)
    })
    .await
    .map_err(|e| format!("Fallo interno al leer actividad: {e}"))?
}

#[tauri::command]
pub async fn planificar_fases(
    app: tauri::AppHandle,
    prompt: String,
    repo: String,
    agente: String,
    cuenta: Option<String>,
    confirmado: Option<bool>,
) -> Result<Vec<fiber_rs::planificacion_fases::FasePrevista>, String> {
    crate::coordinador::validar_confirmacion(cuenta.as_deref(), confirmado)?;
    proveedor_planificador(&agente)?;
    let data = directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        planificar_fases_bloqueante(prompt, repo, &data, &agente, cuenta.as_deref().ok_or("Elige una cuenta para planificar.")?)
    })
        .await
        .map_err(|e| format!("Fallo interno del hilo de planificación: {e}"))?
}

#[tauri::command]
pub async fn fases_previstas_guardadas(
    app: tauri::AppHandle,
    prompt: String,
    repo: String,
) -> Result<Option<Vec<fiber_rs::planificacion_fases::FasePrevista>>, String> {
    let data = directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || leer_cache(&data, &prompt, &repo))
        .await
        .map_err(|e| format!("Fallo interno al leer la caché de fases: {e}"))?
}

#[tauri::command]
pub async fn crear_objetivo_por_fases(
    app: tauri::AppHandle,
    prompt: String,
    repo: String,
    plantilla: serde_json::Value,
    max_fases_por_corrida: Option<u32>,
    concurrencia_maxima_fases: Option<u8>,
    repartir_cuentas: Option<bool>,
    cuentas_fases: Option<std::collections::BTreeMap<String, String>>,
    cuentas_reparto: Option<fiber_rs::reparto_cuentas::CuentasDisponibles>,
) -> Result<serde_json::Value, String> {
    let data = directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut fases = leer_cache(&data, &prompt, &repo)?
            .ok_or("No hay fases previstas guardadas para este prompt, repositorio y HEAD")?;
        let permisos_confirmados = plantilla.get("permisos_confirmados") == Some(&serde_json::Value::Bool(true));
        let mut entrada: fiber_rs::objetivos::NuevoObjetivo = serde_json::from_value(plantilla)
            .map_err(|e| format!("Plantilla de objetivo inválida: {e}"))?;
        if let Some(max) = max_fases_por_corrida {
            if max == 0 { return Err("El máximo de fases por corrida debe ser mayor que cero".into()); }
            entrada.politica.max_fases_por_corrida = Some(max);
        }
        if let Some(max) = concurrencia_maxima_fases {
            if !(1..=4).contains(&max) { return Err("La concurrencia máxima de fases debe ser un entero entre 1 y 4".into()); }
            entrada.politica.concurrencia_maxima_fases = max;
        }
        if let Some(repartir) = repartir_cuentas {
            entrada.politica.repartir_cuentas = repartir;
        }
        for fase in &mut fases {
            if let Some(id) = cuentas_fases.as_ref().and_then(|m| m.get(&fase.id)).filter(|c| !c.is_empty()) {
                fase.cuenta = Some(id.clone());
            }
        }
        let mut objetivo = fiber_rs::objetivo_fases::crear_por_fases(entrada, &fases)?;
        if let Some(disponibles) = &cuentas_reparto {
            fiber_rs::reparto_cuentas::repartir(&mut objetivo, disponibles)?;
        }
        let ejecutor = std::sync::Arc::new(
            crate::objetivos::despacho::EjecutorPorManifiesto::nuevo(data.clone()),
        );
        let mut datos = serde_json::to_value(objetivo).map_err(|e| e.to_string())?;
        datos["permisos_confirmados"] = serde_json::Value::Bool(permisos_confirmados);
        crate::objetivos::esperar_recuperacion();
        let _turno = crate::objetivos::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        crate::objetivos::comando_con_reintento(
            &data,
            ejecutor,
            "crear",
            datos,
        )
    })
    .await
    .map_err(|e| format!("Fallo interno al crear objetivo por fases: {e}"))?
}

fn clave_cache(prompt: &str, repo: &str, head: &str) -> String {
    use sha2::{Digest, Sha256};
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&(prompt, repo, head)).expect("tupla serializable"))
    )
}
fn ruta_cache(data: &std::path::Path, key: &str) -> PathBuf {
    data.join("fases-previstas").join(format!("{key}.json"))
}
fn leer_cache_clave(
    data: &std::path::Path,
    key: &str,
) -> Result<Option<Vec<fiber_rs::planificacion_fases::FasePrevista>>, String> {
    let path = ruta_cache(data, key);
    match std::fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
fn leer_cache(
    data: &std::path::Path,
    prompt: &str,
    repo: &str,
) -> Result<Option<Vec<fiber_rs::planificacion_fases::FasePrevista>>, String> {
    let head = head_sha(&PathBuf::from(repo))
        .map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    leer_cache_clave(data, &clave_cache(prompt, repo, &head))
}
fn escribir_cache(
    data: &std::path::Path,
    prompt: &str,
    repo: &str,
    head: &str,
    fases: &[fiber_rs::planificacion_fases::FasePrevista],
) -> Result<(), String> {
    let path = ruta_cache(data, &clave_cache(prompt, repo, head));
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    std::fs::write(path, serde_json::to_vec(fases).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}


/// Instrucciones que recibe el agente que descompone una solicitud en fases.
/// Cada fase debe poder verificarse sola: el auditor exige pruebas dentro del alcance autorizado de la fase.
fn instrucciones_planificacion(prompt: &str) -> String {
    format!(
        "Descompón esta solicitud en 2 a 6 fases. Devuelve SOLO JSON como array; cada objeto tendrá id, titulo, area (backend/frontend/pruebas/docs/datos/otro), detalle (2-4 frases que expliquen qué hará y cómo se verifica), archivos (rutas previstas relativas, explícitas, sin comodines). Cada fase de código debe poder verificarse por sí sola: incluye en sus archivos las pruebas que la cubren (por ejemplo tests/...) junto al código que cambia, y valida en el detalle los casos límite; no dejes las pruebas de una fase para otra posterior. Reserva la fase de area pruebas solo para pruebas de integración o de varios módulos que ya existen. Incluye depende_de como lista de ids solo cuando existan fases realmente independientes que puedan avanzar en paralelo; omítelo en las fases que sigan una secuencia, para conservar la dependencia de la fase anterior. Solicitud: {prompt}"
    )
}
fn proveedor_planificador(agente: &str) -> Result<(fiber_rs::cuentas_agente::Proveedor, &'static str), String> {
    use fiber_rs::cuentas_agente::Proveedor;
    match agente {
        "codex" => Ok((Proveedor::Codex, "CASTOR_CUENTA_CODEX")),
        "claude" => Ok((Proveedor::Claude, "CASTOR_CUENTA_CLAUDE")),
        "agy" => Ok((Proveedor::Agy, "CASTOR_CUENTA_AGY")),
        _ => Err("Proveedor de planificación inválido".into()),
    }
}

fn planificar_fases_bloqueante(
    prompt: String,
    repo: String,
    data: &std::path::Path,
    agente: &str,
    cuenta: &str,
) -> Result<Vec<fiber_rs::planificacion_fases::FasePrevista>, String> {
    let (proveedor, clave) = proveedor_planificador(agente)?;
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).ok_or("Sin carpeta de usuario")?;
    fiber_rs::cuentas_agente::AlmacenCuentas::para(data, &PathBuf::from(home), proveedor).ruta(cuenta)?;
    let repo = PathBuf::from(repo);
    let head = head_sha(&repo).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    let repo_str = repo.to_string_lossy().into_owned();
    if let Some(fases) = leer_cache_clave(data, &clave_cache(&prompt, &repo_str, &head))? {
        return Ok(fases);
    }
    let mut env: HashMap<String, String> = std::env::vars().collect();
    env.insert(clave.into(), cuenta.into());
    env.insert("ORCHESTOR_DATA_DIR".into(), data.to_string_lossy().into_owned());
    let mut cfg = ConfigAgentes::desde_env(&env, repo.clone())?;
    cfg.permitir_llavero_claude |= crate::config_agentes::permitir_llavero_claude(data)?;
    let instrucciones = instrucciones_planificacion(&prompt);
    let aislamiento = aislamiento_nativo();
    let cancelado = AtomicBool::new(false);
    for intento in 0..2 {
        let solicitud = construir_solicitud_rol(&cfg, agente, RolAgente::Revision, &instrucciones)?;
        let inicio = std::time::Instant::now();
        let salida = aislamiento
            .ejecutar_cancelable(&solicitud, &cancelado)
            .map_err(|e| format!("No se pudo invocar al agente {agente}: {e}"))?;
        {
            let recibo = fiber_rs::evidence::ReciboInvocacion {
                agent: agente.into(), role: "planificador".into(), executable: solicitud.programa.clone(),
                exit_code: salida.exit_code, termination: "CONFIRMED".into(),
                start_ms: Some(0), end_ms: Some(inicio.elapsed().as_millis() as u64),
                uso: fiber_rs::provider_usage::parsear_uso_proveedor(agente, &salida.stdout),
                modelo: fiber_rs::provider_usage::modelo_reportado(agente, &salida.stdout),
                fecha_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64),
            };
            if let Err(e) = crate::consumo::guardar_planificador(data, &repo, &recibo) {
                eprintln!("No se pudo guardar consumo de planificación: {e}");
            }
        }
        if salida.exit_code != 0 {
            if agente == "claude" && fiber_rs::proveedor_real::es_error_auth_claude(&format!("{}\n{}", salida.stdout, salida.stderr)) {
                return Err(format!("CLAUDE_AUTH_FAILED: {}", fiber_rs::proveedor_real::ERROR_AUTH_CLAUDE));
            }
            return Err(format!(
                "El agente {agente} terminó con código {}",
                salida.exit_code
            ));
        }
        let texto = extraer_texto(agente, &salida.stdout);
        match fiber_rs::planificacion_fases::validar_fases(&texto) {
            Ok(f) => {
                escribir_cache(data, &prompt, &repo_str, &head, &f)?;
                return Ok(f);
            }
            Err(e) => {
                if intento == 1 {
                    return Err(format!(
                        "El agente devolvió fases inválidas tras un reintento: {e}"
                    ));
                }
            }
        }
    }
    Err("No se pudo validar el plan de fases".into())
}

fn extraer_texto(agente: &str, stdout: &str) -> String {
    if agente == "claude" {
        return fiber_rs::runner::claude_final_text(stdout);
    }
    stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| {
            v.pointer("/item/text")
                .or_else(|| v.pointer("/msg/message"))
                .or_else(|| v.get("text"))
                .or_else(|| v.pointer("/result/response"))
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .next_back()
        .unwrap_or_else(|| stdout.to_owned())
}

pub(crate) fn directorio_datos(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    Ok(std::env::var_os("ORCHESTOR_DATA_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(
            app.path()
                .app_data_dir()
                .map_err(|e| e.to_string())?
                .join("fiber"),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planificador_rechaza_proveedor_y_cuentas_antes_de_acceder_al_repo() {
        assert!(proveedor_planificador("automatico").is_err());
        for agente in ["codex", "claude", "agy"] {
            assert!(proveedor_planificador(agente).is_ok());
            let error = planificar_fases_bloqueante(
                "pedido".into(), "/repo-inexistente".into(),
                std::path::Path::new("/almacen-inexistente"), agente, "../otra",
            ).unwrap_err();
            assert!(error.contains("ID de cuenta inválido"), "{error}");
            let error = planificar_fases_bloqueante(
                "pedido".into(), "/repo-inexistente".into(),
                std::path::Path::new("/almacen-inexistente"), agente, "inexistente",
            ).unwrap_err();
            assert!(error.contains("Cuenta no encontrada"), "{error}");
        }
    }

    #[test]
    fn clave_cache_depende_de_prompt_repo_y_head() {
        let base = clave_cache("pedido", "/repo", "head1");
        assert_eq!(base, clave_cache("pedido", "/repo", "head1"));
        assert_ne!(base, clave_cache("otro", "/repo", "head1"));
        assert_ne!(base, clave_cache("pedido", "/otro", "head1"));
        assert_ne!(base, clave_cache("pedido", "/repo", "head2"));
    }

    #[test]
    fn cache_json_se_escribe_y_se_lee_desde_directorio_temporal() {
        let data = std::env::temp_dir().join(format!("fases-cache-{}", uuid::Uuid::new_v4()));
        let fases: Vec<fiber_rs::planificacion_fases::FasePrevista> = serde_json::from_str(r#"[{"id":"a","titulo":"A","area":"backend","detalle":"detalle","archivos":["src/a.rs"]}]"#).unwrap();
        escribir_cache(&data, "pedido", "/repo", "head", &fases).unwrap();
        assert_eq!(
            leer_cache_clave(&data, &clave_cache("pedido", "/repo", "head")).unwrap(),
            Some(fases)
        );
        assert_eq!(
            leer_cache_clave(&data, &clave_cache("otro", "/repo", "head")).unwrap(),
            None
        );
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn cache_antigua_sin_depende_de_se_sigue_leyendo() {
        let fases: Vec<fiber_rs::planificacion_fases::FasePrevista> = serde_json::from_str(r#"[{"id":"a","titulo":"A","area":"backend","detalle":"detalle","archivos":["src/a.rs"]}]"#).unwrap();
        assert_eq!(fases[0].depende_de, None);
    }

    #[test]
    fn preparacion_del_chat_no_invoca_planificador_en_segundo_plano() {
        let chat = include_str!("chat.rs");
        assert!(!chat.contains("preparar_en_segundo_plano"));
        assert!(!chat.contains("planificar_fases"));
        for confirmado in [None, Some(false)] {
            assert!(crate::coordinador::validar_confirmacion(Some("predeterminada"), confirmado).is_err());
        }
    }
}

#[cfg(test)]
mod pruebas_instrucciones {
    use super::instrucciones_planificacion;

    #[test]
    fn el_plan_pide_pruebas_dentro_de_cada_fase_de_codigo() {
        let t = instrucciones_planificacion("añadir repetir");
        assert!(t.contains("incluye en sus archivos las pruebas"));
        assert!(t.contains("no dejes las pruebas de una fase para otra posterior"));
        assert!(t.ends_with("Solicitud: añadir repetir"));
    }
}
