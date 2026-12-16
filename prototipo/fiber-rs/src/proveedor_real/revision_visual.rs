use super::*;

const INSTRUCCION: &str = "La evidencia visual es un criterio obligatorio de esta fase. Devuelve REPAIR con un hallazgo medium o high y describe el defecto concreto si la captura muestra una interfaz sin estilo, rota o con errores visibles. Si la aplicación requiere inicio de sesión y la captura sin autenticar muestra la pantalla de acceso estilizada, legible y sin errores visibles, marca revision_visual.estado como aprobada y verifica las vistas privadas mediante el diff y las pruebas. Para los estados que la captura no muestra, revisa el diff y las pruebas. Informa en revision_visual un objeto con estado (aprobada o reparar) y motivo (qué observaste en la captura y dónde).";

#[derive(Debug, Deserialize)]
pub(super) struct DictamenVisual {
    estado: String,
    motivo: String,
}

impl DictamenVisual {
    pub(super) fn resultado(&self, archivo: &str) -> Result<Option<RespuestaAuditor>, String> {
        let motivo = sanear_texto(self.motivo.trim(), 600);
        if motivo.is_empty() {
            return Err("El auditor no indicó qué observó en la captura de la fase.".into());
        }
        match self.estado.as_str() {
            "aprobada" => Ok(None),
            "reparar" => Ok(Some(reparar(archivo, motivo))),
            _ => Err("El dictamen visual debe decir aprobada o reparar.".into()),
        }
    }
}

pub(super) fn reparar(archivo: &str, message: String) -> RespuestaAuditor {
    RespuestaAuditor {
        verdict: VeredictoAuditoria::Repair,
        findings: vec![HallazgoAuditor {
            file: archivo.into(),
            message,
            severity: Some("high".into()),
        }],
    }
}

pub(super) struct EvidenciaVisual {
    temporal: PathBuf,
    png: PathBuf,
    movil: Option<PathBuf>,
    rasgos: Value,
}

impl EvidenciaVisual {
    pub(super) fn nueva(captura: crate::evidencia_fase::CapturaAuditoria) -> Result<Self, String> {
        let temporal = std::env::temp_dir()
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join(format!("quimera-auditoria-{}", Uuid::new_v4()));
        crate::datos_locales::crear_directorio(&temporal).map_err(|e| e.to_string())?;
        let evidencia = Self {
            png: temporal.join("captura.png"),
            movil: captura
                .png_movil
                .as_ref()
                .map(|_| temporal.join("captura-movil.png")),
            temporal,
            rasgos: captura.rasgos,
        };
        use std::io::Write;
        for (ruta, bytes) in [(&evidencia.png, &captura.png)]
            .into_iter()
            .chain(evidencia.movil.iter().zip(captura.png_movil.iter()))
        {
            crate::datos_locales::opciones_archivo()
                .create_new(true)
                .write(true)
                .open(ruta)
                .and_then(|mut archivo| archivo.write_all(bytes))
                .map_err(|e| e.to_string())?;
        }
        Ok(evidencia)
    }

    pub(super) fn instrucciones(&self, agente: &str) -> String {
        let modo = match agente {
            "codex" => "Examina las capturas adjuntas.",
            "claude" => "Abre con Read los PNG indicados para el dictamen visual.",
            _ => "Juzga la vista con los rasgos medidos en el momento de la captura y el diff.",
        };
        format!(
            "\n{INSTRUCCION}\n{modo}\nRasgos de la vista capturada (datos): {}",
            sanear_texto(&self.rasgos.to_string(), 15_000)
        )
    }

    pub(super) fn acceso(&self, sol: &mut SolicitudAislada, agente: &str) {
        match agente {
            "codex" | "claude" => {
                sol.lectura_rx
                    .extend(std::iter::once(&self.png).chain(&self.movil).cloned());
                if agente == "codex" {
                    let archivos = std::iter::once(&self.png)
                        .chain(&self.movil)
                        .map(|p| p.to_string_lossy())
                        .collect::<Vec<_>>()
                        .join(",");
                    sol.args.splice(1..1, ["--image".into(), archivos]);
                } else {
                    sol.args.splice(
                        0..0,
                        [
                            "--add-dir".into(),
                            self.temporal.to_string_lossy().into_owned(),
                        ],
                    );
                }
            }
            _ => {}
        }
    }

