use super::*;
use fiber_rs::{autonomia::{comando, paso_objetivo}, misiones_activas::MisionesActivas,
    objetivos_store::StorePorOperacion, evidence::EvidenciaCorrida};

struct MotorContinuidad { data: PathBuf, id: String, motivo: String, llamadas: AtomicUsize }
impl EjecutorMision for MotorContinuidad {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> { unreachable!() }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        let ruta = Path::new(&m.project.repo).join("candidato.txt");
        let primera = self.llamadas.fetch_add(1, Ordering::SeqCst) == 0;
        if primera {
            fs::write(&ruta, "trabajo que debe sobrevivir\n").unwrap();
            StorePorOperacion::nuevo(self.data.clone()).cambiar(&self.id, "pausar", &mut |o| { o.pausado = true; Ok(()) }).unwrap();
        } else {
            assert_eq!(fs::read_to_string(&ruta).unwrap(), "trabajo que debe sobrevivir\n");
            let relevo = m.turno.relevo_anterior.as_deref().expect("Al retomar se recibe el relevo");
            let (_, datos) = relevo.split_once("<relevo_anterior>\n").expect("Inicio del relevo");
            let (datos, _) = datos.split_once("\n</relevo_anterior>").expect("Fin del relevo");
            let datos: serde_json::Value = serde_json::from_str(datos).unwrap();
            assert_eq!(datos["archivos"], json!(["candidato.txt"]));
            assert!(datos["fallo"].as_str().is_some_and(|fallo| !fallo.is_empty()));
        }
        serde_json::from_value(json!({
            "run_id":run,"project_id":m.project.id,"objective":m.objective,"mode":"mission",
            "status":if primera {"FAILED"} else {"VERIFIED"},
            "reason":if primera {Some(&self.motivo)} else {None},
            "error":if primera {Some("El intento se detuvo")} else {None},
            "changed_files":["candidato.txt"],"provider_invocations":1,"receipts":[],
            "audit_verdict":if primera {"REPAIR"} else {"PASS"},"extra":{}
        })).map_err(|e| e.to_string())
    }
}

pub(super) fn recorrer(raiz: &Path) {
    for (numero, motivo) in ["TESTS_REQUIRED_FOR_PASS", "REPAIR_NO_CHANGES", "CEREBRO_CUPOS_ESPERA", "BUDGET_EXHAUSTED"].iter().enumerate() {
        let raiz = raiz.join(format!("continuidad-{numero}"));
        let repo = raiz.join("repo"); let data = raiz.join("data");
        let base = inicializar_repo_desechable(&repo).unwrap();
        let entrada: NuevoObjetivo = serde_json::from_value(json!({
            "solicitud_id":uuid::Uuid::new_v4(),"titulo":"Continuidad",
            "politica":{"permisos":"medio","modo":"autonomo_controlado","intentos_totales":3,"intentos_por_agente":3,"sustituciones":0,"estancamiento":3},
            "tareas":[{"id":"fase","criterio":"Conservar trabajo","variantes":[{"agente":"codex","manifiesto":{
                "schema":"orchestor.mission/v1","objective":"Conservar trabajo",
                "project":{"id":"p","repo":repo,"base_commit":base,"test_command":"true"},
                "assignments":[{"id":"a","agent":"codex","write_scope":["candidato.txt"]}],
                "authorized_files":["candidato.txt"],"budget":{"max_provider_invocations":3,"max_repairs":0}
            }}]}]
        })).unwrap();
        let mut o = entrada.construir(); o.pausado = false;
        let mut store = StorePorOperacion::nuevo(data.clone()); store.crear(&o).unwrap();
        let motor = Arc::new(MotorContinuidad { data:data.clone(), id:o.id.clone(), motivo:(*motivo).into(), llamadas:AtomicUsize::new(0) });
        let misiones = MisionesActivas::nueva(1);
        assert!(paso_objetivo(&mut store, motor.as_ref(), &data, &misiones, &o.id).unwrap());
        o = store.obtener(&o.id).unwrap();
        let c = o.tareas[0].checkpoint.clone().expect("Toda salida sin verificar guarda el candidato");
        assert_eq!(c.archivos_tocados, ["candidato.txt"]);
        if numero >= 2 {
            // Cierre abrupto: el estado no alcanzó a registrar el checkpoint.
            store.cambiar(&o.id, "simular_cierre", &mut |o| {
                o.tareas[0].estado = EstadoTarea::EnCurso; o.tareas[0].checkpoint = None; Ok(())
            }).unwrap();
            if numero == 3 {
                // Sin worktree ni metadato: solo queda el resultado con file_diffs completos.
                for f in fiber_rs::fases_git::listar_fases(&data) { f.eliminar_todo(&data); }
            } else {
                // Murió antes de guardar candidato o resultado: queda el trabajo en disco.
                fs::remove_file(data.join("objetivos-resultados").join(format!("{}.json", c.run_id))).unwrap();
                let f = fiber_rs::fases_git::listar_fases(&data).pop().unwrap();
                fs::write(data.join("fases-meta").join(format!("{}.json", c.run_id)), serde_json::to_vec(&f).unwrap()).unwrap();
            }
            fiber_rs::objetivo_reinicio::recuperar(&mut store, &data).unwrap();
            fiber_rs::fases_reconciliar::reconciliar(&mut store, &data).unwrap();
            assert!(store.obtener(&o.id).unwrap().tareas[0].checkpoint.is_some());
        }
        let accion = if numero == 1 || store.obtener(&o.id).unwrap().tareas[0].estado == EstadoTarea::Pendiente { "continuar" }
            else if numero == 2 { "reejecutar_fase" } else { "reintentar_fase" };
        comando(&data, motor.clone(), accion, json!({"id":o.id,"tarea":"fase","confirmado":true})).unwrap();
        assert!(paso_objetivo(&mut store, motor.as_ref(), &data, &misiones, &o.id).unwrap());
        let terminada = store.obtener(&o.id).unwrap();
        assert_eq!(terminada.tareas[0].estado, EstadoTarea::Verificada, "{}", terminada.tareas[0].motivo);
        assert_eq!(motor.llamadas.load(Ordering::SeqCst), 2);
        assert!(git_seguro(&repo, &["status", "--porcelain"]).unwrap().is_empty());
    }
}

#[test]
fn fallos_y_reinicios_continuan_desde_el_trabajo_guardado() {
    let raiz = std::env::temp_dir().join(format!("continuidad-{}", uuid::Uuid::new_v4()));
    recorrer(&raiz);
    fs::remove_dir_all(raiz).unwrap();
}
