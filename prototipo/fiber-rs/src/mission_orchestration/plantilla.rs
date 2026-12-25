use super::*;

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

