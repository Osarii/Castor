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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RespuestaAuditor {
    pub verdict: VeredictoAuditoria,
    pub findings: Vec<HallazgoAuditor>,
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
    let audit = match proveedor.auditar(&changed, &tests, 0) {
        Ok(v) => v,
        Err(e) => return failed("AUDIT_UNPARSEABLE", e, calls + 1),
    };
    ResultadoMisionS0 {
        status: if tests.ok && audit.verdict == VeredictoAuditoria::Pass {
            "VERIFIED"
        } else {
            "BLOCKED"
        }
        .into(),
        reason: "TEMPLATE_AUDIT".into(),
        cycles: 1,
        provider_invocations: calls + 1,
        changed_files: changed,
        audit_verdict: Some(audit.verdict),
        error: None,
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
        .map(|a| a.agent.as_str())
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
    let agentes: Vec<&str> = manifiesto
        .assignments
        .iter()
        .map(|a| a.agent.as_str())
        .collect();
    let presupuesto = manifiesto
        .budget
        .as_ref()
        .map(|b| b.max_provider_invocations)
        .unwrap_or_else(|| invocation_budget(&agentes, max_repairs));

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
        .map(|a| a.agent.clone())
        .collect();
    let mut archivos_acumulados: BTreeSet<String> = BTreeSet::new();
    let mut hallazgos_reparacion: Vec<(String, String)> = Vec::new();

    // 2. Ciclos de implementación + auditoría + reparaciones
    for ciclo in 0..=max_repairs {
        let mut violacion_alcance: Option<String> = None;

        for asig in &manifiesto.assignments {
            if !objetivos_ciclo.contains(&asig.agent) {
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
                .get(&asig.agent)
                .map(String::as_str)
                .unwrap_or(&manifiesto.objective);
            let instr_reparacion = if ciclo > 0 {
                let mut texto = format!("{instrucciones}\n\nHallazgos del auditor a corregir:");
                for (archivo, mensaje) in &hallazgos_reparacion {
                    if dueno_de_archivo(manifiesto, archivo) == Some(asig.agent.as_str()) {
                        let linea = format!("\n- {archivo}: {mensaje}");
                        let restante = 2000usize.saturating_sub(texto.chars().count());
                        if restante == 0 { break; }
                        texto.extend(linea.chars().take(restante));
                    }
                }
                Some(texto)
            } else { None };
            let instr = instr_reparacion.as_deref().unwrap_or(instrucciones);

            let salida = match proveedor.implementar(asig, &manifiesto.objective, instr, ciclo) {
                Ok(s) => s,
                Err(e) => {
                    return ResultadoMisionS0 {
                        status: "FAILED".into(),
                        reason: "IMPLEMENTER_FAILED".into(),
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
                    dueno_de_archivo(manifiesto, archivo) == Some(asig.agent.as_str())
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

        // 4. Auditor independiente
        if invocaciones >= presupuesto {
            return ResultadoMisionS0 {
                status: "FAILED".into(),
                reason: "BUDGET_EXHAUSTED".into(),
                cycles: ciclo + 1,
                provider_invocations: invocaciones,
                changed_files: lista_archivos,
                audit_verdict: None,
                error: Some("Presupuesto agotado antes del Auditor.".into()),
                test_output: None,
            };
        }
        invocaciones += 1;
        let aud = match proveedor.auditar(&lista_archivos, &pruebas, ciclo) {
            Ok(a) => a,
            Err(e) => {
                return ResultadoMisionS0 {
                    status: "BLOCKED".into(),
                    reason: "AUDIT_UNPARSEABLE".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: Some(VeredictoAuditoria::Block),
                    error: Some(e),
                    test_output: Some(pruebas.output),
                };
            }
        };

        match aud.verdict {
            VeredictoAuditoria::Pass => {
                if aud.findings.iter().any(|h| h.message.starts_with("AUDIT_DIFF_TRUNCADO:")) {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "AUDIT_DIFF_TRUNCADO".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Block),
                        error: aud.findings.iter().find(|h| h.message.starts_with("AUDIT_DIFF_TRUNCADO:")).map(|h| h.message.clone()),
                        test_output: Some(pruebas.output),
                    };
                }
                if !pruebas.ok {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "TESTS_REQUIRED_FOR_PASS".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Block),
                        error: Some("El auditor aprobó pero las pruebas no pasaron.".into()),
                        test_output: Some(pruebas.output),
                    };
                }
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
                if let Some(mensaje) = aud.findings.iter().map(|f| f.message.as_str()).find(|m| m.starts_with("AUDIT_DIFF_TRUNCADO:")) {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "AUDIT_DIFF_TRUNCADO".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Block),
                        error: Some(mensaje.to_string()),
                        test_output: Some(pruebas.output),
                    };
                }
                return ResultadoMisionS0 {
                    status: "BLOCKED".into(),
                    reason: "AUDITOR_BLOCK".into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: Some(VeredictoAuditoria::Block),
                    error: aud.findings.first().map(|f| f.message.clone()),
                    test_output: Some(pruebas.output.clone()),
                };
            }
            VeredictoAuditoria::Repair => {
                if ciclo >= max_repairs {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "MAX_REPAIRS_EXCEEDED".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Repair),
                        error: Some("Se alcanzó el límite máximo de reparaciones.".into()),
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
                                error: Some(format!("Hallazgo fuera de alcance: {}", h.file)),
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
mod tests {
    use super::*;
    use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
    use std::cell::RefCell;

    #[test]
    fn plantilla_directa_no_invoca_redactor_y_creativa_solo_pide_su_clave() {
        use crate::plantillas::load_template_zip;
        let _ = load_template_zip;
        let dir =
            std::env::temp_dir().join(format!("fiber-plantillas-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        fn zip(manifest: &[u8], html: &[u8]) -> Vec<u8> {
            let mut out = Vec::new();
            let mut central = Vec::new();
            for (name, data) in [("plantilla.json", manifest), ("index.html", html)] {
                let offset = out.len() as u32;
                out.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
                let mut crc = 0xffff_ffffu32;
                for &byte in data {
                    let mut x = (crc ^ byte as u32) & 0xff;
                    for _ in 0..8 {
                        x = if x & 1 != 0 {
                            0xedb8_8320 ^ (x >> 1)
                        } else {
                            x >> 1
                        };
                    }
                    crc = (crc >> 8) ^ x;
                }
                let crc = !crc;
                out.extend(crc.to_le_bytes());
                out.extend((data.len() as u32).to_le_bytes());
                out.extend((data.len() as u32).to_le_bytes());
                out.extend((name.len() as u16).to_le_bytes());
                out.extend(0u16.to_le_bytes());
                out.extend(name.as_bytes());
                out.extend(data);
                central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
                central.extend(crc.to_le_bytes());
                central.extend((data.len() as u32).to_le_bytes());
                central.extend((data.len() as u32).to_le_bytes());
                central.extend((name.len() as u16).to_le_bytes());
                central.extend([0; 12]);
                central.extend(offset.to_le_bytes());
                central.extend(name.as_bytes());
            }
            let start = out.len() as u32;
            out.extend(&central);
            out.extend(b"PK\x05\x06\0\0\0\0");
            out.extend(2u16.to_le_bytes());
            out.extend(2u16.to_le_bytes());
            out.extend((central.len() as u32).to_le_bytes());
            out.extend(start.to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out
        }
        struct Doble(std::cell::Cell<u32>);
        impl ProveedorMision for Doble {
            fn preparar_plantilla(&self, archivos: &[(String, Vec<u8>)]) -> Result<Vec<String>, String> {
                Ok(archivos.iter().map(|(ruta, _)| ruta.clone()).collect())
            }
            fn redactar(&self, prompt: &str) -> Result<Value, String> {
                self.0.set(self.0.get() + 1);
                assert!(prompt.contains("hero.titulo"));
                assert!(!prompt.contains("\"empresa.nombre\""));
                Ok(serde_json::json!({"hero.titulo":"Hola"}))
            }
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
                panic!()
            }
            fn implementar(
                &self,
                _: &AsignacionMision,
                _: &str,
                _: &str,
                _: u32,
            ) -> Result<SalidaImplementador, String> {
                panic!()
            }
            fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
                Ok(ResultadoPruebasAisladas {
                    ok: true,
                    passed: 1,
                    failed: 0,
                    output: String::new(),
                })
            }
            fn auditar(
                &self,
                _: &[String],
                _: &ResultadoPruebasAisladas,
                _: u32,
            ) -> Result<RespuestaAuditor, String> {
                Ok(RespuestaAuditor {
                    verdict: VeredictoAuditoria::Pass,
                    findings: vec![],
                })
            }
        }
        let mut m = manifiesto_s0();
        m.project.repo = dir.to_string_lossy().into();
        m.assignments = vec![AsignacionMision {
            id: "codex-1".into(),
            agent: "codex".into(),
            write_scope: vec!["src/index.html".into()],
                    config: None,
        }];
        m.authorized_files = vec!["src/index.html".into()];
        m.plantilla = Some("crm-basico".into());
        m.datos_proyecto = Some(serde_json::json!({"empresa":{"nombre":"ACME"}}));
        let direct = br#"{"version":1,"salida":"src","campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre"}}}"#;
        let creative = br#"{"version":1,"salida":"src","campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre"},"hero.titulo":{"fuente":"redactar","descripcion":"Titular","max":20}}}"#;
        let doble = Doble(std::cell::Cell::new(0));
        std::fs::write(
            dir.join("crm-basico.zip"),
            zip(direct, b"<h1>{{empresa.nombre}}</h1>"),
        )
        .unwrap();
        let result = ejecutar_mision_plantilla(&m, &doble, &dir);
        assert_eq!(result.status, "VERIFIED", "{result:?}");
        assert_eq!(doble.0.get(), 0);
        std::fs::write(
            dir.join("crm-basico.zip"),
            zip(
                creative,
                b"<h1>{{empresa.nombre}}</h1><p>{{hero.titulo}}</p>",
            ),
        )
        .unwrap();
        assert_eq!(
            ejecutar_mision_plantilla(&m, &doble, &dir).status,
            "VERIFIED"
        );
        assert_eq!(doble.0.get(), 1);
        assert!(!dir.join("src/index.html").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn manifiesto_s0() -> ManifiestoMision {
        ManifiestoMision {
            schema: "orchestor.e2e-manifest/v1".into(),
            name: Some("S0".into()),
            project: ProyectoManifiesto {
                id: "p1".into(),
                repo: "/tmp/repo".into(),
                base_commit: "a".repeat(40),
                test_command: Some("cargo test".into()),
            },
            objective: "Implementar dos módulos independientes con pruebas.".into(),
            plantilla: None,
            datos_proyecto: None,
            supervisor: None,
            auditor: None,
            supervisor_config: None,
            auditor_config: None,
            assignments: vec![
                AsignacionMision {
                    id: "codex-1".into(),
                    agent: "codex".into(),
                    write_scope: vec!["src/a.js".into(), "tests/a.test.js".into()],
                    config: None,
                },
                AsignacionMision {
                    id: "agy-1".into(),
                    agent: "antigravity".into(),
                    write_scope: vec!["src/b.js".into(), "tests/b.test.js".into()],
                    config: None,
                },
            ],
            authorized_files: vec![
                "src/a.js".into(),
                "tests/a.test.js".into(),
                "src/b.js".into(),
                "tests/b.test.js".into(),
            ],
            budget: Some(PresupuestoManifiesto {
                max_provider_invocations: 10,
                max_repairs: Some(2),
                timeout_per_invocation_ms: Some(60_000),
            }),
        }
    }

    struct DobleMision {
        veredictos: Vec<RespuestaAuditor>,
        llamar_fuera_de_scope: bool,
        fallar_supervisor: bool,
        llamadas_impl: RefCell<Vec<(String, u32)>>,
    }

    impl ProveedorMision for DobleMision {
        fn supervisar(&self, _m: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            if self.fallar_supervisor {
                return Err("plan inparseable".into());
            }
            Ok(PlanSupervisor {
                instrucciones_por_agente: BTreeMap::new(),
            })
        }

        fn implementar(
            &self,
            asig: &AsignacionMision,
            _objetivo: &str,
            _instr: &str,
            ciclo: u32,
        ) -> Result<SalidaImplementador, String> {
            self.llamadas_impl
                .borrow_mut()
                .push((asig.agent.clone(), ciclo));
            let archivos = if self.llamar_fuera_de_scope && asig.agent == "codex" {
                vec!["src/b.js".into()] // pertenece a antigravity
            } else {
                asig.write_scope.clone()
            };
            Ok(SalidaImplementador {
                archivos_modificados: archivos,
                exit_code: 0,
            })
        }

        fn correr_pruebas(&self, _archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            Ok(ResultadoPruebasAisladas {
                ok: true,
                passed: 4,
                failed: 0,
                output: "ok".into(),
            })
        }

        fn auditar(
            &self,
            _archivos: &[String],
            _pruebas: &ResultadoPruebasAisladas,
            ciclo: u32,
        ) -> Result<RespuestaAuditor, String> {
            Ok(self
                .veredictos
                .get(ciclo as usize)
                .cloned()
                .unwrap_or(RespuestaAuditor {
                    verdict: VeredictoAuditoria::Pass,
                    findings: vec![],
                }))
        }
    }

    #[test]
    fn flujo_feliz_pass_en_primer_ciclo() {
        let doble = DobleMision {
            veredictos: vec![RespuestaAuditor {
                verdict: VeredictoAuditoria::Pass,
                findings: vec![],
            }],
            llamar_fuera_de_scope: false,
            fallar_supervisor: false,
            llamadas_impl: RefCell::new(vec![]),
        };
        let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
        assert_eq!(res.status, "VERIFIED");
        assert_eq!(res.cycles, 1);
        assert_eq!(res.provider_invocations, 4);
    }

    #[test]
    fn sin_cambios_bloquea_antes_de_pruebas_y_auditoria() {
        struct SinCambios;
        impl ProveedorMision for SinCambios {
            fn supervisar(&self, _m: &ManifiestoMision) -> Result<PlanSupervisor, String> {
                Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
            }
            fn implementar(&self, _a: &AsignacionMision, _o: &str, _i: &str, _c: u32) -> Result<SalidaImplementador, String> {
                Ok(SalidaImplementador { archivos_modificados: vec![], exit_code: 0 })
            }
            fn correr_pruebas(&self, _archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
                panic!("no deben ejecutarse pruebas sin cambios")
            }
            fn auditar(&self, _archivos: &[String], _pruebas: &ResultadoPruebasAisladas, _ciclo: u32) -> Result<RespuestaAuditor, String> {
                panic!("no debe ejecutarse auditoría sin cambios")
            }
        }
        let res = ejecutar_mision_s0(&manifiesto_s0(), &SinCambios);
        assert_eq!(res.status, "BLOCKED");
        assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES");
        assert_eq!(res.cycles, 1);
        assert_eq!(res.provider_invocations, 2);
        assert!(res.changed_files.is_empty());
        assert_eq!(res.audit_verdict, None);
        assert_eq!(res.error.as_deref(), Some("El implementador codex (codex-1) terminó sin modificar archivos"));
    }

    #[test]
    fn implementador_sin_cambios_se_detecta_aunque_otro_si_modifique() {
        struct UnoSinCambios;
        impl ProveedorMision for UnoSinCambios {
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> { Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }) }
            fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
                Ok(SalidaImplementador { archivos_modificados: if a.agent == "antigravity" { vec![] } else { a.write_scope.clone() }, exit_code: 0 })
            }
            fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> { panic!("no deben correr pruebas") }
            fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> { panic!("no debe auditar") }
        }
        let res = ejecutar_mision_s0(&manifiesto_s0(), &UnoSinCambios);
        assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES");
        assert_eq!(res.error.as_deref(), Some("El implementador antigravity (agy-1) terminó sin modificar archivos"));
        assert_eq!(res.changed_files, vec!["src/a.js", "tests/a.test.js"]);
    }

    #[test]
    fn reparacion_exige_cambios_al_agente_con_hallazgos() {
        struct SinCambioEnReparacion(RefCell<Vec<(String, u32)>>);
        impl ProveedorMision for SinCambioEnReparacion {
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> { Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }) }
            fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
                self.0.borrow_mut().push((a.agent.clone(), ciclo));
                Ok(SalidaImplementador { archivos_modificados: if ciclo == 1 { vec![] } else { a.write_scope.clone() }, exit_code: 0 })
            }
            fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> { Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "ok".into() }) }
            fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
                Ok(if ciclo == 0 { RespuestaAuditor { verdict: VeredictoAuditoria::Repair, findings: vec![HallazgoAuditor { file: "src/a.js".into(), message: "Falta validar nulo".into() }] } } else { RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] } })
            }
        }
        let doble = SinCambioEnReparacion(RefCell::new(vec![]));
        let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
        assert_eq!(res.status, "BLOCKED");
        assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES");
        assert_eq!(res.cycles, 2);
        assert_eq!(*doble.0.borrow(), vec![("codex".into(), 0), ("antigravity".into(), 0), ("codex".into(), 1)]);
    }

    #[test]
    fn agota_max_repairs_y_bloquea() {
        let rep = RespuestaAuditor {
            verdict: VeredictoAuditoria::Repair,
            findings: vec![HallazgoAuditor {
                file: "src/a.js".into(),
                message: "Sigue fallando".into(),
            }],
        };
        let doble = DobleMision {
            veredictos: vec![rep.clone(), rep.clone(), rep],
            llamar_fuera_de_scope: false,
            fallar_supervisor: false,
            llamadas_impl: RefCell::new(vec![]),
        };
        let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
        assert_eq!(res.status, "BLOCKED");
        assert_eq!(res.reason, "MAX_REPAIRS_EXCEEDED");
    }

    #[test]
    fn violacion_de_alcance_y_auditor_block_y_fallo_de_supervisor() {
        let doble_scope = DobleMision {
            veredictos: vec![],
            llamar_fuera_de_scope: true,
            fallar_supervisor: false,
            llamadas_impl: RefCell::new(vec![]),
        };
        assert_eq!(
            ejecutar_mision_s0(&manifiesto_s0(), &doble_scope).reason,
            "SCOPE_VIOLATION"
        );

        let doble_block = DobleMision {
            veredictos: vec![RespuestaAuditor {
                verdict: VeredictoAuditoria::Block,
                findings: vec![HallazgoAuditor {
                    file: "src/a.js".into(),
                    message: "Riesgo crítico".into(),
                }],
            }],
            llamar_fuera_de_scope: false,
            fallar_supervisor: false,
            llamadas_impl: RefCell::new(vec![]),
        };
        assert_eq!(
            ejecutar_mision_s0(&manifiesto_s0(), &doble_block).reason,
            "AUDITOR_BLOCK"
        );

        let doble_sup = DobleMision {
            veredictos: vec![],
            llamar_fuera_de_scope: false,
            fallar_supervisor: true,
            llamadas_impl: RefCell::new(vec![]),
        };
        assert_eq!(
            ejecutar_mision_s0(&manifiesto_s0(), &doble_sup).status,
            "FAILED"
        );
    }
}
