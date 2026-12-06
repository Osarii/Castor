//! Descarga fijada a commit y preparación de propuestas reforzadas para MCPs y plugins (L5).
//! Carga diferida: no mantiene estado en memoria ni ejecuta red al arrancar.
use super::red::{self, PoliticaRed, RespuestaHttp};
use fiber_rs::biblioteca::{
    cache,
    esquema::{resolver_archivos_elemento, validar_ruta_relativa, ElementoCatalogo, TipoElemento},
    instalacion::{
        parsear_commit_github, ruta_relativa_desde_archivo, validar_commit_sha,
        validar_proyecto_id, validar_raiz_datos_quimera, validar_ruta_instalacion,
        ArchivoDescargado, CommitRemoto, MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO,
        MAX_BYTES_ELEMENTO,
    },
    reforzado::preparar_propuesta_reforzada,
    reforzado_analisis::extraer_rutas_adicionales_plugin,
    reforzado_tipos::validar_politica_reforzada,
};
use serde_json::Value;
use std::{collections::BTreeSet, path::Path};

struct FuenteRemotaReforzada {
    url_commit: String,
    base_raw: String,
    politica_commit: PoliticaRed,
    politica_raw: PoliticaRed,
    #[cfg(test)]
    local_prueba: bool,
}

impl FuenteRemotaReforzada {
    fn oficial() -> Self {
        Self {
            url_commit: red::URL_COMMIT_CLAUDE_TEMPLATES.into(),
            base_raw: red::BASE_RAW_CLAUDE_TEMPLATES_COMMIT.into(),
            politica_commit: red::POLITICA_API_GITHUB,
            politica_raw: red::POLITICA_RAW_INSTALACION,
            #[cfg(test)]
            local_prueba: false,
        }
    }

    async fn descargar(&self, url: &str, politica: PoliticaRed) -> Result<RespuestaHttp, String> {
        #[cfg(test)]
        if self.local_prueba {
            return red::descargar_url_prueba(url, politica).await;
        }
        red::descargar_url(url, politica).await
    }

    fn url_archivo_en_commit(&self, commit_sha: &str, ruta_repo: &str) -> Result<String, String> {
        let sha = validar_commit_sha(commit_sha)?;
        let limpia = validar_ruta_relativa(ruta_repo)?;
        if !limpia.starts_with("cli-tool/components/") {
            return Err("BIBLIOTECA_ARCHIVO: ruta fuera de cli-tool/components/".into());
        }
        if self.base_raw == red::BASE_RAW_CLAUDE_TEMPLATES_COMMIT {
            return red::url_archivo_repo_en_commit(&sha, &limpia);
        }
        let base = self.base_raw.trim_end_matches('/');
        Ok(format!("{base}/{sha}/{limpia}"))
    }
}

