use super::*;

struct Motor { data: PathBuf }
impl EjecutorMision for Motor {
    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<fiber_rs::evidence::EvidenciaCorrida, String> { unreachable!("requiere manifiesto") }
    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run: &str, cancelar: &Arc<AtomicBool>) -> Result<fiber_rs::evidence::EvidenciaCorrida, String> {
        let ruta = Path::new(&m.project.repo);
        fiber_rs::dependencias_stack::reutilizar_modulos_principal(ruta)?;
        let numero = (1..=3).find(|n| m.authorized_files.contains(&format!("src/fase{n}.ts"))).unwrap();
        let cfg = ConfigAgentes { claude_bin:"fake-claude".into(), codex_bin:"fake-codex".into(), agy_bin:"fake-agy".into(),
            home_dir:self.data.join("home"), codex_home:self.data.join("codex"), claude_config_dir:self.data.join("claude"), agy_home:self.data.join("agy"),
            worktree:ruta.to_owned(), permitir_llavero_agy:false };
        EjecutorAgentes::nuevo(cfg, m.clone(), vec!["bun".into(),"test".into()], false, Arc::new(Agentes { numero, pedir:numero == 2 }))
            .con_directorio_actividad(Some(self.data.clone())).ejecutar(run, &m.project.id, &m.objective, cancelar)
    }
}

pub(super) fn recorrer(raiz: &Path, texto: &serde_json::Value) {
    use fiber_rs::{objetivos::{Politica, Modo, EstadoObjetivo}, permisos::ModoPermisos};
    let repo = raiz.join("proyecto-persistente"); let data = raiz.join("datos-persistentes");
    inicializar_repo_desechable(&repo).unwrap();
    let plan = fiber_rs::plan_stack::leer(&texto.to_string()).unwrap();
    let llamadas = Arc::new(AtomicUsize::new(0));
    crate::instalador_plan::instalar_con_opciones(&repo, &plan, &OpcionesInstalacion::con_ejecutor(Gestor(llamadas.clone()))).unwrap();
    let base = head_sha(&repo).unwrap();
    let mut m = manifiesto(&repo, &base, 1);
    m.authorized_files = plan.fases.iter().flat_map(|f| f.archivos.clone()).collect();
    m.assignments[0].write_scope = m.authorized_files.clone();
    let plantilla: NuevoObjetivo = serde_json::from_value(json!({"solicitud_id":uuid::Uuid::new_v4(),"titulo":"Mini Tickets persistente",
        "politica":Politica { permisos:Some(ModoPermisos::Medio), modo:Modo::AutonomoControlado, concurrencia_maxima_fases:1, ..Default::default() },
        "tareas":[{"id":"base","criterio":"Mini Tickets","variantes":[{"agente":"codex","manifiesto":m}]}]})).unwrap();
    let mut entrada = fiber_rs::objetivo_fases::crear_por_fases(plantilla, &plan.fases).unwrap();
    fiber_rs::permisos::aplicar(&mut entrada, true).unwrap();
    let mut o = entrada.construir();
    o.autorizar_plan_inicial().unwrap(); o.pausado = false;
    let mut store = crate::dependencias::fases::Store::con_instalador(data.clone(), OpcionesInstalacion::con_ejecutor(Gestor(llamadas.clone())));
    store.crear(&o).unwrap();
    let motor = Motor { data:data.clone() };
    let misiones = fiber_rs::misiones_activas::MisionesActivas::nueva(1);
    for _ in 0..20 {
        fiber_rs::autonomia::paso_objetivo(&mut store, &motor, &data, &misiones, &o.id).unwrap();
        o = store.obtener(&o.id).unwrap();
        if o.estado() == EstadoObjetivo::Verificado { break; }
    }
    assert_eq!(o.estado(), EstadoObjetivo::Verificado, "{:?}", o.tareas.iter().map(|t| (&t.estado, &t.motivo)).collect::<Vec<_>>());
    assert!(o.tareas.iter().all(|t| t.integrada_en.is_some()));
    assert_eq!(o.tareas[1].intentos, 2, "una solicitud y un único reintento");
    assert_eq!(llamadas.load(Ordering::SeqCst), 2, "instalación inicial y zod fuera de Fiber");
    assert!(git_seguro(&repo, &["status","--porcelain"]).unwrap().is_empty());
}
