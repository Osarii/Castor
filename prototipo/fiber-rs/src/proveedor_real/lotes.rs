use super::{HallazgoAuditor, RespuestaAuditor, VeredictoAuditoria, MAX_DIFF_AUDITOR_CHARS};
use crate::evidence::DiffArchivo;

pub(super) const MAX_LOTES_AUDITOR: usize = 4;

pub(super) fn partir(diffs: &[DiffArchivo]) -> Result<Vec<String>, RespuestaAuditor> {
    let total: usize = diffs.iter().map(|d| d.patch.chars().count()).sum();
    let bloqueo = |motivo: String| RespuestaAuditor {
        verdict: VeredictoAuditoria::Block,
        findings: vec![HallazgoAuditor {
            file: String::new(), severity: Some("high".into()),
            message: format!("AUDIT_DIFF_TRUNCADO: {total} caracteres en {} archivos; {motivo}; no se puede aprobar.", diffs.len()),
        }],
    };
    let mut lotes = Vec::new();
    let mut lote = String::new();
    let mut caracteres = 0;
    for d in diffs {
        let cantidad = d.patch.chars().count();
        if d.truncated || cantidad > MAX_DIFF_AUDITOR_CHARS {
            return Err(bloqueo(format!("el parche de {} tiene {cantidad} caracteres y {}", d.path,
                if d.truncated { "ya viene truncado".to_string() } else { format!("supera el límite por archivo de {MAX_DIFF_AUDITOR_CHARS}") })));
        }
        let separador = usize::from(!lote.is_empty());
        if caracteres + separador + cantidad > MAX_DIFF_AUDITOR_CHARS {
            lotes.push(std::mem::take(&mut lote));
            caracteres = 0;
        }
        if !lote.is_empty() { lote.push('\n'); caracteres += 1; }
        lote.push_str(&d.patch);
        caracteres += cantidad;
    }
    if !lote.is_empty() || lotes.is_empty() { lotes.push(lote); }
    if lotes.len() > MAX_LOTES_AUDITOR {
        return Err(bloqueo(format!("se necesitan {} lotes y el máximo es {MAX_LOTES_AUDITOR}", lotes.len())));
    }
    Ok(lotes)
}

pub(super) fn combinar(acumulado: &mut RespuestaAuditor, parte: RespuestaAuditor) {
    acumulado.verdict = match (acumulado.verdict, parte.verdict) {
        (VeredictoAuditoria::Block, _) | (_, VeredictoAuditoria::Block) => VeredictoAuditoria::Block,
        (VeredictoAuditoria::Repair, _) | (_, VeredictoAuditoria::Repair) => VeredictoAuditoria::Repair,
        _ => VeredictoAuditoria::Pass,
    };
    acumulado.findings.extend(parte.findings);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn diff(path: &str, caracteres: usize) -> DiffArchivo {
        DiffArchivo { path: path.into(), patch: "ñ".repeat(caracteres), added_lines: 0, removed_lines: 0, truncated: false }
    }
    #[test]
    fn conserva_archivos_enteros_y_cuenta_caracteres_y_separadores() {
        let partes = partir(&[diff("a", 20_000), diff("b", 19_999), diff("c", 30_000), diff("d", 10)]).unwrap();
        assert_eq!(partes.len(), 2);
        assert_eq!(partes[0].chars().count(), 40_000);
        assert_eq!(partes[1].chars().count(), 30_011);
        assert!(partir(&[diff("a", 40_000)]).is_ok());
    }
    #[test]
    fn bloquea_archivo_enorme_truncado_y_exceso_de_lotes() {
        let enorme = partir(&[diff("index.html", 40_001)]).unwrap_err();
        assert_eq!(enorme.verdict, VeredictoAuditoria::Block);
        assert!(enorme.findings[0].message.starts_with("AUDIT_DIFF_TRUNCADO:"));
        assert!(enorme.findings[0].message.contains("40001 caracteres en 1 archivos"));
        let mut truncado = diff("a", 1); truncado.truncated = true;
        assert!(partir(&[truncado]).unwrap_err().findings[0].message.contains("ya viene truncado"));
        assert!(partir(&vec![diff("a", 40_000); 4]).is_ok());
        assert!(partir(&vec![diff("a", 40_000); 5]).unwrap_err().findings[0].message.contains("5 lotes"));
    }
    #[test]
    fn combina_todos_los_veredictos_y_hallazgos() {
        for (primero, segundo, esperado) in [
            (VeredictoAuditoria::Pass, VeredictoAuditoria::Pass, VeredictoAuditoria::Pass),
            (VeredictoAuditoria::Repair, VeredictoAuditoria::Pass, VeredictoAuditoria::Repair),
            (VeredictoAuditoria::Pass, VeredictoAuditoria::Repair, VeredictoAuditoria::Repair),
            (VeredictoAuditoria::Repair, VeredictoAuditoria::Block, VeredictoAuditoria::Block),
            (VeredictoAuditoria::Block, VeredictoAuditoria::Pass, VeredictoAuditoria::Block),
        ] {
            let mut respuesta = RespuestaAuditor { verdict: primero, findings: vec![] };
            combinar(&mut respuesta, RespuestaAuditor { verdict: segundo, findings: vec![HallazgoAuditor {
                file: "a".into(), message: "hallazgo".into(), severity: Some("high".into()),
            }] });
            assert_eq!(respuesta.verdict, esperado);
            assert_eq!(respuesta.findings.len(), 1);
        }
    }
}
