pub(super) fn criterio_imposible(detalle: &str) -> String {
    format!("El criterio no se puede cumplir dentro de la fase: {}", crate::secretos::redactar(detalle))
}

pub(super) fn mismos_hallazgos(antes: &[super::HallazgoAuditor], despues: &[super::HallazgoAuditor]) -> bool {
    let claves = |hs: &[super::HallazgoAuditor]| hs.iter().map(|h| (h.file.trim().to_owned(), h.message.split_whitespace().collect::<Vec<_>>().join(" "))).collect::<std::collections::BTreeSet<_>>();
    !antes.is_empty() && claves(antes) == claves(despues)
}

pub(super) fn detener(ciclo: u32, invocaciones: u32, archivos: Vec<String>, hallazgos: &[super::HallazgoAuditor], salida: String) -> super::ResultadoMisionS0 {
    super::ResultadoMisionS0 {
        status: "BLOCKED".into(), reason: "REPAIR_REPEATED_CAUSE".into(), cycles: ciclo + 1,
        provider_invocations: invocaciones, changed_files: archivos,
        audit_verdict: Some(super::VeredictoAuditoria::Block),
        error: Some(criterio_imposible(&super::resumir_hallazgos(hallazgos))),
        test_output: Some(salida), failed_test_output: None, pruebas_autorizadas: vec![],
    }
}

pub(super) fn motivo(detalle: &str) -> String {
    let detalle = crate::secretos::redactar(detalle);
    let causa = if detalle.contains("bun.lock") && (detalle.contains("InvalidLockfile")
        || detalle.contains("packages") || detalle.contains("dependencias")) {
        "bun.lock no permite instalar las dependencias del proyecto."
    } else {
        detalle.lines().rev().find(|l| l.contains("(fail)") || (l.starts_with("test ") && l.ends_with(" ... FAILED")))
            .or_else(|| detalle.lines().find(|l| l.contains("error:") || l.contains("Error:")))
            .or_else(|| detalle.lines().find(|l| !l.trim().is_empty()))
            .unwrap_or("No se resolvió el fallo anterior.")
    };
    let causa = causa.trim();
    let causa = if let Some(prueba) = causa.strip_prefix("(fail) ") {
        format!("Falló la prueba: {prueba}.")
    } else if let Some(prueba) = causa.strip_prefix("test ").and_then(|p| p.strip_suffix(" ... FAILED")) {
        format!("Falló la prueba: {prueba}.")
    } else { causa.to_string() };
    let texto = format!("La reparación no cambió nada: el problema sigue. {}", causa.split_whitespace().collect::<Vec<_>>().join(" "));
    if texto.chars().count() <= 200 { texto } else {
        format!("{}…", texto.chars().take(199).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::motivo;

    #[test]
    fn resume_lock_y_conserva_el_limite_con_unicode() {
        assert_eq!(motivo("bun.lock: InvalidLockfile: packages vacío"),
            "La reparación no cambió nada: el problema sigue. bun.lock no permite instalar las dependencias del proyecto.");
        assert_eq!(motivo(&"á".repeat(300)).chars().count(), 200);
        assert!(motivo("bun test\n(fail) rechaza tickets vacíos\n1 pass\n1 fail").contains("rechaza tickets vacíos"));
        assert_eq!(motivo("bun test\n(fail) rechaza tickets vacíos\n[10ms]"), motivo("bun test\n(fail) rechaza tickets vacíos\n[30ms]"));
    }
}
