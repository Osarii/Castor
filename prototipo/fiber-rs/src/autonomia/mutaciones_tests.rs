use super::*;
use crate::{fases_git::FaseWorktree, safe_git::git_seguro};
use std::{fs, path::PathBuf, sync::atomic::AtomicBool};

struct CasoDescarte {
    data: PathBuf,
    repo: PathBuf,
    fase: FaseWorktree,
    id: String,
}

impl CasoDescarte {
    fn nuevo(estado: EstadoTarea) -> Self {
        let data = std::env::temp_dir().join(format!("descartar-fase-{}", Uuid::new_v4()));
        let repo = data.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let run = Uuid::new_v4().to_string();
        let fase = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        let manifiesto = json!({
            "schema": "orchestor.mission/v1", "objective": "Crear candidato",
            "project": {"id": "p", "repo": repo, "base_commit": base},
            "authorized_files": ["candidato.txt"],
            "assignments": [{"id":"a","agent":"codex","write_scope":["candidato.txt"]}]
        });
        let mut m: ManifiestoMision = serde_json::from_value(manifiesto.clone()).unwrap();
        m.project.repo.clone_from(&fase.ruta);
        fs::write(fase.ruta().join("candidato.txt"), "cambio parcial").unwrap();
        let meta = data.join("fases-meta").join(format!("{run}.json"));
        let plan = crate::mission_orchestration::PlanSupervisor { instrucciones_por_agente: BTreeMap::new() };
        crate::fase_silencio::guardar(&meta, &fase, &m, 1, &plan).unwrap();
        let checkpoint = crate::fase_silencio::checkpoint(&data, &fase).unwrap().unwrap();

        let entrada: NuevoObjetivo = serde_json::from_value(json!({
            "solicitud_id": Uuid::new_v4().to_string(), "titulo": "Plan de prueba",
            "tareas": [{"id": "fase", "criterio": "Crear candidato",
                "variantes": [{"agente": "codex", "manifiesto": manifiesto}]}]
        })).unwrap();
        let mut objetivo = entrada.construir();
        let tarea = &mut objetivo.tareas[0];
        tarea.estado = estado;
        tarea.mision = Some(run.clone());
        tarea.historial_misiones.push(run);
        tarea.checkpoint = Some(checkpoint);
        let evidencia = crate::autonomia::intento::evidencia_fallida(&fase.run_id, &m, "Pruebas pendientes".into());
        crate::objetivo_resultado::guardar_resultado(&data, &evidencia).unwrap();
        JsonObjetivosStore::abrir(&data).unwrap().crear(&objetivo).unwrap();
        Self { data, repo, fase, id: objetivo.id }
    }

    fn descartar(&self) -> Result<Value, String> {
        ejecutar(&self.data, JsonObjetivosStore::abrir(&self.data).unwrap(), "descartar_tarea",
            json!({"id": self.id, "tarea": "fase"}))
    }

    fn meta(&self) -> PathBuf {
        self.data.join("fases-meta").join(format!("{}.json", self.fase.run_id))
    }

    fn evidencia(&self) -> PathBuf {
        self.data.join("objetivos-resultados").join(format!("{}.json", self.fase.run_id))
    }
}

impl Drop for CasoDescarte {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.data);
    }
}

#[test]
fn descartar_fase_borra_worktree_rama_y_checkpoint_con_historial_intacto() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Parcial);
    let ajena = FaseWorktree::crear(&caso.data, &caso.repo, &Uuid::new_v4().to_string(), &caso.fase.base_commit).unwrap();
    let original = git_seguro(&caso.repo, &["branch", "--show-current"]).unwrap();
    fs::write(caso.repo.join("archivo-del-operador.txt"), "cambio local").unwrap();
    let evidencia = fs::read(caso.evidencia()).unwrap();
    let resultado = caso.descartar().unwrap();
    let fase = &resultado["tareas"][0];

    assert_eq!(fase["estado"], "descartada");
    assert!(fase.get("checkpoint").is_none());
    assert_eq!(fase["historial_misiones"], json!([caso.fase.run_id]));
    assert!(!caso.fase.ruta().exists());
    assert!(!caso.meta().exists());
    assert_eq!(fs::read(caso.evidencia()).unwrap(), evidencia);
    assert_eq!(fs::read_to_string(caso.repo.join("archivo-del-operador.txt")).unwrap(), "cambio local");
    assert_eq!(git_seguro(&caso.repo, &["branch", "--show-current"]).unwrap(), original);
    let ramas = git_seguro(&caso.repo, &["branch", "--list", "--format=%(refname:short)", "castor/fase/*"]).unwrap();
    assert_eq!(ramas, ajena.rama);
    assert!(ajena.ruta().is_dir());
}