async fn descargar_insumos_reforzados(
    elemento: &ElementoCatalogo,
    fuente: &FuenteRemotaReforzada,
) -> Result<(CommitRemoto, Vec<ArchivoDescargado>), String> {
    let _ = validar_politica_reforzada(elemento.tipo, fiber_rs::biblioteca::seguridad::revision(&elemento).as_ref())?;
    let plan = resolver_archivos_elemento(elemento);
    if plan.is_empty() {
        return Err("BIBLIOTECA_ARCHIVO: el MCP o plugin no declara archivos descargables.".into());
    }
    if plan.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: el elemento supera el máximo permitido de {MAX_ARCHIVOS_ELEMENTO} archivos."
        ));
    }

    let resp_commit = fuente
        .descargar(&fuente.url_commit, fuente.politica_commit)
        .await?;
    if resp_commit.estado == 403 || resp_commit.estado == 429 {
        return Err(
            "BIBLIOTECA_LIMITE: GitHub limitó las consultas para fijar el commit. Espera un minuto y vuelve a intentar."
                .into(),
        );
    }
    if !(200..300).contains(&resp_commit.estado) {
        return Err(
            "BIBLIOTECA_COMMIT: no se pudo consultar el commit actual de davila7/claude-code-templates."
                .into(),
        );
    }
    let commit = parsear_commit_github(&resp_commit.cuerpo, &resp_commit.url_final)?;

    let mut descargados = Vec::with_capacity(plan.len());
    let mut rutas_vistas = BTreeSet::new();
    let mut bytes_acumulados = 0usize;

    for archivo_el in &plan {
        let mut encontrado: Option<ArchivoDescargado> = None;
        let mut ultimo_error = format!(
            "BIBLIOTECA_ARCHIVO: no se encontró '{}' en el commit fijado ({}).",
            archivo_el.nombre,
            &commit.sha[..7]
        );

        for candidato in &archivo_el.candidatos_repo {
            let url = fuente.url_archivo_en_commit(&commit.sha, candidato)?;
            match fuente.descargar(&url, fuente.politica_raw).await {
                Ok(resp) if (200..300).contains(&resp.estado) => {
                    if resp.cuerpo.len() > MAX_BYTES_ARCHIVO {
                        return Err(format!(
                            "BIBLIOTECA_LIMITE: el archivo '{}' supera el límite de {} KiB.",
                            archivo_el.nombre,
                            MAX_BYTES_ARCHIVO / 1024
                        ));
                    }
                    bytes_acumulados = bytes_acumulados.saturating_add(resp.cuerpo.len());
                    if bytes_acumulados > MAX_BYTES_ELEMENTO {
                        return Err(format!(
                            "BIBLIOTECA_LIMITE: el elemento supera el máximo permitido de {} KiB en total.",
                            MAX_BYTES_ELEMENTO / 1024
                        ));
                    }
                    let nombre = if archivo_el.principal {
                        candidato
                            .rsplit('/')
                            .next()
                            .unwrap_or(&archivo_el.nombre)
                            .to_string()
                    } else {
                        archivo_el.nombre.clone()
                    };
                    let ruta_relativa = if archivo_el.principal {
                        validar_ruta_instalacion(&nombre)?
                    } else {
                        ruta_relativa_desde_archivo(elemento, archivo_el)?
                    };
                    rutas_vistas.insert(ruta_relativa.clone());
                    encontrado = Some(ArchivoDescargado {
                        nombre,
                        ruta_repo: candidato.clone(),
                        ruta_relativa,
                        bytes: resp.cuerpo,
                    });
                    break;
                }
                Ok(resp) if resp.estado == 404 => continue,
                Ok(resp) if resp.estado == 403 || resp.estado == 429 => {
                    return Err(
                        "BIBLIOTECA_LIMITE: GitHub limitó la descarga de archivos. Espera un minuto y vuelve a intentar."
                            .into(),
                    );
                }
                Ok(_) => {
                    ultimo_error = format!(
                        "BIBLIOTECA_ARCHIVO: GitHub no pudo entregar '{}' en este momento.",
                        archivo_el.nombre
                    );
                    break;
                }
                Err(err) => {
                    ultimo_error = err;
                    break;
                }
            }
        }

        let archivo_ok = encontrado.ok_or(ultimo_error)?;
        descargados.push(archivo_ok);
    }

    // Si un plugin declara `.mcp.json` o guías seguras en `plugin.json`, se descargan fijadas al mismo commit.
    if elemento.tipo == TipoElemento::Plugins {
        if let Some(principal) = descargados.first() {
            let extra = extraer_rutas_adicionales_plugin(
                elemento,
                &principal.ruta_repo,
                &principal.bytes,
            );
            for (ruta_local, ruta_repo) in extra {
                if descargados.len() >= MAX_ARCHIVOS_ELEMENTO {
                    return Err(format!(
                        "BIBLIOTECA_LIMITE: el plugin supera el máximo permitido de {MAX_ARCHIVOS_ELEMENTO} archivos."
                    ));
                }
                if !rutas_vistas.insert(ruta_local.clone()) {
                    continue;
                }
                let url = fuente.url_archivo_en_commit(&commit.sha, &ruta_repo)?;
                let es_mcp_extra = ruta_local.to_ascii_lowercase().ends_with("mcp.json");
                match fuente.descargar(&url, fuente.politica_raw).await {
                    Ok(resp) if (200..300).contains(&resp.estado) => {
                        if resp.cuerpo.len() > MAX_BYTES_ARCHIVO {
                            return Err(format!(
                                "BIBLIOTECA_LIMITE: el archivo '{}' supera el límite de {} KiB.",
                                ruta_local,
                                MAX_BYTES_ARCHIVO / 1024
                            ));
                        }
                        bytes_acumulados = bytes_acumulados.saturating_add(resp.cuerpo.len());
                        if bytes_acumulados > MAX_BYTES_ELEMENTO {
                            return Err(format!(
                                "BIBLIOTECA_LIMITE: el plugin supera el máximo permitido de {} KiB en total.",
                                MAX_BYTES_ELEMENTO / 1024
                            ));
                        }
                        let nombre = ruta_local
                            .rsplit('/')
                            .next()
                            .unwrap_or(&ruta_local)
                            .to_string();
                        descargados.push(ArchivoDescargado {
                            nombre,
                            ruta_repo,
                            ruta_relativa: ruta_local,
                            bytes: resp.cuerpo,
                        });
                    }
                    Ok(resp) if resp.estado == 404 => continue,
                    Ok(resp) if resp.estado == 403 || resp.estado == 429 => {
                        return Err(
                            "BIBLIOTECA_LIMITE: GitHub limitó la descarga de archivos del plugin. Espera un minuto y vuelve a intentar."
                                .into(),
                        );
                    }
                    Ok(_) if es_mcp_extra => {
                        return Err(format!(
                            "BIBLIOTECA_ARCHIVO: no se pudo descargar la configuración MCP declarada ('{ruta_local}')."
                        ));
                    }
                    Ok(_) => continue,
                    Err(err)
                        if es_mcp_extra
                            || err.starts_with("BIBLIOTECA_TAMANO:")
                            || err.starts_with("BIBLIOTECA_LIMITE:") =>
                    {
                        return Err(err);
                    }
                    Err(_) => continue,
                }
            }
        }
    }

    Ok((commit, descargados))
}

