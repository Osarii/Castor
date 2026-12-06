use super::*;
use crate::evidence::SnapshotAuditoria;
use crate::mission_orchestration::{ProveedorMision, ResultadoPruebasAisladas};
use std::sync::atomic::Ordering;

static MISIONES: std::sync::OnceLock<MisionesActivas> = std::sync::OnceLock::new();

pub(super) fn comando(data: &Path, datos: &Value) -> Result<Value, String> {
    if datos["confirmado"] != true { return Err("Volver a auditar requiere confirmación del operador".into()); }
    let id = datos["id"].as_str().ok_or("Falta el objetivo")?;
    let tid = datos["tarea"].as_str().ok_or("Falta la tarea")?;
    let objetivo = JsonObjetivosStore::obtener_solo_lectura(data, id)?;
    let i = objetivo.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
    let tarea = &objetivo.tareas[i];
    if objetivo.cancelado || tarea.estado != EstadoTarea::AuditoriaIncompleta {
        return Err("Solo se puede volver a auditar una tarea con auditoría incompleta".into());
    }
    let run = tarea.mision.as_deref().ok_or("La tarea no tiene un candidato registrado")?;
    let variante = tarea.entrada.variantes.get(tarea.variante).ok_or("La tarea no tiene manifiesto")?;
    let mut m: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone()).map_err(|e| e.to_string())?;
    validar_manifiesto(&m)?;
    let mut ev = crate::objetivo_resultado::leer_resultado(data, run, &m)?
        .ok_or("No se pudo recuperar la evidencia original")?;
    let snapshot: SnapshotAuditoria = serde_json::from_value(ev.extra["audit_snapshot"].clone())
        .map_err(|_| "La evidencia histórica no guardó el SHA del árbol y la huella del diff. No se puede demostrar que el candidato actual sea el original.")?;
    if ev.status != "AUDIT_INCOMPLETE" || m.project.base_commit != snapshot.base {
        return Err("La evidencia original no coincide con la tarea y su manifiesto".into());
    }

    let fase = crate::fases_git::listar_fases(data).into_iter().find(|f| f.run_id == run);
    let repo_original = Path::new(&m.project.repo).canonicalize().map_err(|e| e.to_string())?;
    if let Some(fase) = &fase {
        if Path::new(&fase.repo).canonicalize().ok().as_ref() != Some(&repo_original)
            || fase.rama != snapshot.rama
            || Path::new(&fase.ruta) != data.join("fases-worktrees").join(run) {
            return Err("El worktree registrado no corresponde al candidato original".into());
        }
        m.project.repo = fase.ruta.clone();
    }
    let repo = Path::new(&m.project.repo);
    let reserva = MISIONES.get_or_init(|| MisionesActivas::nueva(1)).reservar_en_almacen(&m.project.id, data, run)?;
    let objetivo = JsonObjetivosStore::obtener_solo_lectura(data, id)?;
    let i = indice_reauditable(&objetivo, tid, run)?;
    let diffs = snapshot.exigir(repo, &m.authorized_files)?;
    let pruebas = ResultadoPruebasAisladas { ok: true, passed: 0, failed: 0,
        output: ev.extra["test_output"].as_str().ok_or("Falta el resultado de las pruebas originales")?.into() };
    let mut entorno = crate::despacho_real::entorno_base(data, true);
    let cuentas = crate::fase_concurrencia::cuenta_para_tarea(&objetivo, i);
    crate::despacho_real::aplicar_cuentas(&mut entorno, cuentas.each_ref().map(|c| c.as_deref()));
    let _memoria = crate::cerebro::ambito(Some(data));
    let proveedor = crate::agents::proveedor_de_reauditoria(&m, &entorno, reserva.cancelar.clone())?
        .con_turno(crate::turno_operador::TurnoOperador { permisos: objetivo.politica.permisos, ..Default::default() });
    *proveedor.snapshot.lock().map_err(|e| e.to_string())? = Some(snapshot.clone());
    proveedor.lotes_verificados.store(ev.extra["audit_completed_lots"].as_u64().unwrap_or(0) as usize, Ordering::Relaxed);
    proveedor.lectura_intentada.store(ev.extra["audit_read_attempted"] == true, Ordering::Relaxed);
    *proveedor.archivos_revisados.lock().map_err(|e| e.to_string())? =
        serde_json::from_value(ev.extra["audit_reviewed_files"].clone()).unwrap_or_default();
    let archivos: Vec<_> = diffs.into_iter().map(|d| d.path).collect();
    let limite = proveedor.tope_auditoria();
    let permitido = objetivo.politica.max_invocaciones.map_or(limite, |max|
        max.saturating_sub(objetivo.invocaciones_reservadas).min(u64::from(limite)) as u32);
    if permitido == 0 { return Err("El presupuesto del objetivo se agotó. Se requiere ampliar el presupuesto antes de volver a auditar.".into()); }
    let (resultado, usadas) = solo_auditoria(&proveedor, &archivos, &pruebas, permitido);
    let recibos = proveedor.recibos();
    ev.provider_invocations += usadas;
    ev.receipts.extend(recibos);
    ev.extra["audit_completed_lots"] = json!(proveedor.lotes_verificados.load(Ordering::Relaxed));
    ev.extra["audit_read_attempted"] = json!(proveedor.lectura_intentada.load(Ordering::Relaxed));
    ev.extra["audit_reviewed_files"] = json!(proveedor.archivos_revisados.lock().map_err(|e| e.to_string())?.clone());
    if let Some(dictamen) = proveedor.ultimo_dictamen() {
        for clave in ["audit_findings", "audit_raw_verdict", "audit_response_excerpt"] {
            ev.extra[clave] = dictamen[clave].clone();
        }
    }
    let (status, reason, error) = resultado;
    ev.status = status.into();
    ev.reason = Some(reason.into());
    ev.error = error;
    ev.audit_verdict = match (status, reason) {
        ("VERIFIED", _) => Some("PASS".into()),
        ("FAILED", "AUDITOR_REPAIR") => Some("REPAIR".into()),
        ("FAILED", _) => Some("BLOCK".into()),
        _ => None,
    };

    let mut store = abrir_para_publicar(data)?;
    store.cambiar(id, "reauditoria", &mut |obj| {
        let i = indice_reauditable(obj, tid, run)?;
        snapshot.exigir(repo, &m.authorized_files)?;
        let identidad = Ok((snapshot.commit.clone(), snapshot.rama.clone()));
        let mut resultado_fase = None;
        if status == "VERIFIED" {
            ev.changed_files = archivos.clone();
            ev.file_diffs = crate::evidence::diff_fase(repo, &snapshot.base)?;
            if let Some(fase) = &fase {
                let sha = fase.confirmar_auditada(&format!("Fase {tid} ({run}) reauditada"), &snapshot.arbol)?;
                resultado_fase = Some(super::intento::ResultadoFase { rama: fase.rama.clone(), commit: Some(sha) });
            }
        }
        guardar_resultado(data, &ev)?;
        super::intento::aplicar_resultado(obj, i, &ev, &m, run, &identidad, resultado_fase.as_ref(), false)?;
        obj.invocaciones_reservadas += u64::from(usadas);
        Ok(())
    })?;
    if let Some(fase) = &fase {
        match status {
            "VERIFIED" => fase.quitar_worktree(),
            "FAILED" => fase.eliminar_todo(data),
            _ => {}
        }
    }
    serde_json::to_value(store.obtener(id)?).map_err(|e| e.to_string())
}