#[test]
fn descartar_fase_en_curso_o_verificada_se_rechaza() {
    for estado in [EstadoTarea::EnCurso, EstadoTarea::Verificada] {
        let caso = CasoDescarte::nuevo(estado.clone());
        assert!(caso.descartar().unwrap_err().contains("Solo se puede descartar"));
        assert!(caso.fase.ruta().is_dir() && caso.meta().is_file());
        let objetivo = JsonObjetivosStore::abrir(&caso.data).unwrap().obtener(&caso.id).unwrap();
        assert_eq!(objetivo.tareas[0].estado, estado);
        assert!(objetivo.tareas[0].checkpoint.is_some());
    }
}

#[test]
fn descartar_fase_con_rama_bloqueada_guarda_un_aviso() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Parcial);
    let rama = &caso.fase.rama;
    fs::write(caso.repo.join(format!(".git/refs/heads/{rama}.lock")), "").unwrap();

    let resultado = caso.descartar().unwrap();
    assert_eq!(resultado["tareas"][0]["estado"], "descartada");
    assert!(resultado["tareas"][0].get("checkpoint").is_none());
    assert!(!caso.fase.ruta().exists() && !caso.meta().exists());
    assert_eq!(git_seguro(&caso.repo, &["branch", "--list", "--format=%(refname:short)", rama]).unwrap(), *rama);
    let objetivo = JsonObjetivosStore::abrir(&caso.data).unwrap().obtener(&caso.id).unwrap();
    assert!(objetivo.avisos.iter().any(|aviso| aviso.contains("No se pudo borrar la rama") && aviso.contains(rama)));
}

#[test]
fn descartar_fase_con_worktree_bloqueado_guarda_un_aviso() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Parcial);
    git_seguro(&caso.repo, &["worktree", "lock", &caso.fase.ruta]).unwrap();

    let resultado = caso.descartar().unwrap();
    assert_eq!(resultado["tareas"][0]["estado"], "descartada");
    assert!(resultado["tareas"][0].get("checkpoint").is_none());
    assert!(caso.fase.ruta().join("candidato.txt").is_file());
    assert!(resultado["avisos"][0].as_str().unwrap().contains("No se pudo borrar el worktree"));
}

struct EjecutorReintento {
    base: String,
    sin_cuota: bool,
    retoma_parcial: bool,
}

impl EjecutorMision for EjecutorReintento {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!("La fase se despacha por manifiesto")
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        if self.sin_cuota {
            return Err("CEREBRO_CUPOS_ESPERA: codex sin cuota; reinicio en Unix 1893456000".into());
        }
        let repo = Path::new(&m.project.repo);
        let archivo = &m.authorized_files[0];
        if archivo == "candidato.txt" {
            assert_eq!(m.project.base_commit, self.base);
            if self.retoma_parcial {
                let relevo = m.turno.relevo_anterior.as_deref().expect("Al retomar se recibe el relevo");
                assert!(relevo.contains("candidato.txt"));
                assert_eq!(fs::read_to_string(repo.join(archivo)).unwrap(), "cambio parcial");
            } else {
                assert!(m.turno.relevo_anterior.is_none(), "Empezar de cero descarta el relevo");
                assert!(!repo.join(archivo).exists(), "Empezar de cero descarta el parcial");
            }
        } else {
            assert!(repo.join("candidato.txt").is_file(), "La dependiente parte de la integración");
        }
        fs::write(repo.join(archivo), "verificado").unwrap();
        let mut evidencia = crate::autonomia::intento::evidencia_fallida(run, m, String::new());
        evidencia.status = "VERIFIED".into();
        evidencia.audit_verdict = Some("PASS".into());
        evidencia.reason = None;
        evidencia.error = None;
        evidencia.changed_files.push(archivo.clone());
        Ok(evidencia)
    }
}

