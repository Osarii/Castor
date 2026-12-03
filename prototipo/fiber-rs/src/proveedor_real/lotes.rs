use super::{HallazgoAuditor, RespuestaAuditor, VeredictoAuditoria, MAX_DIFF_AUDITOR_CHARS};
use crate::evidence::DiffArchivo;

pub(super) const MAX_LOTES_AUDITOR: u32 = 8;

pub(super) fn partir(
    diffs: &[DiffArchivo],
    disponibles: u32,
) -> Result<Vec<String>, RespuestaAuditor> {
    let mut tamanos: Vec<_> = diffs
        .iter()
        .map(|d| (d.patch.chars().count(), &d.path))
        .collect();
    let bloqueo = |codigo: &str, motivo: String| RespuestaAuditor {
        verdict: VeredictoAuditoria::Block,
        findings: vec![HallazgoAuditor {
            file: String::new(),
            severity: Some("high".into()),
            message: format!("{codigo}: {motivo}"),
        }],
    };
    let mut lotes = vec![String::new()];
    let mut caracteres = 0;
    let mut agregar = |parte: &str| {
        let cantidad = parte.chars().count();
        let lote = lotes.last_mut().unwrap();
        let separador = usize::from(!lote.is_empty());
        if caracteres + separador + cantidad > MAX_DIFF_AUDITOR_CHARS {
            lotes.push(parte.to_owned());
            caracteres = cantidad;
        } else {
            if separador != 0 {
                lote.push('\n');
            }
            lote.push_str(parte);
            caracteres += separador + cantidad;
        }
    };

    for (diff, &(cantidad, _)) in diffs.iter().zip(&tamanos) {
        let fallo = |motivo: &str| {
            bloqueo(
                "AUDIT_DIFF_TRUNCADO",
                format!(
                    "{} ({cantidad} caracteres): {motivo}. Divide la fase y vuelve a ejecutarla.",
                    diff.path
                ),
            )
        };
        if diff.truncated {
            return Err(fallo("el parche ya viene truncado"));
        }
        if cantidad <= MAX_DIFF_AUDITOR_CHARS {
            agregar(&diff.patch);
            continue;
        }
        let mut hunks = diff
            .patch
            .match_indices("\n@@ ")
            .map(|(i, _)| i + 1)
            .peekable();
        let Some(&primero) = hunks.peek() else {
            return Err(fallo("el parche excede el límite y carece de hunks Git"));
        };
        let cabecera = &diff.patch[..primero];
        while let Some(inicio) = hunks.next() {
            let hunk = &diff.patch[inicio..hunks.peek().copied().unwrap_or(diff.patch.len())];
            if cabecera.chars().count() + hunk.chars().count() <= MAX_DIFF_AUDITOR_CHARS {
                agregar(&format!("{cabecera}{hunk}"));
                continue;
            }
            // Git puede producir un único hunk enorme (por ejemplo al crear un archivo).
            let (rango, mut cuerpo) = hunk
                .split_once('\n')
                .ok_or_else(|| fallo("hunk Git sin cuerpo"))?;
            let mut offset = 0;
            while !cuerpo.is_empty() {
                let contexto = format!(
                    "{cabecera}{rango}\n[Fragmento del hunk desde el byte {offset} de su cuerpo]\n"
                );
                let cupo = MAX_DIFF_AUDITOR_CHARS
                    .checked_sub(contexto.chars().count())
                    .filter(|&n| n > 0)
                    .ok_or_else(|| fallo("la cabecera del hunk excede el límite"))?;
                let mut corte = cuerpo
                    .char_indices()
                    .nth(cupo)
                    .map_or(cuerpo.len(), |(i, _)| i);
                if corte < cuerpo.len() {
                    if let Some(salto) = cuerpo[..corte].rfind('\n') {
                        corte = salto + 1;
                    }
                }
                agregar(&format!("{contexto}{}", &cuerpo[..corte]));
                offset += corte;
                cuerpo = &cuerpo[corte..];
            }
        }
    }

    let necesarios = lotes.len();
    if necesarios > MAX_LOTES_AUDITOR as usize || necesarios > disponibles as usize {
        tamanos.sort_by(|a, b| b.0.cmp(&a.0));
        let mayores = tamanos
            .iter()
            .take(3)
            .map(|(n, ruta)| format!("{ruta} ({n} caracteres)"))
            .collect::<Vec<_>>()
            .join(", ");
        let reserva =
            format!("quedan {disponibles} invocaciones reservadas (max_provider_invocations)");
        let (codigo, limite, accion) = if necesarios > MAX_LOTES_AUDITOR as usize {
            let mut limite = format!("el máximo es {MAX_LOTES_AUDITOR}");
            if necesarios > disponibles as usize {
                limite.push_str(&format!(" y {reserva}"));
            }
            ("AUDIT_DIFF_TRUNCADO", limite, "Divide la fase")
        } else {
            (
                "AUDIT_BUDGET_EXHAUSTED",
                reserva,
                "Divide la fase o reserva más invocaciones",
            )
        };
        return Err(bloqueo(codigo, format!("se necesitan {necesarios} lotes y {limite}. {accion}. Archivos más grandes: {mayores}.")));
    }
    Ok(lotes)
}

