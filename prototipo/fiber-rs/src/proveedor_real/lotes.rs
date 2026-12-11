use super::{HallazgoAuditor, RespuestaAuditor, VeredictoAuditoria, MAX_DIFF_AUDITOR_CHARS};
use crate::evidence::DiffArchivo;

pub(crate) fn tope() -> u32 {
    std::env::var("QUIMERA_MAX_LOTES_AUDITOR").ok()
        .and_then(|s| s.parse::<u32>().ok()).filter(|n| (1..=128).contains(n)).unwrap_or(32)
}

#[derive(Debug, Default)]
pub(super) struct Lote {
    pub texto: String,
    pub rutas: std::collections::BTreeSet<String>,
}

pub(super) fn incompleta(detalle: String) -> RespuestaAuditor {
    RespuestaAuditor {
        verdict: VeredictoAuditoria::Block,
        findings: vec![HallazgoAuditor {
            file: String::new(), severity: None, message: format!("AUDIT_INCOMPLETE: {detalle}"),
        }],
    }
}

pub(super) fn detalle(diffs: &[DiffArchivo], lotes: usize) -> String {
    let chars: usize = diffs.iter().map(|d| d.patch.chars().count()).sum();
    format!("{chars} caracteres en {} archivos, {lotes} lotes.", diffs.len())
}

pub(super) fn puede_leer(agente: &str, necesarios: usize, cupo: usize, anteriores: usize) -> bool {
    matches!(agente, "claude" | "codex") && necesarios > cupo && cupo > 0 && anteriores == 0
}

#[cfg(test)]
fn partir(diffs: &[DiffArchivo], disponibles: u32) -> Result<Vec<String>, RespuestaAuditor> {
    let lotes = empaquetar(diffs)?;
    let necesarios = lotes.len();
    if necesarios > 8 || necesarios > disponibles as usize {
        let mut mayores: Vec<_> = diffs.iter().map(|d| (d.patch.chars().count(), &d.path)).collect();
        mayores.sort_by(|a, b| b.0.cmp(&a.0));
        let mayores = mayores.iter().take(3).map(|(n, ruta)| format!("{ruta} ({n} caracteres)")).collect::<Vec<_>>().join(", ");
        let (codigo, motivo) = if necesarios > 8 {
            ("AUDIT_DIFF_TRUNCADO", format!("el máximo es 8. Divide la fase. {mayores}"))
        } else {
            ("AUDIT_BUDGET_EXHAUSTED", format!("quedan {disponibles} invocaciones (max_provider_invocations)"))
        };
        return Err(bloqueo(codigo, format!("se necesitan {necesarios} lotes y {motivo}")));
    }
    Ok(lotes.into_iter().map(|l| l.texto).collect())
}

fn bloqueo(codigo: &str, motivo: String) -> RespuestaAuditor {
    let mut respuesta = incompleta(motivo);
    respuesta.findings[0].message = respuesta.findings[0].message.replace("AUDIT_INCOMPLETE", codigo);
    respuesta
}

pub(super) fn empaquetar(diffs: &[DiffArchivo]) -> Result<Vec<Lote>, RespuestaAuditor> {
    let mut lotes = vec![Lote::default()];
    let mut caracteres = 0;
    let mut agregar = |diff: &DiffArchivo, parte: &str| {
        let cantidad = parte.chars().count();
        let lote = lotes.last_mut().unwrap();
        let separador = usize::from(!lote.texto.is_empty());
        if caracteres + separador + cantidad > MAX_DIFF_AUDITOR_CHARS {
            lotes.push(Lote { texto: parte.into(), rutas: Default::default() });
            caracteres = cantidad;
        } else {
            if separador != 0 {
                lote.texto.push('\n');
            }
            lote.texto.push_str(parte);
            caracteres += separador + cantidad;
        }
        if !diff.resumen { lotes.last_mut().unwrap().rutas.insert(diff.path.clone()); }
    };

    for diff in diffs {
        let cantidad = diff.patch.chars().count();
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
            agregar(diff, &diff.patch);
            continue;
        }
        if diff.resumen {
            let mut resto = diff.patch.as_str();
            while !resto.is_empty() {
                let corte = resto.char_indices().nth(MAX_DIFF_AUDITOR_CHARS).map_or(resto.len(), |(i, _)| i);
                agregar(diff, &resto[..corte]);
                resto = &resto[corte..];
            }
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
                agregar(diff, &format!("{cabecera}{hunk}"));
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
                agregar(diff, &format!("{contexto}{}", &cuerpo[..corte]));
                offset += corte;
                cuerpo = &cuerpo[corte..];
            }
        }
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
            resumen: false,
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