#[test]
fn reintentar_con_candidato_conserva_checkpoint_y_base_original() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Fallida);
    git_seguro(&caso.repo, &["commit", "--allow-empty", "-m", "Otra base"]).unwrap();
    let pedido = json!({"id":caso.id,"tarea":"fase","confirmado":true});
    let resultado = crate::fases_integracion::comando_de_fase(&caso.data, "reintentar_fase", &pedido).unwrap().unwrap();
    let objetivo: Objetivo = serde_json::from_value(resultado).unwrap();
    let tarea = &objetivo.tareas[0];
    assert_eq!(tarea.checkpoint.as_ref().unwrap().run_id, caso.fase.run_id);
    assert_eq!(tarea.entrada.variantes[0].manifiesto["project"]["base_commit"], caso.fase.base_commit);
    assert!(caso.fase.ruta().is_dir() && caso.meta().is_file());
    let m: ManifiestoMision = serde_json::from_value(tarea.entrada.variantes[0].manifiesto.clone()).unwrap();
    let retomada = crate::fase_silencio::retomar(&caso.data, &m, tarea.checkpoint.as_ref().unwrap(), &Uuid::new_v4().to_string()).unwrap();
    assert_eq!(retomada.base_commit, caso.fase.base_commit);
    assert_eq!(crate::safe_git::head_sha(retomada.ruta()).unwrap(), caso.fase.base_commit);
    assert_eq!(fs::read_to_string(retomada.ruta().join("candidato.txt")).unwrap(), "cambio parcial");
}

#[test]
fn empezar_de_cero_descarta_solo_despues_de_confirmar() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Fallida);
    let anterior = Uuid::new_v4().to_string();
    fs::create_dir(caso.fase.ruta().join(".quimera")).unwrap();
    fs::write(caso.fase.ruta().join(crate::relevo_fase::ARCHIVO), "Notas del intento descartado").unwrap();
    crate::relevo_fase::guardar_cierre(&caso.data, &anterior, caso.fase.ruta(), &[], Some("FALLO"));
    crate::relevo_fase::preparar_sesion(caso.fase.ruta());
    let mut heredado = crate::relevo_fase::Relevo::leer(&caso.data, &anterior).unwrap();
    heredado.marcar_notas_heredadas();
    heredado.guardar(&caso.data, &caso.fase.run_id).unwrap();
    let copia_anterior = crate::relevo_fase::ruta_copia(&caso.data, &anterior).unwrap();
    let relevo = crate::relevo_fase::ruta_copia(&caso.data, &caso.fase.run_id).unwrap();
    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    store.cambiar(&caso.id, "registrar_intento_anterior", &mut |obj| {
        obj.tareas[0].historial_misiones.insert(0, anterior.clone());
        Ok(())
    }).unwrap();
    let antes = JsonObjetivosStore::abrir(&caso.data).unwrap().obtener(&caso.id).unwrap();
    let mut pedido = json!({"id":caso.id,"tarea":"fase","empezar_de_cero":true});
    assert!(crate::fases_integracion::comando_de_fase(&caso.data, "reintentar_fase", &pedido).unwrap().is_err());
    assert_eq!(JsonObjetivosStore::abrir(&caso.data).unwrap().obtener(&caso.id).unwrap(), antes);
    assert_eq!(fs::read_to_string(caso.fase.ruta().join("candidato.txt")).unwrap(), "cambio parcial");
    assert!(relevo.is_file() && copia_anterior.is_file());
    pedido["confirmado"] = json!(true);
    let despues = crate::fases_integracion::comando_de_fase(&caso.data, "reintentar_fase", &pedido).unwrap().unwrap();
    assert!(despues["tareas"][0].get("checkpoint").is_none());
    assert!(!caso.fase.ruta().exists() && !caso.meta().exists());
    assert!(caso.evidencia().exists());
    assert!(!relevo.exists() && !copia_anterior.exists());
}