fn indice_reauditable(obj: &Objetivo, tid: &str, run: &str) -> Result<usize, String> {
    if obj.cancelado { return Err("El objetivo está cancelado".into()); }
    obj.tareas.iter().position(|t| t.entrada.id == tid && t.mision.as_deref() == Some(run)
        && t.estado == EstadoTarea::AuditoriaIncompleta)
        .ok_or_else(|| "La tarea cambió durante la reauditoría".into())
}

fn abrir_para_publicar(data: &Path) -> Result<JsonObjetivosStore, String> {
    for _ in 0..20 {
        match JsonObjetivosStore::abrir_escritura(data) {
            Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(25)),
            resultado => return resultado,
        }
    }
    JsonObjetivosStore::abrir_escritura(data)
        .map_err(|e| format!("No se pudo publicar el resultado de la reauditoría: {e}"))
}

fn solo_auditoria(
    proveedor: &dyn ProveedorMision, archivos: &[String], pruebas: &ResultadoPruebasAisladas, limite: u32,
) -> ((&'static str, &'static str, Option<String>), u32) {
    use crate::mission::VeredictoAuditoria::*;
    let mut disponibles = limite;
    let juicio = proveedor.auditar_con_presupuesto(archivos, pruebas, 0, &mut disponibles);
    let resultado = match juicio {
        Ok(r) if r.verdict == Pass => ("VERIFIED", "AUDITOR_PASS", None),
        Ok(r) => {
            let detalle = r.findings.iter().map(|h| h.message.as_str()).collect::<Vec<_>>().join("\n");
            if detalle.starts_with("AUDIT_INCOMPLETE:") {
                ("AUDIT_INCOMPLETE", "AUDIT_INCOMPLETE", Some(detalle))
            } else {
                ("FAILED", if r.verdict == Repair { "AUDITOR_REPAIR" } else { "AUDITOR_BLOCK" }, Some(detalle))
            }
        }
        Err(e) => ("AUDIT_INCOMPLETE", "AUDIT_INCOMPLETE", Some(format!("No se completó la auditoría: {e}"))),
    };
    (resultado, limite - disponibles)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::{AsignacionMision, VeredictoAuditoria};
    use crate::mission_orchestration::{PlanSupervisor, RespuestaAuditor, SalidaImplementador};

    struct SoloAuditor;

    impl ProveedorMision for SoloAuditor {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            panic!("Volver a auditar no debe llamar al supervisor")
        }
        fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
            panic!("Volver a auditar no debe llamar al implementador")
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            panic!("Volver a auditar conserva las pruebas del candidato")
        }
        fn auditar(&self, archivos: &[String], pruebas: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
            assert_eq!(archivos, ["src/app.ts"]);
            assert!(pruebas.ok);
            Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
        }
    }

    #[test]
    fn volver_a_auditar_invoca_solo_al_auditor() {
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: String::new() };
        let ((estado, motivo, error), invocaciones) = solo_auditoria(&SoloAuditor, &["src/app.ts".into()], &pruebas, 2);
        assert_eq!((estado, motivo, error, invocaciones), ("VERIFIED", "AUDITOR_PASS", None, 1));
    }
}
