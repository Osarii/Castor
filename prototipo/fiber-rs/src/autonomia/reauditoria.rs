use super::*;
use crate::evidence::SnapshotAuditoria;
use crate::mission_orchestration::{ProveedorMision, ResultadoPruebasAisladas};
use crate::proveedor_real::ProveedorMisionReal;
use std::{collections::HashMap, sync::{Arc, atomic::{AtomicBool, Ordering}}};

static MISIONES: std::sync::OnceLock<MisionesActivas> = std::sync::OnceLock::new();

pub(super) fn comando(data: &Path, datos: &Value) -> Result<Value, String> {
    comando_con_proveedor(data, datos, crate::agents::proveedor_de_reauditoria)
}

fn comando_con_proveedor(
    data: &Path,
    datos: &Value,
    crear_proveedor: impl FnOnce(&ManifiestoMision, &HashMap<String, String>, Arc<AtomicBool>) -> Result<ProveedorMisionReal, String>,
) -> Result<Value, String> {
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
    if let Some(archivos) = ev.extra.get("archivos_instalacion") {
        let archivos: Vec<String> = serde_json::from_value(archivos.clone()).map_err(|e| e.to_string())?;
        m.authorized_files.extend(archivos);
    }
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
    let mut proveedor = crear_proveedor(&m, &entorno, reserva.cancelar.clone())?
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
    hidratar_contexto_fase(&mut proveedor, &ev, repo)?;
    let (resultado, usadas) = {
        let _etapa = crate::actividad_corrida::EtapaActividad::iniciar(data, run, "auditoria", None);
        solo_auditoria(&proveedor, &archivos, &pruebas, permitido)
    };
    let recibos = proveedor.recibos();
    ev.provider_invocations += usadas;
    ev.receipts.extend(recibos);
    ev.extra["audit_completed_lots"] = json!(proveedor.lotes_verificados.load(Ordering::Relaxed));
    ev.extra["audit_read_attempted"] = json!(proveedor.lectura_intentada.load(Ordering::Relaxed));
    ev.extra["audit_reviewed_files"] = json!(proveedor.archivos_revisados.lock().map_err(|e| e.to_string())?.clone());
    ev.extra["evidencia_fase"] = proveedor.evidencia_fase.lock().map_err(|e| e.to_string())?.clone();
    ev.after_capture_id = ev.extra["evidencia_fase"]["despues"]["captura"].as_str().map(str::to_owned);
    let comparacion = proveedor.comparacion_fase.lock().map_err(|e| e.to_string())?.clone();
    ev.extra["comparacion_fase"] = json!(comparacion);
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
            crate::generados::limpiar_evidencia(&mut ev, repo, &m.authorized_files);
            if let Some(fase) = &fase {
                let sha = fase.confirmar_fase(&format!("Fase {tid} ({run}) reauditada"), Some(&snapshot.arbol), &m.authorized_files)?;
                resultado_fase = Some(super::intento::ResultadoFase { rama: fase.rama.clone(), commit: Some(sha) });
            }
        }
        guardar_resultado(data, &ev)?;
        if status != "VERIFIED" {
            if let Some(fase) = &fase {
                obj.tareas[i].checkpoint = crate::fase_silencio::conservar_en_alcance(data, fase, false, &m.authorized_files)?;
            }
        }
        if !obj.tareas[i].uso_intentos.iter().any(|uso| uso.mision == run) {
            obj.tareas[i].uso_intentos.push(UsoIntento {
                mision: run.into(), agente: m.agente_auditor().into(), reservadas: 0,
                reservadas_por_proveedor: Default::default(), uso_observado: None,
            });
        }
        super::intento::aplicar_resultado(obj, i, &ev, &m, run, &identidad, resultado_fase.as_ref(), false, data)?;
        Ok(())
    })?;
    let actualizado = store.obtener(id)?;
    let conserva_checkpoint = actualizado.tareas.iter().any(|t| t.entrada.id == tid && t.checkpoint.is_some());
    if let Some(fase) = &fase {
        match status {
            "VERIFIED" => fase.quitar_worktree(),
            "FAILED" if !conserva_checkpoint => fase.eliminar_todo(data),
            _ => {}
        }
    }
    serde_json::to_value(actualizado).map_err(|e| e.to_string())
}