    pub(super) fn completar_prompt(&self, prompt: &mut String, agente: &str, lectura: bool) {
        if agente == "claude" {
            if !lectura {
                *prompt = prompt.replacen(dictamen::REGLA_SIN_HERRAMIENTAS,
                    "Usa solo Read para abrir la captura indicada. El diff y las pruebas están en el mensaje.", 1);
            }
            for ruta in std::iter::once(&self.png).chain(&self.movil) {
                prompt.push_str(&format!("\nArchivo PNG: {}.", ruta.display()));
            }
        }
        prompt.push_str(&self.instrucciones(agente));
    }
}

impl Drop for EvidenciaVisual {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.temporal);
    }
}

impl ProveedorMisionReal {
    pub(super) fn evidencia_visual(
        &self,
        archivo: &str,
    ) -> Result<Result<Option<EvidenciaVisual>, RespuestaAuditor>, String> {
        let Some(leer) = crate::evidencia_fase::lector_captura().filter(|_| {
            self.plan_fase
                .as_ref()
                .is_some_and(crate::guia_web::fase_visual)
        }) else {
            return Ok(Ok(None));
        };
        let mut evidencia = self.evidencia_fase.lock().map_err(|e| e.to_string())?;
        if lanzador_de_otra_fase(&self.config.worktree, &evidencia["despues"], &self.alcance_actual()) {
            evidencia["despues"]["aviso"] = AVISO_LANZADOR_PENDIENTE.into();
            return Ok(Ok(None));
        }
        let despues = &evidencia["despues"];
        let Some(id) = despues["captura"].as_str() else {
            let detalle = despues["aviso"]
                .as_str()
                .unwrap_or("La vista no produjo una captura.");
            return sin_captura(archivo, detalle).map(|respuesta| Err(respuesta));
        };
        let proyecto = self
            .contexto_modulos
            .as_ref()
            .and_then(|c| c.proyecto_id.as_deref())
            .unwrap_or_default();
        let captura = leer(proyecto, id)?;
        if let Some(defecto) = captura.defecto {
            return Ok(Err(reparar(archivo, defecto)));
        }
        Ok(Ok(Some(EvidenciaVisual::nueva(captura)?)))
    }
}

const AVISO_LANZADOR_PENDIENTE: &str = "La pantalla todavía no se puede capturar: el arranque completo se crea en otra fase. No es un defecto de esta fase; revísala con el diff y las pruebas.";

/// La captura falló porque falta el arranque completo y esta fase no tiene permiso para crearlo:
/// pedir una reparación la dejaría repitiendo el mismo fallo. El cierre del proyecto sí lo exige.
fn lanzador_de_otra_fase(repo: &std::path::Path, despues: &serde_json::Value, alcance: &[String]) -> bool {
    despues["captura"].is_null()
        && despues["aviso"].as_str().is_some_and(|a| a.contains("backend sin comando compatible"))
        && crate::arranque_proyecto::lanzador_pendiente(repo)
            .is_some_and(|archivo| !crate::scope_audit::ruta_autorizada(archivo, alcance))
}