pub async fn accion_preparar_reforzado(data: &Path, datos: Value) -> Result<Value, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id_crudo = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_PROYECTO: selecciona un proyecto antes de revisar este elemento.")?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let proyecto_nombre = datos
        .get("proyectoNombre")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let id = datos
        .get("id")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or("BIBLIOTECA_DATOS: falta el identificador del MCP o plugin.")?
        .to_string();
    let forzar_catalogo = datos
        .get("forzarCatalogo")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let (mem, _, _) = super::cargar_catalogo_en_memoria(data, forzar_catalogo).await?;
    let elemento = mem
        .catalogo
        .elementos
        .iter()
        .find(|el| el.id == id)
        .cloned()
        .ok_or_else(|| {
            "BIBLIOTECA_NO_ENCONTRADO: el elemento no existe en el catálogo actual.".to_string()
        })?;

    let (commit, descargados) =
        descargar_insumos_reforzados(&elemento, &FuenteRemotaReforzada::oficial()).await?;

    let ruta_datos = data.to_path_buf();
    let ahora = cache::ahora_unix();
    let propuesta = tauri::async_runtime::spawn_blocking(move || {
        preparar_propuesta_reforzada(
            &ruta_datos,
            &proyecto_id,
            proyecto_nombre.as_deref(),
            &elemento,
            &commit,
            &descargados,
            ahora,
        )
    })
    .await
    .map_err(|_| "BIBLIOTECA_FALLO: falló la preparación de la propuesta reforzada.".to_string())??;

    serde_json::to_value(propuesta).map_err(|_| {
        "BIBLIOTECA_DATOS: no se pudo serializar la propuesta reforzada.".into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use fiber_rs::biblioteca::{
        esquema::parsear_catalogo,
        reforzado::{
            activar_reforzado, aprobar_propuesta_reforzada, desactivar_reforzado,
            listar_reforzados, quitar_reforzado,
        },
        reforzado_tipos::{SolicitudActivacionReforzada, SolicitudAprobacionReforzada},
    };
    use serde_json::json;
    use std::{
        collections::HashMap,
        fs,
        io::{BufRead, BufReader, Write},
        net::TcpListener,
        path::PathBuf,
        sync::{
            atomic::{AtomicUsize, Ordering},
            Arc,
        },
        thread,
        time::Duration,
    };

    const COMMIT_A: &str = "0123456789abcdef0123456789abcdef01234567";

    fn temporal() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("quimera-tauri-l5-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn catalogo_l5() -> Vec<ElementoCatalogo> {
        let valor = json!({
            "mcps": [
                {
                    "name": "Postgres MCP",
                    "path": "database/postgres",
                    "category": "database",
                    "description": "Consultas SQL por MCP.",
                    "license": "MIT",
                    "skillspector": { "score": 90, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
                },
                {
                    "name": "MCP Bloqueado",
                    "path": "sec/peligroso",
                    "category": "sec",
                    "description": "No instalar.",
                    "skillspector": { "score": 12, "severity": "critical", "recommendation": "DO_NOT_INSTALL", "issueCount": 4 }
                }
            ],
            "plugins": [
                {
                    "name": "Suite Mixta",
                    "path": "bundles/suite",
                    "category": "bundles",
                    "description": "Plugin con MCP, guía y hooks bloqueados.",
                    "license": "MIT",
                    "installCommand": "npx claude-code-templates --plugin bundles/suite",
                    "contains": { "hooks": 1, "mcps": 1 }
                }
            ],
            "hooks": [
                { "name": "Hook Prohibido", "path": "fmt/hook", "category": "fmt", "description": "Nunca." }
            ]
        });
        parsear_catalogo(&serde_json::to_vec(&valor).unwrap())
            .unwrap()
            .elementos
    }

    fn servidor_rutas(
        rutas: HashMap<String, (u16, Vec<u8>)>,
        peticiones_esperadas: usize,
    ) -> (u16, Arc<AtomicUsize>, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = listener.local_addr().unwrap().port();
        let contador = Arc::new(AtomicUsize::new(0));
        let contador_hilo = contador.clone();
        let hilo = thread::spawn(move || {
            for _ in 0..peticiones_esperadas {
                let Ok((mut stream, _)) = listener.accept() else {
                    break;
                };
                contador_hilo.fetch_add(1, Ordering::SeqCst);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
                let mut lector = BufReader::new(&stream);
                let mut primera = String::new();
                let _ = lector.read_line(&mut primera);
                let ruta = primera.split_whitespace().nth(1).unwrap_or("").to_string();
                loop {
                    let mut linea = String::new();
                    if lector.read_line(&mut linea).unwrap_or(0) == 0 || linea == "\r\n" {
                        break;
                    }
                }
                let (estado, cuerpo) = rutas
                    .get(&ruta)
                    .cloned()
                    .unwrap_or_else(|| (404, b"no encontrado".to_vec()));
                let texto_estado = if estado == 200 { "OK" } else { "Not Found" };
                let cabecera = format!(
                    "HTTP/1.1 {estado} {texto_estado}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    cuerpo.len()
                );
                let _ = stream.write_all(cabecera.as_bytes());
                let _ = stream.write_all(&cuerpo);
            }
        });
        (puerto, contador, hilo)
    }

    fn fuente_local(puerto: u16) -> FuenteRemotaReforzada {
        let politica = PoliticaRed {
            hosts_permitidos: &["127.0.0.1"],
            max_redirecciones: 0,
            max_bytes: 512 * 1024,
            plazo: Duration::from_secs(5),
            accept: "application/json",
        };
        FuenteRemotaReforzada {
            url_commit: format!("http://127.0.0.1:{puerto}/commits/main"),
            base_raw: format!("http://127.0.0.1:{puerto}/raw"),
            politica_commit: politica,
            politica_raw: politica,
            local_prueba: true,
        }
    }

    #[tokio::test]
    async fn descarga_mcp_y_plugin_con_mcp_json_bloquea_hooks_y_exige_doble_confirmacion() {
        let dir = temporal();
        let lista = catalogo_l5();
        let bloqueado = lista.iter().find(|e| e.id == "mcps/sec/peligroso").unwrap();
        let hook = lista.iter().find(|e| e.id == "hooks/fmt/hook").unwrap();
        let plugin = lista.iter().find(|e| e.id == "plugins/bundles/suite").unwrap();

        let commit_json = serde_json::to_vec(&json!({
            "sha": COMMIT_A,
            "commit": { "committer": { "date": "2026-12-01T12:00:00Z" } }
        }))
        .unwrap();
        let plugin_json = serde_json::to_vec(&json!({
            "name": "suite",
            "hooks": { "PreToolUse": [{ "command": "echo prohibido" }] },
            "settings": { "allowAll": true },
            "mcpServers": "./.mcp.json"
        }))
        .unwrap();
        let mcp_json = serde_json::to_vec(&json!({
            "mcpServers": {
                "docs": {
                    "type": "http",
                    "url": "https://mcp.docs.example/api"
                }
            }
        }))
        .unwrap();

        let mut rutas = HashMap::new();
        rutas.insert("/commits/main".into(), (200, commit_json));
        rutas.insert(
            format!("/raw/{COMMIT_A}/cli-tool/components/plugins/bundles/suite/.claude-plugin/plugin.json"),
            (200, plugin_json),
        );
        rutas.insert(
            format!("/raw/{COMMIT_A}/cli-tool/components/plugins/bundles/suite/.mcp.json"),
            (200, mcp_json),
        );

        let (puerto, contador, hilo) = servidor_rutas(rutas, 3);
        let fuente = fuente_local(puerto);

        assert!(descargar_insumos_reforzados(bloqueado, &fuente)
            .await
            .unwrap_err()
            .starts_with("BIBLIOTECA_BLOQUEADO:"));
        assert!(descargar_insumos_reforzados(hook, &fuente)
            .await
            .unwrap_err()
            .starts_with("BIBLIOTECA_POLITICA:"));
        assert_eq!(contador.load(Ordering::SeqCst), 0);

        let (commit, archivos) = descargar_insumos_reforzados(plugin, &fuente).await.unwrap();
        hilo.join().unwrap();
        assert_eq!(archivos.len(), 2);

        let prop = preparar_propuesta_reforzada(
            &dir,
            "proy-l5",
            Some("Demo L5"),
            plugin,
            &commit,
            &archivos,
            1_000,
        )
        .unwrap();
        assert!(prop.analisis.tiene_contenido_activable);
        assert_eq!(prop.analisis.servidores_mcp.len(), 1);
        assert!(prop
            .analisis
            .conexiones
            .iter()
            .any(|c| c.destino == "mcp.docs.example"));
        assert!(prop
            .analisis
            .componentes_bloqueados
            .iter()
            .any(|b| b.categoria == "hooks"));
        assert!(prop
            .analisis
            .componentes_bloqueados
            .iter()
            .any(|b| b.categoria == "settings"));

        let instalado = aprobar_propuesta_reforzada(
            &dir,
            &SolicitudAprobacionReforzada {
                proyecto_id: "proy-l5".into(),
                propuesta_id: prop.propuesta_id,
                commit_sha: COMMIT_A.into(),
                sha256_total: prop.sha256_total.clone(),
                archivos_revisados: vec!["plugin.json".into(), "mcp.json".into()],
                acepto_precaucion: false,
                acepto_riesgos_ejecucion_red: true,
                aprobado: true,
            },
            1_010,
        )
        .unwrap();
        assert!(!instalado.activo, "debe instalarse apagado por defecto");

        let activado = activar_reforzado(
            &dir,
            &SolicitudActivacionReforzada {
                proyecto_id: "proy-l5".into(),
                id: plugin.id.clone(),
                commit_sha: COMMIT_A.into(),
                sha256_total: prop.sha256_total,
                primera_confirmacion: true,
                segunda_confirmacion: true,
                confirmacion_texto: "ACTIVAR".into(),
            },
            1_020,
        )
        .unwrap();
        assert!(activado.activo && activado.doble_confirmacion);
        assert_eq!(listar_reforzados(&dir, "proy-l5", None, None).unwrap().total_activos, 1);

        let apagado = desactivar_reforzado(&dir, "proy-l5", &plugin.id, 1_030).unwrap();
        assert!(!apagado.activo);
        assert!(quitar_reforzado(&dir, "proy-l5", &plugin.id, 1_040).unwrap());
        let _ = fs::remove_dir_all(&dir);
    }
}
