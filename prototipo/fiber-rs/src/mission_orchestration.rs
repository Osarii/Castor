//! Orquestación completa de misiones S0 (port de `server/mission-orchestration.mjs`):
//! Supervisor → Implementadores → Auditoría de alcance + Pruebas → Auditor independiente → Reparaciones.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::mission::{
    invocation_budget, validar_manifiesto, AsignacionMision, ManifiestoMision, VeredictoAuditoria,
    MAX_REPAIRS,
};
use crate::scope_audit::{auditar_alcance, coincide_alcance};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanSupervisor {
    /// Instrucciones por ID de asignación (un agente puede tener varias).
    pub instrucciones_por_agente: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalidaImplementador {
    pub archivos_modificados: Vec<String>,
    pub exit_code: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResultadoPruebasAisladas {
    pub ok: bool,
    pub passed: u32,
    pub failed: u32,
    pub output: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HallazgoAuditor {
    pub file: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespuestaAuditor {
    pub verdict: VeredictoAuditoria,
    pub findings: Vec<HallazgoAuditor>,
}

fn resumir_hallazgos(findings: &[HallazgoAuditor]) -> String {
    if findings.is_empty() {
        return "El auditor no proporcionó hallazgos.".into();
    }
    findings.iter().take(3).map(|h| format!("[{}] {}: {}",
        h.severity.as_deref().unwrap_or("unknown"),
        h.file.chars().take(100).collect::<String>(),
        h.message.chars().take(150).collect::<String>()
    )).collect::<Vec<_>>().join("; ").chars().take(800).collect()
}

fn bloqueo_de_lotes(auditoria: &RespuestaAuditor) -> Option<(&'static str, String)> {
    ["AUDIT_INCOMPLETE", "AUDIT_DIFF_TRUNCADO", "AUDIT_BUDGET_EXHAUSTED"].into_iter().find_map(|codigo| {
        auditoria.findings.iter().find(|h| h.message.strip_prefix(codigo).is_some_and(|r| r.starts_with(':')))
            .map(|h| (codigo, h.message.clone()))
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResultadoMisionS0 {
    pub status: String, // "VERIFIED" | "BLOCKED" | "FAILED"
    pub reason: String,
    pub cycles: u32,
    pub provider_invocations: u32,
    pub changed_files: Vec<String>,
    pub audit_verdict: Option<VeredictoAuditoria>,
    pub error: Option<String>,
    pub test_output: Option<String>,
}

/// Contrato inyectable para los proveedores de la misión (agentes reales o dobles en pruebas).
pub trait ProveedorMision {
    fn preparar_plantilla(&self, _archivos: &[(String, Vec<u8>)]) -> Result<Vec<String>, String> {
        Err("PROVIDER_TEMPLATE_CANDIDATE_UNAVAILABLE".into())
    }
    fn redactar(&self, _prompt: &str) -> Result<Value, String> {
        Err("PROVIDER_REDACTAR_UNAVAILABLE".into())
    }
    fn supervisar(&self, manifiesto: &ManifiestoMision) -> Result<PlanSupervisor, String>;
    fn implementar(
        &self,
        asignacion: &AsignacionMision,
        objetivo: &str,
        instrucciones: &str,
        ciclo: u32,
    ) -> Result<SalidaImplementador, String>;
    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String>;
    fn auditar(
        &self,
        archivos: &[String],
        pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
    ) -> Result<RespuestaAuditor, String>;

    fn auditar_con_presupuesto(
        &self,
        archivos: &[String],
        pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
        disponibles: &mut u32,
    ) -> Result<RespuestaAuditor, String> {
        *disponibles = disponibles.checked_sub(1)
            .ok_or("AUDIT_BUDGET_EXHAUSTED: falta una invocación reservada para el auditor")?;
        self.auditar(archivos, pruebas, ciclo)
    }
}

pub(crate) fn presupuesto_automatico(manifiesto: &ManifiestoMision) -> u32 {
    let agentes: Vec<_> = manifiesto.assignments.iter().map(|a| a.agent.as_str()).collect();
    invocation_budget(&agentes, MAX_REPAIRS)
        .saturating_add(crate::proveedor_real::lotes::tope().saturating_sub(1))
}

pub fn ejecutar_mision_plantilla(
    manifiesto: &ManifiestoMision,
    proveedor: &dyn ProveedorMision,
    directorio: &std::path::Path,
) -> ResultadoMisionS0 {
    use crate::plantillas::{
        cargar_plantilla_local, rendered_template_files, resolver_valores, template_prompt,
    };
    let failed = |reason: &str, error: String, calls| ResultadoMisionS0 {
        status: "FAILED".into(),
        reason: reason.into(),
        cycles: 0,
        provider_invocations: calls,
        changed_files: vec![],
        audit_verdict: None,
        error: Some(error),
        test_output: None,
    };
    if let Err(e) = validar_manifiesto(manifiesto) {
        return failed("MANIFEST_INVALID", e, 0);
    }
    let Some(nombre) = &manifiesto.plantilla else {
        return failed("MANIFEST_INVALID", "falta plantilla".into(), 0);
    };
    let plantilla = match cargar_plantilla_local(directorio, nombre) {
        Ok(v) => v,
        Err(e) => return failed("TEMPLATE_INVALID", e, 0),
    };
    let datos = manifiesto.datos_proyecto.as_ref().unwrap_or(&Value::Null);
    if let Err(e) = resolver_valores_directos(&plantilla, datos) {
        return failed("TEMPLATE_DATA_MISSING", e, 0);
    }
    let necesita_redaccion = plantilla
        .fields
        .values()
        .any(|f| f.fuente.as_deref().is_none_or(|s| s == "redactar"));
    let calls = u32::from(necesita_redaccion);
    let presupuesto = manifiesto.budget.as_ref().map_or_else(
        || calls + crate::proveedor_real::lotes::tope(), |b| b.max_provider_invocations,
    );
    if calls > presupuesto {
        return failed("BUDGET_EXHAUSTED", "Presupuesto agotado antes del redactor.".into(), 0);
    }
    let redactados = if necesita_redaccion {
        let prompt = format!(
            "{}\nDatos del proyecto: {}",
            template_prompt(&plantilla),
            datos
        );
        match proveedor.redactar(&prompt) {
            Ok(v) => v,
            Err(e) => return failed("TEMPLATE_DRAFT_FAILED", e, calls),
        }
    } else {
        serde_json::json!({})
    };
    let values = match resolver_valores(&plantilla, datos, &redactados) {
        Ok(v) => v,
        Err(e) => return failed("TEMPLATE_VALUES_INVALID", e, calls),
    };
    let files = match rendered_template_files(&plantilla, &values) {
        Ok(v) => v,
        Err(e) => return failed("TEMPLATE_RENDER_FAILED", e, calls),
    };
    let mut pending = Vec::new();
    for (path, bytes) in files {
        let dest = if let Some(prefix) = &plantilla.salida {
            format!("{prefix}/{path}")
        } else {
            path
        };
        if !crate::scope_audit::ruta_autorizada(&dest, &manifiesto.authorized_files) {
            return failed("TEMPLATE_SCOPE_INVALID", dest, calls);
        }
        if !std::path::Path::new(&dest)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return failed("TEMPLATE_PATH_INVALID", dest, calls);
        }
        pending.push((dest, bytes));
    }
    let changed = match proveedor.preparar_plantilla(&pending) {
        Ok(v) => v,
        Err(e) => return failed("TEMPLATE_WRITE_FAILED", e, calls),
    };
    let tests = match proveedor.correr_pruebas(&changed) {
        Ok(v) => v,
        Err(e) => return failed("TESTS_EXEC_FAILED", e, calls),
    };
    if !tests.ok {
        return ResultadoMisionS0 {
            changed_files: changed, test_output: Some(tests.output),
            ..failed("TESTS_REQUIRED_FOR_PASS", "Las pruebas del candidato fallaron.".into(), calls)
        };
    }
    let mut disponibles = presupuesto - calls;
    let audit = proveedor.auditar_con_presupuesto(&changed, &tests, 0, &mut disponibles);
    let calls = presupuesto - disponibles;
    let audit = match audit {
        Ok(v) => v,
        Err(e) => return ResultadoMisionS0 {
            status: "AUDIT_INCOMPLETE".into(),
            changed_files: changed, test_output: Some(tests.output),
            ..failed("AUDIT_INCOMPLETE", e, calls)
        },
    };
    let bloqueo = bloqueo_de_lotes(&audit);
    ResultadoMisionS0 {
        status: if bloqueo.is_none() && audit.verdict == VeredictoAuditoria::Pass {
            "VERIFIED"
        } else if bloqueo.is_some() {
            "AUDIT_INCOMPLETE"
        } else {
            "BLOCKED"
        }
        .into(),
        reason: if bloqueo.is_some() { "AUDIT_INCOMPLETE" }
            else if audit.verdict == VeredictoAuditoria::Pass { "AUDITOR_PASS" }
            else { "AUDITOR_BLOCK" }.into(),
        cycles: 1,
        provider_invocations: calls,
        changed_files: changed,
        audit_verdict: bloqueo.is_none().then_some(audit.verdict),
        error: bloqueo.map(|(_, mensaje)| mensaje).or_else(||
            (audit.verdict != VeredictoAuditoria::Pass).then(|| resumir_hallazgos(&audit.findings))),
        test_output: Some(tests.output),
    }
}

pub fn resolver_valores_directos(
    template: &crate::plantillas::Template,
    datos: &Value,
) -> Result<(), String> {
    let mut provisional = template.clone();
    provisional.fields.retain(|_, f| {
        f.fuente
            .as_deref()
            .is_some_and(|s| s.starts_with("proyecto."))
    });
    let mut faltantes = Vec::new();
    for field in provisional.fields.values() {
        let source = field
            .fuente
            .as_deref()
            .unwrap()
            .trim_start_matches("proyecto.");
        let value = datos
            .get(source)
            .or_else(|| source.split('.').try_fold(datos, |v, part| v.get(part)))
            .and_then(Value::as_str);
        if value.is_none_or(str::is_empty) && !field.opcional {
            faltantes.push(format!("dato faltante: proyecto.{source}"));
        }
    }
    if faltantes.is_empty() {
        Ok(())
    } else {
        Err(faltantes.join("\n"))
    }
}

fn dueno_de_archivo<'a>(manifiesto: &'a ManifiestoMision, archivo: &str) -> Option<&'a str> {
    if archivo.trim().starts_with('/') || archivo.replace('\\', "/").split('/').any(|s| s == "..") {
        return None;
    }
    manifiesto
        .assignments
        .iter()
        .find(|a| a.write_scope.iter().any(|p| coincide_alcance(archivo, p)))
        .map(|a| a.id.as_str())
}

/// Ejecuta el ciclo completo de una misión S0 respetando presupuesto, alcances y límite de reparaciones.
pub fn ejecutar_mision_s0(
    manifiesto: &ManifiestoMision,
    proveedor: &dyn ProveedorMision,
) -> ResultadoMisionS0 {
    if let Err(e) = validar_manifiesto(manifiesto) {
        return ResultadoMisionS0 {
            status: "FAILED".into(),
            reason: "MANIFEST_INVALID".into(),
            cycles: 0,
            provider_invocations: 0,
            changed_files: vec![],
            audit_verdict: None,
            error: Some(e),
            test_output: None,
        };
    }

    let max_repairs = manifiesto
        .budget
        .as_ref()
        .and_then(|b| b.max_repairs)
        .unwrap_or(MAX_REPAIRS);
    let presupuesto = manifiesto
        .budget
        .as_ref()
        .map(|b| b.max_provider_invocations)
        .unwrap_or_else(|| presupuesto_automatico(manifiesto));

    let mut invocaciones: u32 = 0;

    // 1. Supervisor
    if invocaciones >= presupuesto {
        return ResultadoMisionS0 {
            status: "FAILED".into(),
            reason: "BUDGET_EXHAUSTED".into(),
            cycles: 0,
            provider_invocations: invocaciones,
            changed_files: vec![],
            audit_verdict: None,
            error: Some("Presupuesto agotado antes del Supervisor.".into()),
            test_output: None,
        };
    }
    invocaciones += 1;
    let plan = match proveedor.supervisar(manifiesto) {
        Ok(p) => p,
        Err(e) => {
            return ResultadoMisionS0 {
                status: "FAILED".into(),
                reason: "SUPERVISOR_PLAN_FAILED".into(),
                cycles: 0,
                provider_invocations: invocaciones,
                changed_files: vec![],
                audit_verdict: None,
                error: Some(e),
                test_output: None,
            };
        }
    };

    let mut objetivos_ciclo: Vec<String> = manifiesto
        .assignments
        .iter()
        .map(|a| a.id.clone())
        .collect();
    let mut archivos_acumulados: BTreeSet<String> = BTreeSet::new();
    let mut hallazgos_reparacion: Vec<(String, String)> = Vec::new();

    // 2. Ciclos de implementación + auditoría + reparaciones
    for ciclo in 0..=max_repairs {
        let mut violacion_alcance: Option<String> = None;

        for asig in &manifiesto.assignments {
            if !objetivos_ciclo.contains(&asig.id) {
                continue;
            }
            if invocaciones >= presupuesto {
                return ResultadoMisionS0 {
                    status: "FAILED".into(),
                    reason: "BUDGET_EXHAUSTED".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: archivos_acumulados.into_iter().collect(),
                    audit_verdict: None,
                    error: Some("Presupuesto de invocaciones agotado.".into()),
                    test_output: None,
                };
            }
            invocaciones += 1;
            let instrucciones = plan
                .instrucciones_por_agente
                .get(&asig.id)
                .map(String::as_str)
                .unwrap_or(&manifiesto.objective);
            let instr_reparacion = if ciclo > 0 {
                let mut texto = format!("{instrucciones}\n\nHallazgos del auditor a corregir:");
                for (archivo, mensaje) in &hallazgos_reparacion {
                    if dueno_de_archivo(manifiesto, archivo) == Some(asig.id.as_str()) {
                        let linea = format!("\n- {archivo}: {mensaje}");
                        let restante = 2000usize.saturating_sub(texto.chars().count());
                        if restante == 0 { break; }
                        texto.extend(linea.chars().take(restante));
                    }
                }
                Some(texto)
            } else { None };
            let instr = instr_reparacion.as_deref().unwrap_or(instrucciones);

            #[cfg(test)]
            crate::banco_caidas::abortar_en("implementando");
            let salida = match proveedor.implementar(asig, &manifiesto.objective, instr, ciclo) {
                Ok(s) => s,
                Err(e) => {
                    let pregunta = crate::cerebro::preguntas::es_error(&e);
                    return ResultadoMisionS0 {
                        status: if pregunta { "BLOCKED" } else { "FAILED" }.into(),
                        reason: if pregunta { crate::cerebro::preguntas::MOTIVO } else { "IMPLEMENTER_FAILED" }.into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: archivos_acumulados.into_iter().collect(),
                        audit_verdict: None,
                        error: Some(e),
                        test_output: None,
                    };
                }
            };
            if salida.exit_code != 0 {
                return ResultadoMisionS0 {
                    status: "FAILED".into(),
                    reason: "IMPLEMENTER_NONZERO_EXIT".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: archivos_acumulados.into_iter().collect(),
                    audit_verdict: None,
                    error: Some(format!(
                        "Implementador {} salió con {}",
                        asig.agent, salida.exit_code
                    )),
                    test_output: None,
                };
            }

            if salida.archivos_modificados.is_empty()
                && (ciclo == 0 || hallazgos_reparacion.iter().any(|(archivo, _)| {
                    dueno_de_archivo(manifiesto, archivo) == Some(asig.id.as_str())
                }))
            {
                return ResultadoMisionS0 {
                    status: "BLOCKED".into(),
                    reason: "IMPLEMENTER_NO_CHANGES".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: archivos_acumulados.into_iter().collect(),
                    audit_verdict: None,
                    error: Some(format!("El implementador {} ({}) terminó sin modificar archivos", asig.agent, asig.id)),
                    test_output: None,
                };
            }

            let scope = auditar_alcance(&salida.archivos_modificados, &asig.write_scope);
            if !scope.ok {
                violacion_alcance = Some(format!(
                    "Violación de alcance de {}: {:?}",
                    asig.agent, scope.violations
                ));
                break;
            } else {
                for f in salida.archivos_modificados {
                    archivos_acumulados.insert(f);
                }
            }
        }

        let lista_archivos: Vec<String> = archivos_acumulados.iter().cloned().collect();
        if let Some(viol) = violacion_alcance {
            return ResultadoMisionS0 {
                status: "BLOCKED".into(),
                reason: "SCOPE_VIOLATION".into(),
                cycles: ciclo + 1,
                provider_invocations: invocaciones,
                changed_files: lista_archivos,
                audit_verdict: Some(VeredictoAuditoria::Block),
                error: Some(viol),
                test_output: None,
            };
        }

        if archivos_acumulados.is_empty() {
            return ResultadoMisionS0 {
                status: "BLOCKED".into(),
                reason: "NO_CHANGES".into(),
                cycles: ciclo + 1,
                provider_invocations: invocaciones,
                changed_files: lista_archivos,
                audit_verdict: None,
                error: Some("Los agentes no modificaron ningún archivo.".into()),
                test_output: None,
            };
        }

        // 3. Pruebas aisladas
        #[cfg(test)]
        crate::banco_caidas::abortar_en("pruebas");
        let pruebas = match proveedor.correr_pruebas(&lista_archivos) {
            Ok(p) => p,
            Err(e) => {
                let sin_diff = e.starts_with("AUDITOR_DIFF_UNAVAILABLE:");
                return ResultadoMisionS0 {
                    status: if sin_diff { "BLOCKED" } else { "FAILED" }.into(),
                    reason: if sin_diff {
                        "AUDIT_UNPARSEABLE"
                    } else {
                        "TESTS_EXEC_FAILED"
                    }
                    .into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: sin_diff.then_some(VeredictoAuditoria::Block),
                    error: Some(e),
                    test_output: None,
                };
            }
        };

        if !pruebas.ok {
            return ResultadoMisionS0 {
                status: "FAILED".into(), reason: "TESTS_REQUIRED_FOR_PASS".into(),
                cycles: ciclo + 1, provider_invocations: invocaciones, changed_files: lista_archivos,
                audit_verdict: None, error: Some("Las pruebas del candidato fallaron.".into()),
                test_output: Some(pruebas.output),
            };
        }

        // 4. Auditor independiente
        let mut disponibles = presupuesto - invocaciones;
        #[cfg(test)]
        crate::banco_caidas::abortar_en("auditando");
        let aud = proveedor.auditar_con_presupuesto(&lista_archivos, &pruebas, ciclo, &mut disponibles);
        invocaciones = presupuesto - disponibles;
        let aud = match aud {
            Ok(a) => a,
            Err(e) => {
                return ResultadoMisionS0 {
                    status: "AUDIT_INCOMPLETE".into(),
                    reason: "AUDIT_INCOMPLETE".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: None,
                    error: Some(e),
                    test_output: Some(pruebas.output),
                };
            }
        };

        if let Some((_, mensaje)) = bloqueo_de_lotes(&aud) {
            return ResultadoMisionS0 {
                status: "AUDIT_INCOMPLETE".into(),
                reason: "AUDIT_INCOMPLETE".into(),
                cycles: ciclo + 1,
                provider_invocations: invocaciones,
                changed_files: lista_archivos,
                audit_verdict: None,
                error: Some(mensaje),
                test_output: Some(pruebas.output),
            };
        }
        match aud.verdict {
            VeredictoAuditoria::Pass => {
                return ResultadoMisionS0 {
                    status: "VERIFIED".into(),
                    reason: "AUDITOR_PASS".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: Some(VeredictoAuditoria::Pass),
                    error: None,
                    test_output: Some(pruebas.output),
                };
            }
            VeredictoAuditoria::Block => {
                return ResultadoMisionS0 {
                    status: "BLOCKED".into(),
                    reason: "AUDITOR_BLOCK".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: Some(VeredictoAuditoria::Block),
                    error: Some(resumir_hallazgos(&aud.findings)),
                    test_output: Some(pruebas.output.clone()),
                };
            }
            VeredictoAuditoria::Repair => {
                if aud.findings.is_empty() {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "AUDIT_UNPARSEABLE".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Repair),
                        error: Some("El auditor pidió REPAIR sin hallazgos.".into()),
                        test_output: Some(pruebas.output),
                    };
                }
                if ciclo >= max_repairs {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "MAX_REPAIRS_EXCEEDED".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Repair),
                        error: Some(format!("Se alcanzó el límite máximo de reparaciones. {}", resumir_hallazgos(&aud.findings))),
                        test_output: Some(pruebas.output),
                    };
                }
                let mut duenos = BTreeSet::new();
                hallazgos_reparacion = aud.findings.iter().map(|h| (h.file.clone(), h.message.chars().take(2000).collect::<String>())).collect();
                for h in &aud.findings {
                    match dueno_de_archivo(manifiesto, &h.file) {
                        Some(d) => {
                            duenos.insert(d.to_string());
                        }
                        None => {
                            return ResultadoMisionS0 {
                                status: "BLOCKED".into(),
                                reason: "FINDING_OUT_OF_SCOPE".into(),
                                cycles: ciclo + 1,
                                provider_invocations: invocaciones,
                                changed_files: lista_archivos,
                                audit_verdict: Some(VeredictoAuditoria::Block),
                                error: Some(format!("Hallazgo fuera de alcance: {}", resumir_hallazgos(&aud.findings))),
                                test_output: None,
                            };
                        }
                    }
                }
                objetivos_ciclo = duenos.into_iter().collect();
            }
        }
    }

    ResultadoMisionS0 {
        status: "BLOCKED".into(),
        reason: "MAX_REPAIRS_EXCEEDED".into(),
        cycles: max_repairs + 1,
        provider_invocations: invocaciones,
        changed_files: archivos_acumulados.into_iter().collect(),
        audit_verdict: None,
        error: None,
        test_output: None,
    }
}

#[cfg(test)]
mod tests;