#[test]
fn reintentar_fallida_sin_checkpoint_limpia_y_ejecuta_desde_head_con_su_dependiente() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Fallida);
    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    store.cambiar(&caso.id, "preparar_prueba", &mut |o| {
        o.politica.permisos = Some(crate::permisos::ModoPermisos::Medio);
        let fase = &mut o.tareas[0];
        fase.checkpoint = None;
        fase.rama_fase = Some(caso.fase.rama.clone());
        fase.intentos = 1;
        fase.intentos_agente = 1;
        let mut siguiente = fase.entrada.clone();
        siguiente.id = "dependiente".into();
        siguiente.depende_de.push(fase.entrada.id.clone());
        let m = &mut siguiente.variantes[0].manifiesto;
        m["authorized_files"] = json!(["dependiente.txt"]);
        m["assignments"][0]["write_scope"] = json!(["dependiente.txt"]);
        o.tareas.push(Tarea::nueva(siguiente));
        Ok(())
    }).unwrap();
    git_seguro(&caso.repo, &["commit", "--allow-empty", "-m", "Actualiza la base"]).unwrap();
    let base = crate::safe_git::head_sha(&caso.repo).unwrap();
    assert_ne!(base, caso.fase.base_commit);
    let ejecutor = Arc::new(EjecutorReintento { base, sin_cuota: false, retoma_parcial: false });
    let pedido = json!({"id": caso.id, "tarea": "fase", "confirmado": true, "empezar_de_cero": true});
    comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido).unwrap();
    assert!(!caso.fase.ruta().exists() && !caso.meta().exists());
    assert!(git_seguro(&caso.repo, &["branch", "--list", &caso.fase.rama]).unwrap().is_empty());
    assert!(caso.evidencia().is_file());
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap());
    let objetivo = store.obtener(&caso.id).unwrap();
    assert!(objetivo.tareas.iter().all(|t| t.estado == EstadoTarea::Verificada && t.integrada_en.is_some()));
    let fase = &objetivo.tareas[0];
    assert_eq!(fase.intentos, 2);
    assert_eq!(fase.historial_misiones.first(), Some(&caso.fase.run_id));
    assert_ne!(fase.mision.as_ref(), Some(&caso.fase.run_id));
    assert!(fase.intento_concedido.is_none());
}

#[test]
fn reintentar_agotada_registra_una_concesion_y_la_conserva_si_no_hay_cuota() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Bloqueada);
    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    store.cambiar(&caso.id, "agotar_intentos", &mut |o| {
        o.politica.permisos = Some(crate::permisos::ModoPermisos::Medio);
        o.tareas[0].intentos = o.politica.intentos_totales;
        o.tareas[0].intentos_agente = o.politica.intentos_por_agente;
        Ok(())
    }).unwrap();
    let ejecutor = Arc::new(EjecutorReintento { base: caso.fase.base_commit.clone(), sin_cuota: true, retoma_parcial: true });
    let pedido = json!({"id": caso.id, "tarea": "fase", "confirmado": true});
    let programado = comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido.clone()).unwrap();
    assert_eq!(programado["tareas"][0]["intento_concedido"], 7);
    assert!(programado["tareas"][0].get("checkpoint").is_some());
    assert!(caso.fase.ruta().exists() && caso.meta().exists());
    assert!(comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido.clone()).is_err(), "No se duplica un reintento ya en cola");
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap());
    let espera = store.obtener(&caso.id).unwrap();
    assert!(espera.pausado);
    assert_eq!(espera.tareas[0].estado, EstadoTarea::EsperandoAprobacion);
    assert!(espera.tareas[0].motivo.contains("reinicio en Unix 1893456000"));
    assert_eq!(espera.tareas[0].intentos, 6);
    assert_eq!(espera.tareas[0].intento_concedido, Some(7));
    let ejecutor = Arc::new(EjecutorReintento { base: caso.fase.base_commit.clone(), sin_cuota: false, retoma_parcial: true });
    comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido).unwrap();
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap());
    let finalizado = store.obtener(&caso.id).unwrap();
    assert_eq!(finalizado.tareas[0].intentos, 7);
    assert_eq!(finalizado.politica.intentos_totales, 6);
    assert!(finalizado.tareas[0].integrada_en.is_some());
    let eventos = store.eventos(&caso.id).unwrap();
    let concesiones: Vec<_> = eventos.as_array().unwrap().iter()
        .filter(|e| e["tipo"] == "intento_concedido_usuario").collect();
    assert_eq!(concesiones.len(), 1);
    assert_eq!(concesiones[0]["documento"]["detalle"], json!({"fase":"fase","intento":7,"concedido_por":"usuario"}));
}