fn hidratar_contexto_fase(
    proveedor: &mut crate::proveedor_real::ProveedorMisionReal,
    ev: &crate::evidence::EvidenciaCorrida,
    repo: &Path,
) -> Result<(), String> {
    if proveedor.plan_fase.is_none() && !ev.extra["plan_fase"].is_null() {
        proveedor.plan_fase = serde_json::from_value(ev.extra["plan_fase"].clone()).ok();
    }
    if let Some(arranque) = ev.extra["arranque_fase"].as_str().filter(|s| !s.trim().is_empty()) {
        *proveedor.arranque_fase.lock().map_err(|e| e.to_string())? = arranque.to_string();
    }
    if ev.extra["evidencia_fase"].is_object() {
        *proveedor.evidencia_fase.lock().map_err(|e| e.to_string())? = ev.extra["evidencia_fase"].clone();
    }
    let reutilizable = proveedor.plan_fase.as_ref().is_none_or(|plan|
        evidencia_reutilizable(&ev.extra["evidencia_fase"]["despues"], plan));
    if !reutilizable {
        // Conserva el antes histórico; el después debe corresponder a un arranque comprobado.
        proveedor.recoger_fase(repo, "despues")?;
    } else if let Some(comparacion) = ev.extra["comparacion_fase"].as_str().filter(|s| !s.trim().is_empty()) {
        *proveedor.comparacion_fase.lock().map_err(|e| e.to_string())? = comparacion.to_string();
    }
    Ok(())
}

