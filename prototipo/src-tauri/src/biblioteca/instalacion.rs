//! Descarga fijada a commit y preparación de propuestas de instalación (L3).
//! Carga diferida: no mantiene estado en memoria ni ejecuta red al arrancar.
use super::red::{self, PoliticaRed, RespuestaHttp};
use fiber_rs::biblioteca::{
    cache,
    esquema::{resolver_archivos_elemento, validar_ruta_relativa, ElementoCatalogo},
    instalacion::{
        parsear_commit_github, preparar_propuesta, ruta_relativa_desde_archivo,
        validar_commit_sha, validar_politica_y_seguridad, validar_proyecto_id,
        validar_raiz_datos_quimera, validar_ruta_instalacion, ArchivoDescargado, CommitRemoto,
        MAX_ARCHIVOS_ELEMENTO, MAX_BYTES_ARCHIVO, MAX_BYTES_ELEMENTO,
    },
};
use serde_json::Value;
use std::path::Path;

struct FuenteRemota {
    url_commit: String,
    base_raw: String,
    politica_commit: PoliticaRed,
    politica_raw: PoliticaRed,
    #[cfg(test)]
    local_prueba: bool,
}

impl FuenteRemota {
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

async fn descargar_insumos_propuesta(
    elemento: &ElementoCatalogo,
    fuente: &FuenteRemota,
) -> Result<(CommitRemoto, Vec<ArchivoDescargado>), String> {
    let _ = validar_politica_y_seguridad(elemento.tipo, fiber_rs::biblioteca::seguridad::revision(&elemento).as_ref())?;
    let plan = resolver_archivos_elemento(elemento);
    if plan.is_empty() {
        return Err("BIBLIOTECA_ARCHIVO: el elemento no declara archivos instalables.".into());
    }
    if plan.len() > MAX_ARCHIVOS_ELEMENTO {
        return Err(format!(
            "BIBLIOTECA_LIMITE: Este elemento trae {} archivos; el máximo es {MAX_ARCHIVOS_ELEMENTO}.",
            plan.len()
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
                            "BIBLIOTECA_LIMITE: Los archivos de este elemento superan el máximo de {} MiB en total.",
                            MAX_BYTES_ELEMENTO / (1024 * 1024)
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

    Ok((commit, descargados))
}

pub async fn accion_preparar_instalacion(data: &Path, datos: Value) -> Result<Value, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id_crudo = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_PROYECTO: selecciona un proyecto antes de instalar.")?;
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
        .ok_or("BIBLIOTECA_DATOS: falta el identificador del elemento a instalar.")?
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
        descargar_insumos_propuesta(&elemento, &FuenteRemota::oficial()).await?;

    let ruta_datos = data.to_path_buf();
    let ahora = cache::ahora_unix();
    let propuesta = tauri::async_runtime::spawn_blocking(move || {
        preparar_propuesta(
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
    .map_err(|_| "BIBLIOTECA_FALLO: falló la preparación de la propuesta.".to_string())??;

    serde_json::to_value(propuesta)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar la propuesta de instalación.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fiber_rs::biblioteca::{
        esquema::parsear_catalogo,
        instalacion::{
            aprobar_propuesta, leer_instalado, listar_instalados, quitar_instalado,
            EstadoCambioArchivo, SolicitudAprobacion,
        },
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
    const COMMIT_B: &str = "fedcba9876543210fedcba9876543210fedcba98";

    fn temporal() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("quimera-tauri-l3-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn catalogo_prueba() -> Vec<ElementoCatalogo> {
        let valor = json!({
            "skills": [
                {
                    "name": "Experto Rust",
                    "path": "development/rust-expert",
                    "category": "development",
                    "description": "Guía segura de Rust.",
                    "author": "comunidad",
                    "license": "MIT",
                    "references": ["references/guia.md"],
                    "skillspector": { "score": 94, "severity": "none", "recommendation": "SAFE", "issueCount": 0 }
                },
                {
                    "name": "Skill Bloqueada",
                    "path": "security/peligrosa",
                    "category": "security",
                    "description": "Bloqueada por Skillspector.",
                    "skillspector": { "score": 10, "severity": "critical", "recommendation": "DO_NOT_INSTALL", "issueCount": 5 }
                }
            ],
            "mcps": [
                { "name": "SQL MCP", "path": "db/sql", "category": "db", "description": "Requiere L5." }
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
                let Ok((mut stream, _)) = listener.accept() else { break; };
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
                let texto_estado = match estado {
                    200 => "OK",
                    404 => "Not Found",
                    429 => "Too Many Requests",
                    _ => "Error",
                };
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

    fn fuente_local(puerto: u16) -> FuenteRemota {
        let politica = PoliticaRed {
            hosts_permitidos: &["127.0.0.1"],
            max_redirecciones: 0,
            max_bytes: 512 * 1024,
            plazo: Duration::from_secs(5),
            accept: "application/json",
        };
        FuenteRemota {
            url_commit: format!("http://127.0.0.1:{puerto}/commits/main"),
            base_raw: format!("http://127.0.0.1:{puerto}/raw"),
            politica_commit: politica,
            politica_raw: politica,
            local_prueba: true,
        }
    }

    #[tokio::test]
    async fn descarga_fijada_a_commit_aprueba_actualiza_y_quita() {
        let dir = temporal();
        let elementos = catalogo_prueba();
        let skill = elementos
            .iter()
            .find(|e| e.id == "skills/development/rust-expert")
            .unwrap();

        let commit_v1 = serde_json::to_vec(&json!({
            "sha": COMMIT_A,
            "commit": { "committer": { "date": "2026-11-30T12:00:00Z" } }
        }))
        .unwrap();
        let mut rutas_v1 = HashMap::new();
        rutas_v1.insert("/commits/main".into(), (200, commit_v1));
        rutas_v1.insert(
            format!("/raw/{COMMIT_A}/cli-tool/components/skills/development/rust-expert/SKILL.md"),
            (200, b"# Experto Rust\nVersion 1".to_vec()),
        );
        rutas_v1.insert(
            format!("/raw/{COMMIT_A}/cli-tool/components/skills/development/rust-expert/references/guia.md"),
            (200, b"Guia detallada v1".to_vec()),
        );

        let (puerto1, _, hilo1) = servidor_rutas(rutas_v1, 3);
        let (commit1, archivos1) = descargar_insumos_propuesta(skill, &fuente_local(puerto1))
            .await
            .unwrap();
        hilo1.join().unwrap();
        assert_eq!(commit1.sha, COMMIT_A);
        assert_eq!(archivos1.len(), 2);

        let prop1 = preparar_propuesta(
            &dir,
            "proy-1",
            Some("Demo"),
            skill,
            &commit1,
            &archivos1,
            1_000,
        )
        .unwrap();
        let instalado = aprobar_propuesta(
            &dir,
            &SolicitudAprobacion {
                proyecto_id: "proy-1".into(),
                propuesta_id: prop1.propuesta_id,
                commit_sha: COMMIT_A.into(),
                sha256_total: prop1.sha256_total,
                archivos_revisados: vec!["SKILL.md".into(), "references/guia.md".into()],
                acepto_precaucion: false,
                aprobado: true,
            },
            1_010,
        )
        .unwrap();
        assert_eq!(instalado.commit_sha, COMMIT_A);

        let commit_v2 = serde_json::to_vec(&json!({
            "sha": COMMIT_B,
            "commit": { "committer": { "date": "2026-12-01T10:00:00Z" } }
        }))
        .unwrap();
        let mut rutas_v2 = HashMap::new();
        rutas_v2.insert("/commits/main".into(), (200, commit_v2));
        rutas_v2.insert(
            format!("/raw/{COMMIT_B}/cli-tool/components/skills/development/rust-expert/SKILL.md"),
            (200, b"# Experto Rust\nVersion 2".to_vec()),
        );
        rutas_v2.insert(
            format!("/raw/{COMMIT_B}/cli-tool/components/skills/development/rust-expert/references/guia.md"),
            (200, b"Guia detallada v1".to_vec()),
        );

        let (puerto2, _, hilo2) = servidor_rutas(rutas_v2, 3);
        let (commit2, archivos2) = descargar_insumos_propuesta(skill, &fuente_local(puerto2))
            .await
            .unwrap();
        hilo2.join().unwrap();

        let prop2 = preparar_propuesta(
            &dir,
            "proy-1",
            Some("Demo"),
            skill,
            &commit2,
            &archivos2,
            1_100,
        )
        .unwrap();
        assert!(prop2.es_actualizacion);
        assert!(prop2.hay_cambios);
        assert_eq!(prop2.archivos[0].estado_cambio, EstadoCambioArchivo::Modificado);
        assert_eq!(prop2.archivos[1].estado_cambio, EstadoCambioArchivo::SinCambios);

        let actualizado = aprobar_propuesta(
            &dir,
            &SolicitudAprobacion {
                proyecto_id: "proy-1".into(),
                propuesta_id: prop2.propuesta_id,
                commit_sha: COMMIT_B.into(),
                sha256_total: prop2.sha256_total,
                archivos_revisados: vec!["SKILL.md".into(), "references/guia.md".into()],
                acepto_precaucion: false,
                aprobado: true,
            },
            1_110,
        )
        .unwrap();
        assert_eq!(actualizado.commit_sha, COMMIT_B);
        let local = leer_instalado(&dir, "proy-1", &skill.id).unwrap();
        assert!(local.archivos.iter().all(|a| a.integro));
        assert!(quitar_instalado(&dir, "proy-1", &skill.id, 1_200).unwrap());
        assert_eq!(listar_instalados(&dir, "proy-1", None, None).unwrap().total, 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[tokio::test]
    async fn bloquea_do_not_install_y_mcps_antes_de_tocar_red_y_maneja_limite() {
        let elementos = catalogo_prueba();
        let bloqueada = elementos
            .iter()
            .find(|e| e.id == "skills/security/peligrosa")
            .unwrap();
        let mcp = elementos.iter().find(|e| e.id == "mcps/db/sql").unwrap();
        let skill = elementos
            .iter()
            .find(|e| e.id == "skills/development/rust-expert")
            .unwrap();

        let (puerto, contador, hilo) = servidor_rutas(
            HashMap::from([("/commits/main".into(), (429, b"rate limit".to_vec()))]),
            1,
        );
        let fuente = fuente_local(puerto);

        assert!(descargar_insumos_propuesta(bloqueada, &fuente)
            .await
            .unwrap_err()
            .starts_with("BIBLIOTECA_BLOQUEADO:"));
        assert!(descargar_insumos_propuesta(mcp, &fuente)
            .await
            .unwrap_err()
            .starts_with("BIBLIOTECA_POLITICA:"));
        assert_eq!(contador.load(Ordering::SeqCst), 0);

        assert!(descargar_insumos_propuesta(skill, &fuente)
            .await
            .unwrap_err()
            .starts_with("BIBLIOTECA_LIMITE:"));
        hilo.join().unwrap();
        assert_eq!(contador.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rechaza_257_archivos_antes_de_descargar_con_conteo_claro() {
        let mut skill = catalogo_prueba().into_iter().find(|e| e.id == "skills/development/rust-expert").unwrap();
        skill.references = (0..256).map(|i| format!("rules/regla-{i}.md")).collect();
        // Puerto sin servidor: el límite debe resolverse antes de cualquier solicitud.
        let error = descargar_insumos_propuesta(&skill, &fuente_local(0)).await.unwrap_err();
        assert_eq!(error, "BIBLIOTECA_LIMITE: Este elemento trae 257 archivos; el máximo es 256.");
    }
}