fn sin_captura(archivo: &str, detalle: &str) -> Result<RespuestaAuditor, String> {
    use crate::arranque_proyecto::{fallo_arranque_motor, PREFIJO_ENTORNO, PREFIJO_SISTEMA};
    if fallo_arranque_motor(detalle) || detalle.starts_with(PREFIJO_ENTORNO)
        || detalle.starts_with(PREFIJO_SISTEMA) || detalle.contains("CANCELLED")
        || detalle.contains("TERMINATION_UNCONFIRMED")
    {
        return Err(crate::secretos::redactar(detalle));
    }
    Ok(reparar(archivo, format!("No se pudo comprobar la interfaz. {detalle}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_se_pide_reparar_el_arranque_que_crea_otra_fase() {
        let repo = std::env::temp_dir().join(format!("lanzador-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(repo.join("server")).unwrap();
        fs::write(repo.join("server/server.ts"), "Bun.serve({})").unwrap();
        fs::write(repo.join("package.json"), r#"{"scripts":{"dev":"vite","quimera:dev":"bun --bun arranque.ts"}}"#).unwrap();
        let despues = serde_json::json!({"aviso": "Se detectó un backend sin comando compatible. Declara quimera:dev."});
        let frontend = vec!["frontend/App.tsx".to_string(), "package.json".to_string()];
        let integracion = vec!["arranque.ts".to_string()];
        assert!(lanzador_de_otra_fase(&repo, &despues, &frontend));
        assert!(!lanzador_de_otra_fase(&repo, &despues, &integracion));
        assert!(!lanzador_de_otra_fase(&repo, &serde_json::json!({"aviso": "SyntaxError en App.tsx"}), &frontend));
        fs::write(repo.join("arranque.ts"), "").unwrap();
        assert!(!lanzador_de_otra_fase(&repo, &despues, &frontend));
        fs::remove_dir_all(repo).unwrap();
    }

    #[test]
    fn fallo_del_aislamiento_no_se_envia_al_reparador() {
        for detalle in [
            "ARRANQUE_MOTOR: ARRANQUE_FALLIDO: causa=exit 127; vite instalado",
            "ARRANQUE_FALLIDO: /bin/bash: vite: command not found",
            "ARRANQUE_FALLIDO: causa=exit 127",
            "ARRANQUE_FALLIDO: causa=exit 1; sandbox-exec: sandbox_apply: Operation not permitted",
            "No se pudo preparar el entorno de verificación. Puerto no disponible",
        ] {
            assert!(sin_captura("src/App.svelte", detalle).is_err());
        }
        assert_eq!(sin_captura("src/App.svelte", "ARRANQUE_FALLIDO: causa=exit 1; SyntaxError en App.svelte")
            .unwrap().verdict, VeredictoAuditoria::Repair);
    }

    #[test]
    fn auditor_rechaza_captura_sin_estilo_aunque_el_dictamen_general_apruebe() {
        let dictamen: AuditorJson = serde_json::from_value(serde_json::json!({
            "verdict": "PASS",
            "revision_visual": {"estado":"reparar","motivo":"La captura muestra un formulario sin estilo debajo del encabezado predeterminado."}
        })).unwrap();
        let resultado = dictamen
            .revision_visual
            .unwrap()
            .resultado("frontend/src/App.svelte")
            .unwrap()
            .unwrap();
        assert_eq!(resultado.verdict, VeredictoAuditoria::Repair);
        assert_eq!(resultado.findings[0].severity.as_deref(), Some("high"));
        assert!(
            resultado.findings[0]
                .message
                .contains("formulario sin estilo")
        );
    }
}

#[cfg(test)]
#[test]
fn la_especificacion_entrega_la_guia_a_frontend() {
    let temporal = std::env::temp_dir();
    let entorno =
        std::collections::HashMap::from([("HOME".into(), temporal.to_string_lossy().into_owned())]);
    let config = ConfigAgentes::desde_env(&entorno, temporal).unwrap();
    let mut proveedor = ProveedorMisionReal::nuevo(
        config,
        Arc::from(crate::isolation::aislamiento_nativo()),
        vec![],
        false,
        Arc::new(AtomicBool::new(false)),
    );
    proveedor.plan_fase = Some(crate::planificacion_fases::FasePrevista {
        area: "frontend".into(),
        ..Default::default()
    });
    let prompt = proveedor.especificacion_fase();
    for requisito in [
        "WCAG AA",
        "prefers-reduced-motion",
        "foco visible",
        "escritorio y móvil",
    ] {
        assert!(prompt.contains(requisito));
    }
    proveedor.plan_fase.as_mut().unwrap().area = "backend".into();
    assert!(
        !proveedor
            .especificacion_fase()
            .contains("Guía mínima de diseño web")
    );
}