struct EjecutorAjuste;

impl EjecutorMision for EjecutorAjuste {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        unreachable!("La fase se despacha por manifiesto")
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        use crate::mission::{AsignacionMision, VeredictoAuditoria};
        use crate::mission_orchestration::*;
        struct Proveedor<'a>(&'a Path);
        impl ProveedorMision for Proveedor<'_> {
            fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
                panic!("El candidato conserva su plan")
            }

            fn implementar(&self, a: &AsignacionMision, _: &str, instrucciones: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
                assert_eq!(ciclo, 0);
                assert_eq!(a.write_scope, ["candidato.txt", "nuevo.txt"]);
                assert!(instrucciones.contains("Completa el primer lote"));
                assert!(instrucciones.contains("prioridad"));
                assert!(instrucciones.contains("<relevo_anterior>"));
                assert_eq!(fs::read_to_string(self.0.join("candidato.txt")).unwrap(), "cambio parcial");
                fs::write(self.0.join("nuevo.txt"), "Nuevo archivo del lote").unwrap();
                Ok(SalidaImplementador { archivos_modificados: vec!["nuevo.txt".into()], exit_code: 0 })
            }

            fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
                assert_eq!(archivos, ["candidato.txt", "nuevo.txt"]);
                Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: String::new() })
            }

            fn auditar(&self, archivos: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
                assert_eq!(archivos, ["candidato.txt", "nuevo.txt"]);
                Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
            }
        }

        assert_eq!(m.authorized_files, ["candidato.txt", "nuevo.txt"]);
        let resultado = ejecutar_mision_s0(m, &Proveedor(Path::new(&m.project.repo)));
        assert_eq!(resultado.status, "VERIFIED", "{resultado:?}");
        let mut evidencia = crate::autonomia::intento::evidencia_fallida(run, m, String::new());
        evidencia.status = resultado.status;
        assert_eq!(resultado.audit_verdict, Some(VeredictoAuditoria::Pass));
        evidencia.audit_verdict = Some("PASS".into());
        evidencia.reason = None;
        evidencia.error = None;
        evidencia.changed_files = resultado.changed_files;
        Ok(evidencia)
    }
}

#[test]
fn ajuste_conserva_candidato_y_llega_al_implementador_y_auditor() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Fallida);
    let ejecutor = Arc::new(EjecutorAjuste);
    let pedido = json!({"id": caso.id, "tarea": "fase", "confirmado": true,
        "ajuste_proximo_intento": {"texto": "Completa el primer lote", "alcance": ["candidato.txt", "nuevo.txt"]}});
    comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido).unwrap();

    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    let guardado = store.obtener(&caso.id).unwrap();
    assert!(guardado.tareas[0].ajuste_proximo_intento.is_some());
    assert_eq!(guardado.tareas[0].checkpoint.as_ref().unwrap().run_id, caso.fase.run_id);
    assert!(!caso.fase.ruta().join("nuevo.txt").exists());
    assert!(paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap());
    let finalizado = store.obtener(&caso.id).unwrap();
    let tarea = &finalizado.tareas[0];
    assert_eq!(tarea.estado, EstadoTarea::Verificada);
    assert!(tarea.ajuste_proximo_intento.is_none());
    assert_eq!(tarea.entrada.variantes[0].manifiesto["authorized_files"], json!(["candidato.txt", "nuevo.txt"]));
    assert!(store.eventos(&caso.id).unwrap().as_array().unwrap().iter()
        .any(|e| e["detalle"].as_str().is_some_and(|s| s.contains("Completa el primer lote") && s.contains("nuevo.txt"))));
}