fn evidencia_reutilizable(datos: &Value, plan: &crate::planificacion_fases::FasePrevista) -> bool {
    if !datos.is_object() || !datos["aviso"].is_null() || !datos["error_contrato_arranque"].is_null()
        || crate::arranque_proyecto::fallo_arranque_motor(&datos.to_string()) {
        return false;
    }
    if (plan.ruta_captura.is_some() || plan.area == "frontend")
        && !datos["captura"].as_str().is_some_and(|id| !id.trim().is_empty()) {
        return false;
    }
    plan.endpoints.iter().all(|ruta| datos["endpoints"].as_array().is_some_and(|endpoints|
        endpoints.iter().any(|ep| ep["ruta"].as_str() == Some(ruta.as_str())
            && ep["estado"].as_u64().is_some_and(|estado| (100..600).contains(&estado)))))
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
            if crate::arranque_proyecto::fallo_arranque_motor(&detalle) {
                ("FAILED", "AUDITOR_BLOCK", Some(crate::secretos::redactar(&detalle)))
            } else if detalle.starts_with("AUDIT_INCOMPLETE:") {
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
mod evidencia_tests;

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

    #[test]
    fn reauditoria_no_devuelve_repair_por_fallo_de_arranque_del_motor() {
        struct ArranqueFallido;
        impl ProveedorMision for ArranqueFallido {
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> { unreachable!() }
            fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> { unreachable!() }
            fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> { unreachable!() }
            fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
                Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Repair, findings: vec![crate::mission_orchestration::HallazgoAuditor {
                    file: "src/app.ts".into(), message: "ARRANQUE_FALLIDO: vite: command not found; exit 127".into(), severity: None,
                }] })
            }
        }
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: String::new() };
        let ((estado, motivo, error), _) = solo_auditoria(&ArranqueFallido, &[], &pruebas, 2);
        assert_eq!((estado, motivo), ("FAILED", "AUDITOR_BLOCK"));
        assert!(crate::arranque_proyecto::fallo_arranque_motor(error.as_deref().unwrap()));
    }

    #[test]
    fn reauditada_con_block_guarda_checkpoint_y_conserva_la_fase() {
        use crate::agents::ConfigAgentes;
        use crate::fases_git::FaseWorktree;
        use crate::isolation::{Aislamiento, SalidaAislada, SolicitudAislada};
        use crate::proveedor_real::ProveedorMisionReal;
        use std::{fs, sync::Arc};

        struct AuditorBlock;
        impl Aislamiento for AuditorBlock {
            fn nombre(&self) -> &'static str { "prueba-reauditoria" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                assert_eq!(sol.programa, "codex");
                Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: json!({"verdict":"BLOCK", "reviewed_files":["candidato.txt"],
                        "findings":[{"file":"candidato.txt","message":"Falta el dato requerido","severity":"high"}]}).to_string(),
                    stderr: String::new(),
                })
            }
        }

        for (conservar, instalacion) in [(true, false), (false, false), (true, true), (false, true)] {
            let data = std::env::temp_dir().join(format!("reauditoria-{}", Uuid::new_v4()));
            let repo = data.join("repo");
            let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
            let run = Uuid::new_v4().to_string();
            let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
            fs::write(fase.ruta().join("candidato.txt"), "candidato\n").unwrap();
            let instalados = if instalacion {
                fs::write(fase.ruta().join("bun.lock"), "generado\n").unwrap();
                vec!["bun.lock".to_string()]
            } else { vec![] };
            let manifiesto = json!({
                "schema":"orchestor.mission/v1", "project":{"id":"p", "repo":repo,"base_commit":base},
                "objective":"Crear candidato", "supervisor":"claude", "auditor":"codex",
                "assignments":[{"id":"a","agent":"claude","write_scope":["candidato.txt"]}],
                "authorized_files":["candidato.txt"]
            });
            let mut m: ManifiestoMision = serde_json::from_value(manifiesto.clone()).unwrap();
            m.project.repo.clone_from(&fase.ruta);
            let mut alcance = m.authorized_files.clone();
            alcance.extend(instalados.clone());
            let (snapshot, _) = SnapshotAuditoria::capturar(fase.ruta(), &base, &alcance).unwrap();
            let mut ev = super::super::intento::evidencia_fallida(&run, &m, "Auditoría incompleta".into());
            ev.status = "AUDIT_INCOMPLETE".into();
            ev.extra = json!({"audit_snapshot":snapshot, "test_output":"pruebas completadas", "archivos_instalacion":instalados});
            ev.receipts.push(serde_json::from_value(json!({
                "agent":"codex","role":"auditor","executable":"codex","exit_code":1,"termination":"CLEAN"
            })).unwrap());
            guardar_resultado(&data, &ev).unwrap();
            let entrada: NuevoObjetivo = serde_json::from_value(json!({
                "solicitud_id":Uuid::new_v4().to_string(), "titulo":"Prueba de reauditoría",
                "tareas":[{"id":"fase","criterio":"Crear candidato","variantes":[{"agente":"claude","manifiesto":manifiesto}]}]
            })).unwrap();
            let mut objetivo = entrada.construir();
            let tarea = &mut objetivo.tareas[0];
            tarea.estado = EstadoTarea::AuditoriaIncompleta;
            tarea.mision = Some(run.clone());
            if conservar {
                let (meta, _) = crate::fase_silencio::metadato_mision(&m).unwrap().unwrap();
                let plan = PlanSupervisor { instrucciones_por_agente: Default::default() };
                crate::fase_silencio::guardar_con_instalacion(&meta, &fase, &m, 0, &plan, instalados.clone()).unwrap();
                tarea.checkpoint = crate::fase_silencio::checkpoint(&data, &fase).unwrap();
            }
            JsonObjetivosStore::abrir(&data).unwrap().crear(&objetivo).unwrap();
            let resultado = comando_con_proveedor(&data, &json!({"id":objetivo.id,"tarea":"fase","confirmado":true}),
                |m, _, cancelado| {
                    let cfg = ConfigAgentes {
                        claude_bin: "claude".into(), codex_bin: "codex".into(), agy_bin: "agy".into(),
                        home_dir: data.clone(), codex_home: data.join("codex"), claude_config_dir: data.join("claude"),
                        agy_home: data.join("agy"), worktree: m.project.repo.clone().into(), permitir_llavero_agy: false,
                    };
                    Ok(ProveedorMisionReal::nuevo(cfg, Arc::new(AuditorBlock), vec![], false, cancelado)
                        .con_contexto_auditoria(base.clone(), m.authorized_files.clone())
                        .con_objetivo_auditoria(&m.objective).con_auditor("codex"))
                }).unwrap();
            let guardado = &resultado["tareas"][0];
            assert!(guardado.get("checkpoint").is_some());
            assert!(fase.ruta().join("candidato.txt").is_file());
            let rama = crate::safe_git::git_seguro(&repo, &["branch", "--list", &fase.rama]).unwrap();
            assert!(!rama.is_empty());
            let guardada = crate::objetivo_resultado::leer_resultado(&data, &run, &m).unwrap().unwrap();
            assert_eq!(guardada.audit_verdict.as_deref(), Some("BLOCK"));
            fase.eliminar_todo(&data);
            fs::remove_dir_all(data).unwrap();
        }
    }

    #[test]
    fn reauditoria_con_pass_sin_comparacion_fase_es_incompleta() {
        use crate::agents::ConfigAgentes;
        use crate::evidence::EvidenciaCorrida;
        use crate::isolation::{Aislamiento, SalidaAislada, SolicitudAislada};
        use crate::planificacion_fases::FasePrevista;
        use crate::proveedor_real::ProveedorMisionReal;
        use std::sync::{Arc, Mutex, atomic::AtomicBool};

        struct AuditorPassSinComparacion {
            prompts: Arc<Mutex<Vec<String>>>,
        }
        impl Aislamiento for AuditorPassSinComparacion {
            fn nombre(&self) -> &'static str { "reauditoria-falsa" }
            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                if let Some(p) = sol.args.last() {
                    self.prompts.lock().unwrap().push(p.clone());
                }
                Ok(SalidaAislada {
                    exit_code: 0,
                    stdout: r#"{"type":"result","is_error":false,"result":"{\"verdict\":\"PASS\",\"reviewed_files\":[\"src/app.ts\"],\"findings\":[]}"}"#.into(),
                    stderr: String::new(),
                })
            }
        }

        let dir = std::env::temp_dir().join(format!("fiber-reaudit-fase-{}", uuid::Uuid::new_v4()));
        crate::safe_git::inicializar_repo_desechable(&dir).unwrap();
        std::fs::create_dir_all(dir.join("src")).unwrap();
        std::fs::write(dir.join("src/app.ts"), "export const v = 1;\n").unwrap();
        crate::safe_git::git_seguro(&dir, &["add", "src/app.ts"]).unwrap();
        crate::safe_git::git_seguro(&dir, &["commit", "-m", "base"]).unwrap();
        let base = crate::safe_git::head_sha(&dir).unwrap();
        std::fs::write(dir.join("src/app.ts"), "export const v = 2;\n").unwrap();

        let cfg = ConfigAgentes {
            claude_bin: "claude".into(),
            codex_bin: "codex".into(),
            agy_bin: "agy".into(),
            home_dir: dir.clone(),
            codex_home: dir.join(".codex"),
            claude_config_dir: dir.join(".claude"),
            agy_home: dir.clone(),
            worktree: dir.clone(),
            permitir_llavero_agy: false,
        };
        let prompts = Arc::new(Mutex::new(Vec::new()));
        let mut proveedor = ProveedorMisionReal::nuevo(
            cfg,
            Arc::new(AuditorPassSinComparacion { prompts: prompts.clone() }),
            vec![],
            false,
            Arc::new(AtomicBool::new(false)),
        )
        .con_contexto_auditoria(base, vec!["src/app.ts".into()])
        .con_objetivo_auditoria("Actualizar app.ts")
        .con_auditor("claude");

        let fase = FasePrevista {
            id: "1".into(),
            titulo: "Fase 1".into(),
            area: "backend".into(),
            detalle: "detalle".into(),
            archivos: vec!["src/app.ts".into()],
            objetivo: "Actualizar valor".into(),
            pasos: vec!["Cambiar v a 2".into()],
            criterios: vec!["v == 2".into()],
            pruebas: vec!["bun test".into()],
            comando_pruebas: Some("bun test".into()),
            ..FasePrevista::default()
        };
        let ev = EvidenciaCorrida {
            run_id: "r1".into(),
            project_id: "p1".into(),
            mode: "mission".into(),
            status: "AUDIT_INCOMPLETE".into(),
            objective: "Actualizar app.ts".into(),
            changed_files: vec!["src/app.ts".into()],
            provider_invocations: 1,
            receipts: vec![],
            audit_verdict: None,
            reason: Some("AUDIT_INCOMPLETE".into()),
            error: None,
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
            extra: json!({
                "plan_fase": fase,
                "arranque_fase": "Resumen de arranque original de prueba",
                "evidencia_fase": {"despues": {"endpoints": [{"ruta": "/api/salud", "estado": 200}]}},
            }),
        };
        hidratar_contexto_fase(&mut proveedor, &ev, &dir).unwrap();
        let pruebas = ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 passed; 0 failed;".into() };
        let ((estado, motivo, error), _) = solo_auditoria(&proveedor, &["src/app.ts".into()], &pruebas, 2);
        assert_eq!(estado, "AUDIT_INCOMPLETE");
        assert_eq!(motivo, "AUDIT_INCOMPLETE");
        assert!(error.unwrap_or_default().contains("comparar el resumen de arranque"));

        let prompt = prompts.lock().unwrap().join("\n");
        assert!(prompt.contains("Resumen de arranque original de prueba"), "{prompt}");
        assert!(prompt.contains("/api/salud"), "{prompt}");
        assert!(prompt.contains("comparacion_fase"), "{prompt}");

        let _ = std::fs::remove_dir_all(dir);
    }
}
