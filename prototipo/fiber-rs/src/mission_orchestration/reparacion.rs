pub(super) fn criterio_imposible(detalle: &str) -> String {
    let causa = if detalle.contains("EADDRINUSE") {
        "Las pruebas intentaron abrir un puerto y el entorno no lo permitió".into()
    } else { motivo(detalle).trim_start_matches("La reparación no cambió nada: el problema sigue. ").to_string() };
    format!("La reparación repite el mismo fallo: {causa}")
}

pub(super) fn normalizar(detalle: &str) -> String {
    let lineas: Vec<_> = detalle.lines().filter(|l| {
        l.contains("error") || l.contains("Error") || l.contains("(fail)") || l.contains("FAILED")
            || l.contains(".test.") || l.contains(".spec.") || l.contains("EADDRINUSE")
    }).collect();
    let texto = if lineas.is_empty() { detalle.to_string() } else { lineas.join(" ") };
    let palabras = texto.split_whitespace().filter(|p| !p.ends_with("ms]")).map(|p| {
        let limpio = p.trim_matches(|c: char| matches!(c, '(' | ')' | ',' | '\'' | '"' | '`')).replace('\\', "/");
        let p = limpio.as_str();
        let p = p.split(':').take_while(|s| !s.chars().all(|c| c.is_ascii_digit())).collect::<Vec<_>>().join(":");
        if p.starts_with('/') || p.as_bytes().get(1) == Some(&b':') {
            for raiz in ["/tests/", "/src/", "/test/"] {
                if let Some((_, relativa)) = p.split_once(raiz) { return format!("{}{relativa}", &raiz[1..]); }
            }
            p.rsplit('/').next().unwrap_or(&p).to_string()
        } else { p }
    }).collect::<Vec<_>>();
    let codigos: std::collections::BTreeSet<_> = palabras.iter().map(|p| p.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|p| p.len() >= 5 && p.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
            && (*p != "FAILED")).collect();
    let archivos: std::collections::BTreeSet<_> = palabras.iter().filter(|p| {
        [".ts", ".tsx", ".js", ".jsx", ".rs", ".py", ".json", ".lock"].iter().any(|ext| p.ends_with(ext))
    }).collect();
    if !codigos.is_empty() && !archivos.is_empty() { format!("{codigos:?}|{archivos:?}") }
    else { palabras.join(" ") }
}

pub(super) fn mismos_hallazgos(antes: &[super::HallazgoAuditor], despues: &[super::HallazgoAuditor]) -> bool {
    let claves = |hs: &[super::HallazgoAuditor]| hs.iter().map(|h| (normalizar(&h.file), normalizar(&h.message))).collect::<std::collections::BTreeSet<_>>();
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
    fn firma_ignora_lineas_y_rutas_temporales_pero_conserva_codigo_y_archivo() {
        let a = "error: EADDRINUSE /private/tmp/copia-uno/tests/arranque.test.ts:12:9";
        let b = "error: EADDRINUSE /private/tmp/copia-dos/tests/arranque.test.ts:93:2";
        assert_eq!(super::normalizar(a), super::normalizar(b));
        assert_ne!(super::normalizar(a), super::normalizar(&b.replace("EADDRINUSE", "EACCES")));
        assert_ne!(super::normalizar(a), super::normalizar(&b.replace("arranque.test", "otra.test")));
    }

    #[test]
    fn resume_lock_y_conserva_el_limite_con_unicode() {
        assert_eq!(motivo("bun.lock: InvalidLockfile: packages vacío"),
            "La reparación no cambió nada: el problema sigue. bun.lock no permite instalar las dependencias del proyecto.");
        assert_eq!(motivo(&"á".repeat(300)).chars().count(), 200);
        assert!(motivo("bun test\n(fail) rechaza tickets vacíos\n1 pass\n1 fail").contains("rechaza tickets vacíos"));
        assert_eq!(motivo("bun test\n(fail) rechaza tickets vacíos\n[10ms]"), motivo("bun test\n(fail) rechaza tickets vacíos\n[30ms]"));
    }
}