pub(super) fn combinar(acumulado: &mut RespuestaAuditor, parte: RespuestaAuditor) {
    acumulado.verdict = match (acumulado.verdict, parte.verdict) {
        (VeredictoAuditoria::Block, _) | (_, VeredictoAuditoria::Block) => {
            VeredictoAuditoria::Block
        }
        (VeredictoAuditoria::Repair, _) | (_, VeredictoAuditoria::Repair) => {
            VeredictoAuditoria::Repair
        }
        _ => VeredictoAuditoria::Pass,
    };
    acumulado.findings.extend(parte.findings);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn diff(path: &str, caracteres: usize) -> DiffArchivo {
        DiffArchivo {
            path: path.into(),
            patch: "ñ".repeat(caracteres),
            added_lines: 0,
            removed_lines: 0,
            truncated: false,
        }
    }
    #[test]
    fn conserva_archivos_enteros_y_cuenta_caracteres_y_separadores() {
        let partes = partir(
            &[
                diff("a", 20_000),
                diff("b", 19_999),
                diff("c", 30_000),
                diff("d", 10),
            ],
            8,
        )
        .unwrap();
        assert_eq!(partes.len(), 2);
        assert_eq!(partes[0].chars().count(), 40_000);
        assert_eq!(partes[1].chars().count(), 30_011);
        assert!(partir(&[diff("a", 40_000)], 8).is_ok());
    }

    #[test]
    fn reparte_hunks_con_su_cabecera_y_conserva_todo_el_cuerpo() {
        let cabecera = "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n";
        let hunks = (1..=4)
            .map(|i| format!("@@ -{i} +{i} @@\n+{}\n", "ñ".repeat(30_000)))
            .collect::<Vec<_>>();
        let d = DiffArchivo {
            patch: format!("{cabecera}{}", hunks.concat()),
            ..diff("a.rs", 0)
        };
        let lotes = partir(&[d], 8).unwrap();
        assert_eq!(lotes.len(), 4);
        for (lote, hunk) in lotes.iter().zip(&hunks) {
            assert_eq!(lote, &format!("{cabecera}{hunk}"));
        }
        let cuerpo = format!("+{}\n+última línea\n", "ñ".repeat(120_000));
        let d = DiffArchivo {
            patch: format!("{cabecera}@@ -0,0 +1,2 @@\n{cuerpo}"),
            ..diff("a.rs", 0)
        };
        let lotes = partir(&[d], 8).unwrap();
        assert_eq!(lotes.len(), 4);
        let recuperado: String = lotes
            .iter()
            .map(|lote| {
                assert!(lote.starts_with(cabecera));
                assert!(lote.chars().count() <= MAX_DIFF_AUDITOR_CHARS);
                lote.split_once("de su cuerpo]\n").unwrap().1
            })
            .collect();
        assert_eq!(recuperado, cuerpo);
    }

    #[test]
    fn bloquea_parches_incompletos_y_exceso_de_lotes_con_accion() {
        let mut truncado = diff("a.rs", 1);
        truncado.truncated = true;
        assert!(partir(&[truncado], 8).unwrap_err().findings[0]
            .message
            .contains("ya viene truncado"));
        let diffs: Vec<_> = (0..20)
            .map(|i| diff(&format!("src/{i}.rs"), 30_000 + i))
            .collect();
        assert!(partir(&diffs[..8], 8).is_ok());
        let bloqueo = partir(&diffs, 20).unwrap_err();
        assert_eq!(bloqueo.verdict, VeredictoAuditoria::Block);
        let mensaje = &bloqueo.findings[0].message;
        for detalle in [
            "20 lotes",
            "máximo es 8",
            "Divide la fase",
            "src/19.rs (30019 caracteres)",
        ] {
            assert!(mensaje.contains(detalle), "{mensaje}");
        }
        let presupuesto = partir(&diffs[..2], 1).unwrap_err();
        let mensaje = &presupuesto.findings[0].message;
        for detalle in [
            "AUDIT_BUDGET_EXHAUSTED",
            "2 lotes",
            "queda",
            "max_provider_invocations",
        ] {
            assert!(mensaje.contains(detalle), "{mensaje}");
        }
    }
    #[test]
    fn combina_todos_los_veredictos_y_hallazgos() {
        for (primero, segundo, esperado) in [
            (
                VeredictoAuditoria::Pass,
                VeredictoAuditoria::Pass,
                VeredictoAuditoria::Pass,
            ),
            (
                VeredictoAuditoria::Repair,
                VeredictoAuditoria::Pass,
                VeredictoAuditoria::Repair,
            ),
            (
                VeredictoAuditoria::Pass,
                VeredictoAuditoria::Repair,
                VeredictoAuditoria::Repair,
            ),
            (
                VeredictoAuditoria::Repair,
                VeredictoAuditoria::Block,
                VeredictoAuditoria::Block,
            ),
            (
                VeredictoAuditoria::Block,
                VeredictoAuditoria::Pass,
                VeredictoAuditoria::Block,
            ),
        ] {
            let mut respuesta = RespuestaAuditor {
                verdict: primero,
                findings: vec![],
            };
            combinar(
                &mut respuesta,
                RespuestaAuditor {
                    verdict: segundo,
                    findings: vec![HallazgoAuditor {
                        file: "a".into(),
                        message: "hallazgo".into(),
                        severity: Some("high".into()),
                    }],
                },
            );
            assert_eq!(respuesta.verdict, esperado);
            assert_eq!(respuesta.findings.len(), 1);
        }
    }
}