#[cfg(test)]
#[test]
#[ignore = "requiere el almacén local real; solo lectura"]
fn diagnostico_diffs_grandes() {
    use crate::evidence::{diff_fase_autorizado, EvidenciaCorrida, SnapshotAuditoria};
    use crate::mission::ManifiestoMision;
    use crate::objetivos_store::JsonObjetivosStore;
    use std::{fs, path::Path};

    let dir = std::env::var("QUIMERA_DIAGNOSTICO_DATOS").expect("indica el directorio fiber");
    let dir = Path::new(&dir);
    for objetivo in JsonObjetivosStore::listar_solo_lectura(dir).unwrap().into_iter().filter(|o| !o.cancelado) {
        for tarea in objetivo.tareas {
            let Some(id) = tarea.mision else { continue };
            let m: ManifiestoMision = serde_json::from_value(tarea.entrada.variantes[tarea.variante].manifiesto.clone()).unwrap();
            let ruta = dir.join("objetivos-resultados").join(format!("{id}.json"));
            let e: EvidenciaCorrida = serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap();
            let alcance = e.alcance_con_instalacion(&m.authorized_files);
            let previas = e.receipts.iter().filter(|r| r.role != "auditor").count() as u32;
            let disponibles = m.budget.as_ref().map_or(1, |b| b.max_provider_invocations.saturating_sub(previas));
            let auditor = m.agente_auditor();
            let cupo = disponibles.min(tope()) as usize;
            let fase = crate::fases_git::listar_fases(dir).into_iter().find(|f| f.run_id == id);
            let repo = fase.as_ref().map_or(m.project.repo.as_str(), |f| &f.ruta);
            let repo = Path::new(repo);
            let identidad = serde_json::from_value::<SnapshotAuditoria>(e.extra["audit_snapshot"].clone())
                .is_ok_and(|s| s.exigir(repo, &alcance).is_ok());
            println!("{} ({id}) · {} · auditor {auditor}, {disponibles} invocaciones antes de auditar · snapshot comprobado: {identidad}", objetivo.titulo, e.status);
            for (origen, diffs) in [
                ("evidencia", Ok(e.file_diffs)),
                ("worktree actual", diff_fase_autorizado(repo, &m.project.base_commit, &alcance)),
            ] {
                match diffs {
                    Ok(diffs) => {
                        let n: usize = diffs.iter().map(|d| d.patch.chars().count()).sum();
                        let anterior = partir(&diffs, disponibles).map(|l| format!("{} lotes", l.len()))
                            .unwrap_or_else(|e| e.findings[0].message.clone());
                        let actual = match empaquetar(&diffs) {
                            Ok(lotes) if puede_leer(auditor, lotes.len(), cupo, 0) =>
                                format!("{} lotes → lectura con una invocación", lotes.len()),
                            Ok(lotes) => format!("{} lotes, {cupo} disponibles en esta ronda", lotes.len()),
                            Err(e) => e.findings[0].message.clone(),
                        };
                        println!("  {origen}: {} archivos, {n} caracteres · anterior: {anterior} · actual: {actual}", diffs.len());
                    }
                    Err(e) => println!("  {origen}: {e}"),
                }
            }
        }
    }
}