#[test]
fn ajuste_rechaza_rutas_reservadas_y_no_autoriza_cambios_previos() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Fallida);
    let ejecutor = Arc::new(EjecutorAjuste);
    let mut pedido = json!({"id": caso.id, "tarea": "fase", "confirmado": true,
        "ajuste_proximo_intento": {"texto": "Completa el primer lote"}});
    for ruta in ["../fuera", "/tmp/fuera", ".quimera/estado.md", ".git/config", ".aws/**"] {
        pedido["ajuste_proximo_intento"]["alcance"] = json!(["candidato.txt", ruta]);
        assert!(comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido.clone()).unwrap_err().contains("inválida o reservada"));
    }
    pedido["ajuste_proximo_intento"]["alcance"] = json!(["nuevo.txt"]);
    assert!(comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido.clone()).unwrap_err().contains("trabajo guardado"));
    fs::write(caso.fase.ruta().join("nuevo.txt"), "cambio externo a la fase").unwrap();
    pedido["ajuste_proximo_intento"]["alcance"] = json!(["candidato.txt", "nuevo.txt"]);
    comando(&caso.data, ejecutor.clone(), "reintentar_fase", pedido).unwrap();
    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap();
    let bloqueado = store.obtener(&caso.id).unwrap();
    assert_eq!(bloqueado.tareas[0].intentos, 0);
    assert!(bloqueado.tareas[0].motivo.contains("Hay cambios fuera del alcance auditado: nuevo.txt"));
    assert_eq!(fs::read_to_string(caso.fase.ruta().join("candidato.txt")).unwrap(), "cambio parcial");
}

#[test]
fn ajuste_al_continuar_exige_pausa_y_confirmacion_y_conserva_la_base() {
    let caso = CasoDescarte::nuevo(EstadoTarea::Pendiente);
    let ejecutor = Arc::new(EjecutorAjuste);
    let mut pedido = json!({"id": caso.id, "tarea": "fase", "confirmado": true,
        "ajuste_proximo_intento": {"texto": "Completa el primer lote", "alcance": ["candidato.txt", "nuevo.txt"]}});
    let mut store = crate::objetivos_store::StorePorOperacion::nuevo(caso.data.clone());
    store.cambiar(&caso.id, "continuar", &mut |o| { o.pausado = false; Ok(()) }).unwrap();
    assert!(comando(&caso.data, ejecutor.clone(), "continuar", pedido.clone()).unwrap_err().contains("pausado"));

    store.cambiar(&caso.id, "pausar", &mut |o| { o.pausado = true; Ok(()) }).unwrap();
    pedido["confirmado"] = json!(false);
    assert!(comando(&caso.data, ejecutor.clone(), "continuar", pedido.clone()).unwrap_err().contains("Confirma"));
    assert!(store.obtener(&caso.id).unwrap().tareas[0].ajuste_proximo_intento.is_none());

    git_seguro(&caso.repo, &["commit", "--amend", "--allow-empty", "-m", "Otra base"]).unwrap();
    pedido["confirmado"] = json!(true);
    comando(&caso.data, ejecutor.clone(), "continuar", pedido).unwrap();
    paso_objetivo(&mut store, ejecutor.as_ref(), &caso.data, &MisionesActivas::nueva(1), &caso.id).unwrap();
    let objetivo = store.obtener(&caso.id).unwrap();
    assert_eq!(objetivo.tareas[0].intentos, 0);
    assert!(objetivo.tareas[0].motivo.contains("La base cambió"));
    assert!(objetivo.tareas[0].ajuste_proximo_intento.is_some());
    assert_eq!(fs::read_to_string(caso.fase.ruta().join("candidato.txt")).unwrap(), "cambio parcial");
}
