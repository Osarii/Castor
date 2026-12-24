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

mod correccion;
mod reparacion;

use correccion::{instrucciones_auditoria, instrucciones_pruebas};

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

pub(crate) const PREFIJO_PRUEBAS_NO_EJECUTABLES: &str = "pruebas no ejecutables: ";
pub(crate) const FALLO_PRUEBAS: &str = "TESTS_REQUIRED_FOR_PASS";
pub(crate) const MOTIVO_FALLO_PRUEBAS: &str = "Las pruebas del candidato fallaron.";

pub(crate) fn salida_fallida(texto: &str) -> String {
    let texto = crate::secretos::redactar(texto);
    if texto.trim().is_empty() { return "El ejecutor de pruebas no produjo salida.".into(); }
    if texto.len() <= 12_000 { return texto; }
    format!("{}\n[… salida recortada …]\n{}", &texto[..texto.floor_char_boundary(4000)],
        &texto[texto.ceil_char_boundary(texto.len() - 7900)..])
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HallazgoAuditor {
    #[serde(default)]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_test_output: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pruebas_autorizadas: Vec<String>,
}

/// Contrato inyectable para los proveedores de la misión (agentes reales o dobles en pruebas).
pub trait ProveedorMision {
    fn registrar_reparacion(&self, _m: &ManifiestoMision, _a: &AsignacionMision, _ciclo: u32, _motivo: &str) {}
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
    #[doc(hidden)]
    fn implementar_sesion(
        &self, asignacion: &AsignacionMision, objetivo: &str, instrucciones: &str, ciclo: u32,
        _chat: Option<&crate::chat_nuevo::Sesion>,
    ) -> Result<SalidaImplementador, String> {
        self.implementar(asignacion, objetivo, instrucciones, ciclo)
    }
    /// Igual que `implementar_sesion`, sobre una fase ya construida que solo necesita correcciones.
    #[doc(hidden)]
    fn implementar_correccion(
        &self, asignacion: &AsignacionMision, objetivo: &str, instrucciones: &str, ciclo: u32,
        chat: Option<&crate::chat_nuevo::Sesion>,
    ) -> Result<SalidaImplementador, String> {
        self.implementar_sesion(asignacion, objetivo, instrucciones, ciclo, chat)
    }
    #[doc(hidden)]
    fn verificar_continuacion(&self) -> Result<(), String> { Ok(()) }
    #[doc(hidden)]
    fn hay_presupuesto_para_auditar(&self, disponibles: u32) -> bool { disponibles > 0 }

    fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String>;
    fn preparar_pruebas(&self) -> Result<Vec<String>, String> { Ok(vec![]) }
    fn aviso_sin_cambios(&self) -> Option<String> { None }
    fn archivos_instalacion(&self) -> Vec<String> { vec![] }
    fn restaurar_instalacion(&self, archivos: &[String]) -> Result<(), String> {
        if archivos.is_empty() { Ok(()) } else { Err("El checkpoint requiere instalación autorizada".into()) }
    }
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

    fn ampliar_alcance_pruebas(&self, _archivos: &[String]) {}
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
        failed_test_output: None,
        pruebas_autorizadas: vec![],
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
    let presupuesto = presupuesto.min(manifiesto.turno.tope_invocaciones.unwrap_or(u32::MAX));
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
            Err(e) => return failed(
                if crate::cuota_espera::es_error(&e) { crate::cuota_espera::MOTIVO_CUOTA_AGOTADA } else { "TEMPLATE_DRAFT_FAILED" },
                e,
                calls,
            ),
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
    let mut changed = match proveedor.preparar_plantilla(&pending) {
        Ok(v) => v,
        Err(e) => return failed("TEMPLATE_WRITE_FAILED", e, calls),
    };
    match proveedor.preparar_pruebas() {
        Ok(archivos) => { changed.extend(archivos); changed.sort(); changed.dedup(); }
        Err(e) => return failed("PREPARACION_FALLIDA", e, calls),
    }
    let tests = match proveedor.correr_pruebas(&changed) {
        Ok(v) => v,
        Err(e) => return failed("TESTS_EXEC_FAILED", e, calls),
    };
    if !tests.ok {
        return ResultadoMisionS0 {
            changed_files: changed, test_output: Some(salida_fallida(&tests.output)),
            ..failed(FALLO_PRUEBAS, MOTIVO_FALLO_PRUEBAS.into(), calls)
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
        failed_test_output: None,
        pruebas_autorizadas: vec![],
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

fn dueno_de_archivo<'a>(asignaciones: &'a [AsignacionMision], archivo: &str) -> Option<&'a str> {
    if archivo.trim().is_empty() || archivo.trim().starts_with('/') || archivo.replace('\\', "/").split('/').any(|s| s == "..") {
        return None;
    }
    asignaciones
        .iter()
        .find(|a| a.write_scope.iter().any(|p| coincide_alcance(archivo, p)))
        .map(|a| a.id.as_str())
}

/// Ejecuta el ciclo completo de una misión S0 respetando presupuesto, alcances y límite de reparaciones.
pub fn ejecutar_mision_s0(
    manifiesto: &ManifiestoMision,
    proveedor: &dyn ProveedorMision,
) -> ResultadoMisionS0 {
    let mut salida_fallida = None;
    let mut pruebas_autorizadas = Vec::new();
    let mut resultado = ejecutar_ciclos(manifiesto, proveedor, &mut salida_fallida, &mut pruebas_autorizadas);
    if resultado.test_output.is_none() {
        resultado.test_output = salida_fallida;
    } else if resultado.reason != FALLO_PRUEBAS {
        resultado.failed_test_output = salida_fallida;
    }
    resultado.pruebas_autorizadas = pruebas_autorizadas;
    resultado
}

fn ejecutar_ciclos(
    manifiesto: &ManifiestoMision,
    proveedor: &dyn ProveedorMision,
    ultima_salida_fallida: &mut Option<String>,
    pruebas_autorizadas: &mut Vec<String>,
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
            failed_test_output: None,
            pruebas_autorizadas: vec![],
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
    let presupuesto = presupuesto.min(manifiesto.turno.tope_invocaciones.unwrap_or(u32::MAX));

    let mut invocaciones: u32 = 0;
    let fallo_checkpoint = |error, invocaciones| ResultadoMisionS0 {
        status: "BLOCKED".into(), reason: "CHECKPOINT_INVALIDO".into(), cycles: 0,
        provider_invocations: invocaciones, changed_files: vec![], audit_verdict: None,
        error: Some(error), test_output: None, failed_test_output: None, pruebas_autorizadas: vec![],
    };
    let fase = match crate::fase_silencio::metadato_mision(manifiesto) {
        Ok(fase) => fase,
        Err(e) => return fallo_checkpoint(e, invocaciones),
    };
    let retomada = match fase.as_ref().map(|(ruta, fase)| crate::fase_silencio::cargar(ruta, fase, manifiesto)).transpose() {
        Ok(candidato) => candidato.flatten(),
        Err(e) => return fallo_checkpoint(e, invocaciones),
    };
    let fallo_intento_anterior = manifiesto.turno.fallo_pruebas_anterior.as_deref();
    let ajuste = manifiesto.turno.ajuste_proximo_intento.as_deref();
    let (inicio, mut archivos_acumulados, plan) = if let Some((etapa, archivos)) = retomada {
        if let Err(e) = proveedor.restaurar_instalacion(&etapa.archivos_instalacion) {
            return fallo_checkpoint(e, invocaciones);
        }
        let ciclo = if fallo_intento_anterior.is_some() || ajuste.is_some() { 0 } else { etapa.ciclo };
        (ciclo, archivos.into_iter().collect::<BTreeSet<_>>(), etapa.plan)
    } else {
        if presupuesto == 0 {
            return ResultadoMisionS0 {
                status: "FAILED".into(),
                reason: "BUDGET_EXHAUSTED".into(),
                cycles: 0,
                provider_invocations: invocaciones,
                changed_files: vec![],
                audit_verdict: None,
                error: Some("Presupuesto agotado antes del Supervisor.".into()),
                test_output: None,
                failed_test_output: None,
                pruebas_autorizadas: vec![],
            };
        }
        invocaciones = 1;
        let plan = match proveedor.supervisar(manifiesto) {
            Ok(p) => p,
            Err(e) => {
                let cuota = crate::cuota_espera::es_error(&e);
                return ResultadoMisionS0 {
                    status: "FAILED".into(),
                    reason: if cuota { crate::cuota_espera::MOTIVO_CUOTA_AGOTADA } else { "SUPERVISOR_PLAN_FAILED" }.into(),
                    cycles: 0,
                    provider_invocations: invocaciones,
                    changed_files: vec![],
                    audit_verdict: None,
                    error: Some(e),
                    test_output: None,
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
                };
            }
        };
        (0, BTreeSet::new(), plan)
    };

    let mut manifiesto = manifiesto.clone();
    let mut objetivos_ciclo: Vec<String> = if (inicio == 0 && archivos_acumulados.is_empty()) || fallo_intento_anterior.is_some() || ajuste.is_some() {
        manifiesto.assignments.iter().map(|a| a.id.clone()).collect()
    } else {
        vec![]
    };
    // Los parches reconstruidos pueden existir sin un checkpoint de pruebas.
    if archivos_acumulados.is_empty() {
        if let Some((_, fase)) = &fase {
            match crate::evidence::diff_fase_autorizado(fase.ruta(), &fase.base_commit, &manifiesto.authorized_files) {
                Ok(diffs) => archivos_acumulados.extend(diffs.into_iter().map(|d| d.path)),
                Err(e) => return fallo_checkpoint(e, invocaciones),
            }
        }
    }
    let hay_trabajo_previo = !archivos_acumulados.is_empty();
    let mut hallazgos_reparacion = Vec::<HallazgoAuditor>::new();
    let mut reparar_pruebas = fallo_intento_anterior.is_some();
    let datos_relevo = fase.as_ref().and_then(|(ruta, fase)| {
        ruta.parent().and_then(std::path::Path::parent).map(|data| (data, fase.run_id.as_str()))
    });
    let mut relevo = datos_relevo.and_then(|(data, run)| crate::relevo_fase::Relevo::leer(data, run)).unwrap_or_default();
    let guardar_relevo = |relevo: &crate::relevo_fase::Relevo| {
        datos_relevo.map_or(Ok(()), |(data, run)| relevo.guardar(data, run))
    };

    let total_pasos = crate::evidencia_fase::plan(&manifiesto).map_or(0, |plan| plan.pasos.len());
    let chat_activo = total_pasos > 0 && datos_relevo.is_some_and(|(data, _)| crate::chat_nuevo::activo(data));

    // 2. Ciclos de implementación + auditoría + reparaciones
    for ciclo in inicio..=max_repairs {
        let mut violacion_alcance: Option<String> = None;
        let mut cambios_ciclo = false;

        let mut sesiones_codex = 0;
        for (indice_asig, asig) in manifiesto.assignments.iter().enumerate() {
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
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
                };
            }
            invocaciones += 1;
            let instrucciones = plan
                .instrucciones_por_agente
                .get(&asig.id)
                .map(String::as_str)
                .unwrap_or(&manifiesto.objective);
            let instr_reparacion = if reparar_pruebas {
                let salida = ultima_salida_fallida.as_deref().or(fallo_intento_anterior).unwrap_or_default();
                Some(instrucciones_pruebas(instrucciones, salida, pruebas_autorizadas))
            } else if ciclo > 0 {
                Some(instrucciones_auditoria(instrucciones, &manifiesto.assignments, &asig.id, &hallazgos_reparacion))
            } else { None };
            let instr = instr_reparacion.as_deref().unwrap_or(instrucciones);
            let instrucciones_ajustadas = ajuste.map(|texto| format!(
                "{instr}\n\nAjuste del operador para este intento:\n{texto}\nSigue este ajuste con prioridad sobre las instrucciones anteriores y las notas del relevo. Respeta el alcance de escritura vigente y los permisos de esta misión.\n"
            ));
            let instr = instrucciones_ajustadas.as_deref().unwrap_or(instr);
            if instr_reparacion.is_some() {
                let motivo = if reparar_pruebas { format!("{FALLO_PRUEBAS}: {}", ultima_salida_fallida.as_deref().or(fallo_intento_anterior).unwrap_or_default()) }
                    else { format!("AUDITOR_REPAIR: {}", resumir_hallazgos(&hallazgos_reparacion)) };
                proveedor.registrar_reparacion(&manifiesto, asig, ciclo, &motivo);
            }

            let detalle_correccion = if reparar_pruebas {
                ultima_salida_fallida.as_deref().or(fallo_intento_anterior).unwrap_or_default().to_owned()
            } else { correccion::detalle_hallazgos(&hallazgos_reparacion) };
            // Sin trabajo en la copia no hay nada que corregir: la fase se construye completa.
            let corrige = instr_reparacion.is_some() && (ciclo > 0 || (hay_trabajo_previo && ajuste.is_none()));
            let repo_chat = fase.as_ref()
                .filter(|_| chat_activo && asig.agent == "codex" && (corrige || (ciclo == 0 && !reparar_pruebas)))
                .map(|(_, fase)| fase.ruta());
            let mut terminados = repo_chat.map(|repo| crate::chat_nuevo::terminados(repo, total_pasos))
                .unwrap_or_default();
            let pendientes: Vec<_> = manifiesto.assignments[indice_asig + 1..].iter()
                .filter(|a| objetivos_ciclo.contains(&a.id)).collect();
            let codex_pendientes = pendientes.iter().filter(|a| a.agent == "codex").count() as u32;
            // Auditoría y asignaciones pendientes. Una corrección además reserva los ciclos que le quedan a la fase.
            let reserva = 1 + pendientes.len() as u32
                + if corrige { (max_repairs - ciclo).saturating_mul(manifiesto.assignments.len() as u32 + 1) } else { 0 };
            let mut anterior = None;
            loop {
                let disponibles_para_chat = presupuesto.saturating_sub(invocaciones)
                    .saturating_sub(reserva + u32::from(anterior.is_some()));
                let chat = repo_chat.map(|repo| crate::chat_nuevo::Sesion::nueva(
                    repo, anterior, sesiones_codex + codex_pendientes + 1 < crate::chat_nuevo::MAX_SESIONES
                        && disponibles_para_chat > 0
                        && if corrige { anterior.is_none() } else { terminados.len() < total_pasos },
                ).para_correccion(corrige));
                if let Some(chat) = &chat {
                    sesiones_codex += 1;
                    if chat.anterior.is_some() {
                        invocaciones += 1;
                    }
                }
                let instrucciones_sesion;
                let instr = if let Some((_, fase)) = &fase {
                    relevo.marcar_notas_heredadas();
                    if relevo.tiene_notas() {
                        if let Err(e) = guardar_relevo(&relevo) {
                            return fallo_checkpoint(format!("No se pudo guardar el relevo antes de iniciar: {e}"), invocaciones - 1);
                        }
                    }
                    crate::relevo_fase::preparar_sesion(fase.ruta());
                    let relevo_anterior = relevo.para_prompt();
                    let sesion = if corrige {
                        correccion::Sesion::Correccion { detalle: &detalle_correccion }
                    } else if ciclo == 0 && !reparar_pruebas && ajuste.is_none() && anterior.is_none()
                        && hay_trabajo_previo && relevo.tiene_notas() {
                        correccion::Sesion::Retomada
                    } else { correccion::Sesion::Construccion };
                    instrucciones_sesion = format!("{}{}",
                        sesion.armar(instr, &asig.agent, chat.is_some(), fase.ruta(), &fase.base_commit, &manifiesto.authorized_files),
                        relevo_anterior.as_deref().unwrap_or_default());
                    &instrucciones_sesion
                } else {
                    instr
                };
                #[cfg(test)]
                crate::banco_caidas::abortar_en("implementando");
                let salida = if corrige && fase.is_some() {
                    proveedor.implementar_correccion(asig, &manifiesto.objective, instr, ciclo, chat.as_ref())
                } else {
                    proveedor.implementar_sesion(asig, &manifiesto.objective, instr, ciclo, chat.as_ref())
                };
                let mut notas_validas = false;
                if let Some((_, fase)) = &fase {
                    notas_validas = relevo.capturar(fase.ruta(), Some(&asig.agent));
                    let archivos = crate::safe_git::archivos_modificados(fase.ruta()).unwrap_or_default();
                    let fallo = match &salida {
                        Err(e) if crate::cuota_espera::es_error(e) => Some(crate::cuota_espera::MOTIVO_CUOTA_AGOTADA),
                        Err(_) => Some("IMPLEMENTER_FAILED"),
                        Ok(s) if s.exit_code != 0 => Some("IMPLEMENTER_NONZERO_EXIT"),
                        Ok(_) => None,
                    };
                    relevo.observar(&archivos, fallo);
                    let _ = guardar_relevo(&relevo);
                }
                let salida = salida.and_then(|s| {
                    if chat.as_ref().is_some_and(crate::chat_nuevo::Sesion::cierre_pedido) {
                        proveedor.verificar_continuacion()?;
                    }
                    Ok(s)
                });
                let salida = match salida {
                    Ok(s) => s,
                    Err(e) => {
                        let pregunta = crate::cerebro::preguntas::es_error(&e);
                        let cuota = crate::cuota_espera::es_error(&e);
                        return ResultadoMisionS0 {
                            status: if pregunta { "BLOCKED" } else { "FAILED" }.into(),
                            reason: if pregunta {
                                crate::cerebro::preguntas::MOTIVO
                            } else if cuota {
                                crate::cuota_espera::MOTIVO_CUOTA_AGOTADA
                            } else {
                                "IMPLEMENTER_FAILED"
                            }.into(),
                            cycles: ciclo + 1,
                            provider_invocations: invocaciones,
                            changed_files: archivos_acumulados.into_iter().collect(),
                            audit_verdict: None,
                            error: Some(e),
                            test_output: None,
                            failed_test_output: None,
                            pruebas_autorizadas: vec![],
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
                        failed_test_output: None,
                        pruebas_autorizadas: vec![],
                    };
                }

                let siguiente = chat.as_ref().filter(|chat| notas_validas && chat.cierre_pedido())
                    .and_then(|chat| {
                        let (data, _) = datos_relevo?;
                        let repo = fase.as_ref()?.1.ruta();
                        let nuevos = crate::chat_nuevo::terminados(repo, total_pasos);
                        let continua = if corrige {
                            !salida.archivos_modificados.is_empty() && crate::chat_nuevo::correccion_pendiente(repo)
                        } else {
                            nuevos.len() < total_pasos && nuevos.is_superset(&terminados)
                                && (nuevos != terminados || !salida.archivos_modificados.is_empty())
                        };
                        if !continua
                            || !proveedor.hay_presupuesto_para_auditar(disponibles_para_chat)
                            || !crate::chat_nuevo::activo(data)
                            || !crate::chat_nuevo::objetivo_permite(data, manifiesto.turno.objetivo_id.as_deref())
                        {
                            return None;
                        }
                        terminados = nuevos;
                        Some(chat.reanudacion())
                    });
                if salida.archivos_modificados.is_empty() && anterior.is_none() && siguiente.is_none()
                    && !reparar_pruebas && ((ciclo == 0 && !hay_trabajo_previo) || (ciclo > 0 && hallazgos_reparacion.iter().any(|h| {
                        h.file.trim().is_empty() || dueno_de_archivo(&manifiesto.assignments, &h.file) == Some(asig.id.as_str())
                    })))
                {
                    let reparando = ciclo > 0 || reparar_pruebas;
                    let detalle = hallazgos_reparacion.iter().rev()
                        .find(|h| h.file.trim().is_empty() || dueno_de_archivo(&manifiesto.assignments, &h.file) == Some(asig.id.as_str()))
                        .map(|h| if h.file.trim().is_empty() { h.message.clone() }
                            else { format!("{}: {}", h.file, h.message) }).unwrap_or_default();
                    let mensaje = if reparando { reparacion::motivo(&detalle) }
                        else if archivos_acumulados.is_empty() {
                            format!("El implementador {} ({}) terminó sin modificar archivos", asig.agent, asig.id)
                        } else { format!("El implementador {} ({}) no agregó cambios en este intento", asig.agent, asig.id) };
                    let mensaje = match proveedor.aviso_sin_cambios() {
                        Some(aviso) => format!("{mensaje}. {aviso}"),
                        None => mensaje,
                    };
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: if reparando { "REPAIR_NO_CHANGES" } else { "IMPLEMENTER_NO_CHANGES" }.into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: archivos_acumulados.into_iter().collect(),
                        audit_verdict: None,
                        error: Some(mensaje),
                        test_output: None,
                        failed_test_output: None,
                        pruebas_autorizadas: vec![],
                    };
                }

                cambios_ciclo |= !salida.archivos_modificados.is_empty();
                let scope = auditar_alcance(&salida.archivos_modificados, &asig.write_scope);
                if !scope.ok {
                    violacion_alcance = Some(format!(
                        "Violación de alcance de {}: {:?}",
                        asig.agent, scope.violations
                    ));
                    break;
                }
                archivos_acumulados.extend(salida.archivos_modificados);
                let Some(reanudacion) = siguiente else { break; };
                anterior = Some(reanudacion);
            }
            if violacion_alcance.is_some() { break; }
        }

        let mut lista_archivos: Vec<String> = archivos_acumulados.iter().cloned().collect();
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
                failed_test_output: None,
                pruebas_autorizadas: vec![],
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
                failed_test_output: None,
                pruebas_autorizadas: vec![],
            };
        }

        // La preparación puede generar locks; el checkpoint debe incluirlos.
        match proveedor.preparar_pruebas() {
            Ok(archivos) => {
                archivos_acumulados.extend(archivos);
                lista_archivos = archivos_acumulados.iter().cloned().collect();
            }
            Err(e) => return ResultadoMisionS0 {
                status: "FAILED".into(), reason: "PREPARACION_FALLIDA".into(),
                cycles: ciclo + 1, provider_invocations: invocaciones,
                changed_files: lista_archivos, audit_verdict: None, error: Some(e),
                test_output: None, failed_test_output: None, pruebas_autorizadas: vec![],
            },
        }
        // 3. Pruebas aisladas
        if let Some((ruta, fase)) = &fase {
            if let Err(e) = crate::fase_silencio::guardar_con_instalacion(ruta, fase, &manifiesto, ciclo, &plan, proveedor.archivos_instalacion()) {
                return fallo_checkpoint(e, invocaciones);
            }
        }
        #[cfg(test)]
        crate::banco_caidas::abortar_en("pruebas");
        let (pruebas, no_ejecutables) = match proveedor.correr_pruebas(&lista_archivos) {
            Ok(p) => (p, false),
            Err(e) if fase.is_none() || ["AUDITOR_DIFF_UNAVAILABLE:", "CANDIDATE_BASE_", "CANDIDATE_CHANGED_DURING_TESTS",
                "MODULOS_", "SECRETO_", "RUN_CANCELLED", "PREPARACION_"]
                .iter().any(|prefijo| e.starts_with(prefijo))
                || e.contains("TERMINATION_UNCONFIRMED") || e.contains("SILENCIO:") => {
                let sin_diff = e.starts_with("AUDITOR_DIFF_UNAVAILABLE:");
                return ResultadoMisionS0 {
                    status: if sin_diff { "BLOCKED" } else { "FAILED" }.into(),
                    reason: if sin_diff {
                        "AUDIT_UNPARSEABLE"
                    } else if e.starts_with("PREPARACION_") {
                        "PREPARACION_FALLIDA"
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
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
                };
            }
            Err(e) => {
                // Algunas pruebas fallan antes de registrar la huella en el proveedor.
                if let Some((ruta, fase)) = &fase {
                    match crate::fase_silencio::cargar(ruta, fase, &manifiesto) {
                        Ok(Some(_)) => {}
                        Ok(None) => return fallo_checkpoint("Falta el candidato registrado antes de las pruebas".into(), invocaciones),
                        Err(error) => return fallo_checkpoint(error, invocaciones),
                    }
                }
                (ResultadoPruebasAisladas {
                    ok: false, passed: 0, failed: 0,
                    output: format!("{PREFIJO_PRUEBAS_NO_EJECUTABLES}{}", crate::secretos::redactar(&e)),
                }, true)
            }
        };

        if !pruebas.ok && !no_ejecutables {
            if fase.is_some() {
                relevo.observar(&lista_archivos, Some(FALLO_PRUEBAS));
                let _ = guardar_relevo(&relevo);
            }
            let salida = salida_fallida(&pruebas.output);
            if reparar_pruebas && (!cambios_ciclo || ultima_salida_fallida.as_deref().is_some_and(|antes| reparacion::normalizar(antes) == reparacion::normalizar(&salida))) {
                return ResultadoMisionS0 {
                    status: "BLOCKED".into(), reason: if cambios_ciclo { "REPAIR_REPEATED_CAUSE" } else { "REPAIR_NO_CHANGES" }.into(),
                    cycles: ciclo + 1, provider_invocations: invocaciones, changed_files: lista_archivos,
                    audit_verdict: None, error: Some(if cambios_ciclo { reparacion::criterio_imposible(&salida) } else { reparacion::motivo(&salida) }),
                    test_output: Some(salida), failed_test_output: None, pruebas_autorizadas: vec![],
                };
            }
            if !pruebas.output.trim().is_empty()
                && ciclo < max_repairs && presupuesto - invocaciones > manifiesto.assignments.len() as u32
            {
                let nuevas = crate::alcance_pruebas::extraer_pruebas_fallidas(
                    &pruebas.output,
                    std::path::Path::new(&manifiesto.project.repo),
                    &manifiesto.authorized_files,
                    &[],
                );
                if !nuevas.is_empty() {
                    for ruta in &nuevas {
                        manifiesto.authorized_files.push(ruta.clone());
                        if !pruebas_autorizadas.contains(ruta) {
                            pruebas_autorizadas.push(ruta.clone());
                        }
                        for asig in &mut manifiesto.assignments {
                            if !asig.write_scope.contains(ruta) {
                                asig.write_scope.push(ruta.clone());
                            }
                        }
                    }
                    proveedor.ampliar_alcance_pruebas(&nuevas);
                }
                *ultima_salida_fallida = Some(salida);
                reparar_pruebas = true;
                objetivos_ciclo = manifiesto.assignments.iter().map(|a| a.id.clone()).collect();
                continue;
            }
            return ResultadoMisionS0 {
                status: "FAILED".into(), reason: FALLO_PRUEBAS.into(),
                cycles: ciclo + 1, provider_invocations: invocaciones, changed_files: lista_archivos,
                audit_verdict: None, error: Some(MOTIVO_FALLO_PRUEBAS.into()),
                test_output: Some(salida),
                failed_test_output: None,
                pruebas_autorizadas: vec![],
            };
        }

        // 4. Auditor independiente
        let mut disponibles = presupuesto - invocaciones;
        #[cfg(test)]
        crate::banco_caidas::abortar_en("auditando");
        let aud = proveedor.auditar_con_presupuesto(&lista_archivos, &pruebas, ciclo, &mut disponibles);
        invocaciones = presupuesto - disponibles;
        if fase.is_some() {
            let (hallazgos, fallo) = match &aud {
                Ok(a) => {
                    let fallo = bloqueo_de_lotes(a).map(|(codigo, _)| codigo).or(match a.verdict {
                        VeredictoAuditoria::Pass => None,
                        VeredictoAuditoria::Repair => Some("AUDITOR_REPAIR"),
                        VeredictoAuditoria::Block => Some("AUDITOR_BLOCK"),
                    });
                    ((!a.findings.is_empty()).then(|| resumir_hallazgos(&a.findings)), fallo)
                }
                Err(_) => (None, Some("AUDIT_INCOMPLETE")),
            };
            relevo.hallazgos(hallazgos.as_deref());
            relevo.observar(&lista_archivos, fallo);
            let _ = guardar_relevo(&relevo);
        }
        if no_ejecutables {
            let (dictamen, detalle) = match aud {
                Ok(a) => match bloqueo_de_lotes(&a) {
                    Some((_, mensaje)) => (None, mensaje),
                    None => {
                        let dictamen = format!("{:?}", a.verdict).to_ascii_uppercase();
                        (Some(a.verdict), format!("{dictamen}. {}", resumir_hallazgos(&a.findings)))
                    }
                },
                Err(e) => (None, format!("sin dictamen. {}", crate::secretos::redactar(&e))),
            };
            return ResultadoMisionS0 {
                status: "BLOCKED".into(), reason: "TESTS_NOT_EXECUTABLE".into(),
                cycles: ciclo + 1, provider_invocations: invocaciones, changed_files: lista_archivos,
                audit_verdict: dictamen, error: Some(format!("{}\nAuditoría: {detalle}", pruebas.output)),
                test_output: Some(pruebas.output),
                failed_test_output: None,
                pruebas_autorizadas: vec![],
            };
        }
        let aud = match aud {
            Ok(a) => a,
            Err(e) => {
                let cuota = crate::cuota_espera::es_error(&e);
                return ResultadoMisionS0 {
                    status: if cuota { "FAILED" } else { "AUDIT_INCOMPLETE" }.into(),
                    reason: if cuota { crate::cuota_espera::MOTIVO_CUOTA_AGOTADA } else { "AUDIT_INCOMPLETE" }.into(),
                    cycles: ciclo + 1,
                    provider_invocations: invocaciones,
                    changed_files: lista_archivos,
                    audit_verdict: None,
                    error: Some(e),
                    test_output: Some(pruebas.output),
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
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
                failed_test_output: None,
                pruebas_autorizadas: vec![],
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
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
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
                    failed_test_output: None,
                    pruebas_autorizadas: vec![],
                };
            }
            VeredictoAuditoria::Repair => {
                if aud.findings.iter().any(|h| crate::arranque_proyecto::fallo_arranque_motor(&h.message)) {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(), reason: "AUDITOR_BLOCK".into(),
                        cycles: ciclo + 1, provider_invocations: invocaciones,
                        changed_files: lista_archivos, audit_verdict: Some(VeredictoAuditoria::Block),
                        error: Some(crate::secretos::redactar(&resumir_hallazgos(&aud.findings))),
                        test_output: Some(pruebas.output), failed_test_output: None, pruebas_autorizadas: vec![],
                    };
                }
                // Si todas las pruebas pasan y solo hay hallazgos low/medium (sin high ni unknown), aprobar sin bucle de reparación.
                if pruebas.ok && pruebas.failed == 0 && !aud.findings.is_empty()
                    && aud.findings.iter().all(|h| matches!(h.severity.as_deref(), Some("low" | "medium")))
                {
                    return ResultadoMisionS0 {
                        status: "VERIFIED".into(), reason: "AUDITOR_PASS".into(), cycles: ciclo + 1,
                        provider_invocations: invocaciones, changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Pass), error: None,
                        test_output: Some(pruebas.output), failed_test_output: None, pruebas_autorizadas: vec![],
                    };
                }
                if reparacion::mismos_hallazgos(&hallazgos_reparacion, &aud.findings) {
                    return reparacion::detener(ciclo, invocaciones, lista_archivos, &aud.findings, pruebas.output);
                }
                reparar_pruebas = false;
                hallazgos_reparacion = aud.findings.into_iter()
                    .filter(|h| !h.message.trim().is_empty()).collect();
                if hallazgos_reparacion.is_empty() {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(), reason: "AUDIT_UNPARSEABLE".into(), cycles: ciclo + 1,
                        provider_invocations: invocaciones, changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Repair),
                        error: Some("El auditor pidió REPAIR sin hallazgos concretos. Se requiere revisión del operador.".into()),
                        test_output: Some(pruebas.output), failed_test_output: None, pruebas_autorizadas: vec![],
                    };
                }
                if ciclo >= max_repairs {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(), reason: "MAX_REPAIRS_EXCEEDED".into(), cycles: ciclo + 1,
                        provider_invocations: invocaciones, changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Repair),
                        error: Some(format!("Se alcanzó el límite máximo de reparaciones. {}", resumir_hallazgos(&hallazgos_reparacion))),
                        test_output: Some(pruebas.output), failed_test_output: None, pruebas_autorizadas: vec![],
                    };
                }
                let duenos: BTreeSet<_> = hallazgos_reparacion.iter()
                    .filter_map(|h| dueno_de_archivo(&manifiesto.assignments, &h.file)).collect();
                if duenos.is_empty() && !hallazgos_reparacion.iter().any(|h| h.file.trim().is_empty()) {
                    return ResultadoMisionS0 {
                        status: "BLOCKED".into(),
                        reason: "FINDING_OUT_OF_SCOPE".into(),
                        cycles: ciclo + 1,
                        provider_invocations: invocaciones,
                        changed_files: lista_archivos,
                        audit_verdict: Some(VeredictoAuditoria::Block),
                        error: Some(format!("Hallazgo fuera de alcance: {}", resumir_hallazgos(&hallazgos_reparacion))),
                        test_output: None,
                        failed_test_output: None,
                        pruebas_autorizadas: vec![],
                    };
                }
                objetivos_ciclo = manifiesto.assignments.iter()
                    .filter(|a| duenos.is_empty() || duenos.contains(a.id.as_str()))
                    .map(|a| a.id.clone()).collect();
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
        failed_test_output: None,
        pruebas_autorizadas: vec![],
    }
}

#[cfg(test)]
mod tests;
