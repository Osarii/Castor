use super::*;

fn entrada() -> NuevoObjetivo {
    serde_json::from_value(json!({
        "solicitud_id":uuid::Uuid::new_v4().to_string(), "titulo":"Cambiar la web",
        "politica":{"modo":"supervisado","intentos_por_agente":3,"intentos_totales":6,"sustituciones":0,"estancamiento":2},
        "tareas":[{"id":"principal","criterio":"Crear la web", "revision_manual":true,
            "variantes":[{"agente":"codex","manifiesto":{
                "schema":"orchestor.mission/v1", "project":{"id":"web","repo":"/tmp/web","base_commit":"a".repeat(40)},
                "objective":"Crear la web", "authorized_files":["src/main.ts"],
                "assignments":[{"id":"principal","agent":"codex","write_scope":["src/main.ts"]}]
            }}]}]
    })).unwrap()
}

#[test]
fn politica_por_modo_y_tope_total() {
    for (modo, reparaciones, llamadas, manual, alcance) in [
        (ModoPermisos::Completo, 10, 96, true, "src/main.ts"),
        (ModoPermisos::Medio, 3, 32, true, "src/main.ts"),
        (ModoPermisos::Estricto, 0, 3, true, "src/main.ts"),
    ] {
        let mut e = entrada();
        e.politica.permisos = Some(modo);
        aplicar(&mut e, true).unwrap();
        e.validar().unwrap();
        assert_eq!(e.politica.max_invocaciones, Some(600));
        assert_eq!(e.tareas[0].revision_manual, manual);
        assert_eq!(e.politica.modo, Modo::Supervisado);
        let m = &e.tareas[0].variantes[0].manifiesto;
        assert_eq!(m["budget"]["max_repairs"], reparaciones);
        assert_eq!(m["budget"]["max_provider_invocations"], llamadas);
        assert_eq!(m["authorized_files"], json!([alcance]));
        assert_eq!(m["assignments"][0]["write_scope"], json!([alcance]));
    }
}

#[test]
fn modos_autonomos_respetan_revision_y_medio_aprueba_todas_las_raices() {
    for modo in [ModoPermisos::Completo, ModoPermisos::Medio] {
        let mut e = entrada();
        e.politica.modo = Modo::AutonomoControlado;
        e.politica.permisos = Some(modo);
        e.tareas[0].revision_manual = false;
        let mut raiz = e.tareas[0].clone();
        raiz.id = "otra-raiz".into();
        let mut dependiente = raiz.clone();
        dependiente.id = "dependiente".into();
        dependiente.depende_de = vec!["principal".into()];
        let mut manual = dependiente.clone();
        manual.id = "manual".into();
        manual.revision_manual = true;
        e.tareas.extend([raiz, dependiente, manual]);
        aplicar(&mut e, true).unwrap();
        e.validar().unwrap();
        assert_eq!(e.politica.modo, Modo::AutonomoControlado);
        for t in &e.tareas[..2] { assert_eq!(t.revision_manual, modo == ModoPermisos::Medio); }
        assert!(!e.tareas[2].revision_manual);
        assert!(e.tareas[3].revision_manual);
        assert_eq!(e.tareas[0].variantes[0].manifiesto["authorized_files"], json!(["**"]));
        assert_eq!(e.tareas[3].variantes[0].manifiesto["authorized_files"], json!(["src/main.ts"]));
        let mut obj = e.construir();
        obj.pausado = false;
        assert_eq!(obj.lista(0), modo == ModoPermisos::Completo);
        obj.tareas[0].intento_aprobado = true;
        assert!(obj.lista(0));
    }
}

#[test]
fn predeterminado_completo_y_legacy_no_se_migra() {
    for valor in [None, Some(json!(null))] {
        let e = entrada();
        let mut json = serde_json::to_value(e).unwrap();
        if let Some(valor) = valor { json["politica"]["permisos"] = valor; }
        let mut nuevo = serde_json::from_value(json).unwrap();
        aplicar(&mut nuevo, true).unwrap();
        assert_eq!(nuevo.politica.permisos, Some(ModoPermisos::Completo));
    }
    let original = entrada().construir();
    let releido: Objetivo = serde_json::from_value(serde_json::to_value(&original).unwrap()).unwrap();
    assert_eq!(original, releido);
    assert!(releido.politica.permisos.is_none());
}

#[test]
fn modos_desconocidos_se_rechazan_sin_ampliar_permisos() {
    for modo in ["strict", "estricto ", "desconocido"] {
        let mut datos = serde_json::to_value(entrada()).unwrap();
        datos["politica"]["permisos"] = json!(modo);
        assert!(serde_json::from_value::<NuevoObjetivo>(datos).is_err());
        let mut objetivo = entrada().construir();
        let previo = objetivo.clone();
        assert!(cambiar_datos(&mut objetivo, &json!({"modo":modo,"confirmado":true,"archivos":["src/a.rs"]}))
            .unwrap_err().contains("Modo inválido"));
        assert_eq!(objetivo, previo);
    }
}

#[test]
fn completo_exige_confirmacion_estricto_exige_rutas_y_conserva_aceptacion() {
    let mut e = entrada();
    e.politica.permisos = Some(ModoPermisos::Completo);
    let original = e.clone();
    assert!(aplicar(&mut e, false).is_err());
    assert_eq!(e, original);
    e.tareas[0].archivos_aceptacion = vec!["tests/aceptacion.ts".into()];
    assert!(aplicar(&mut e, true).is_err());
    e = entrada();
    e.tareas[0].archivos_aceptacion = vec!["tests/aceptacion.ts".into()];
    e.politica.permisos = Some(ModoPermisos::Estricto);
    aplicar(&mut e, false).unwrap();
    assert_eq!(e.tareas[0].archivos_aceptacion, ["tests/aceptacion.ts"]);
    e.tareas[0].variantes[0].manifiesto["authorized_files"] = json!(["src/**"]);
    assert!(aplicar(&mut e, false).is_err());
}

#[test]
fn cambio_explicito_atomico_conserva_limites_y_revoca_aprobacion() {
    let mut o = entrada().construir();
    o.politica.max_invocaciones = Some(120);
    o.tareas[0].intento_aprobado = true;
    let original = o.clone();
    assert!(cambiar(&mut o, ModoPermisos::Completo, false, &[]).is_err());
    assert_eq!(o, original);
    cambiar(&mut o, ModoPermisos::Medio, true, &[]).unwrap();
    assert!(o.pausado);
    assert_eq!(o.revision_plan, 1);
    assert_eq!(o.politica.max_invocaciones, Some(120));
    assert!(!o.tareas[0].intento_aprobado);
    let antes = o.clone();
    assert!(cambiar(&mut o, ModoPermisos::Estricto, true, &["../fuera".into()]).is_err());
    assert_eq!(o, antes);
    cambiar(&mut o, ModoPermisos::Estricto, true, &["index.html".into()]).unwrap();
    assert!(o.tareas[0].entrada.revision_manual);
    for ruta in [".git/config", ".env", "llave.pem", "/tmp/fuera"] {
        assert!(cambiar(&mut o, ModoPermisos::Estricto, true, &[ruta.into()]).is_err(), "{ruta}");
    }
    o.pausado = false;
    assert!(cambiar(&mut o, ModoPermisos::Medio, true, &[]).is_err());
}

#[test]
fn no_cambia_evidencia_ni_objetivo_en_curso() {
    let mut o = entrada().construir();
    o.tareas[0].estado = EstadoTarea::EnCurso;
    assert!(cambiar(&mut o, ModoPermisos::Medio, true, &[]).is_err());
    o.tareas[0].estado = EstadoTarea::Verificada;
    assert!(cambiar(&mut o, ModoPermisos::Medio, true, &[]).is_err());
}

#[test]
fn comando_crea_previsualiza_y_reanuda_todos_los_modos() {
    use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
    for modo in [ModoPermisos::Completo, ModoPermisos::Medio, ModoPermisos::Estricto] {
        let data = std::env::temp_dir().join(format!("permisos-comando-{}", uuid::Uuid::new_v4()));
        let mut e = entrada();
        e.politica.permisos = Some(modo);
        let id = e.solicitud_id.clone();
        let mut datos = serde_json::to_value(e).unwrap();
        let ejecutor = std::sync::Arc::new(crate::runner::EjecutorFailClosed);
        datos["permisos_confirmados"] = json!(true);
        let previa = crate::autonomia::comando(&data, ejecutor.clone(), "previsualizar", datos.clone()).unwrap();
        assert_eq!(previa["politica"]["permisos"], json!(modo));
        assert_eq!(previa["politica"]["modo"], json!("supervisado"));
        let creado = crate::autonomia::comando(&data, ejecutor.clone(), "crear", datos.clone()).unwrap();
        assert_eq!(creado["politica"]["permisos"], json!(modo));
        assert_eq!(creado["invocaciones_reservadas"], 0);
        let repetido = crate::autonomia::comando(&data, ejecutor.clone(), "crear", datos).unwrap();
        assert_eq!(creado, repetido);
        crate::autonomia::comando(&data, ejecutor, "continuar", json!({"id":id,"confirmado":true})).unwrap();
        let o = JsonObjetivosStore::abrir(&data).unwrap().obtener(&id).unwrap();
        assert!(!o.pausado);
        assert_eq!(o.politica.modo, Modo::Supervisado);
        assert!(o.tareas[0].entrada.revision_manual);
        assert!(!o.lista(0), "Continuar no sustituye la aprobación por fase del Coordinador");
        assert_eq!(o.tareas[0].entrada.variantes[0].manifiesto["authorized_files"], json!(["src/main.ts"]));
        std::fs::remove_dir_all(data).unwrap();
    }
}

#[test]
fn despacho_serial_y_concurrente_llevan_el_modo_al_ejecutor() {
    use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
    use crate::runner::EjecutorMision;
    use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}};
    struct Captura { modo: Option<ModoPermisos>, llamadas: AtomicUsize }
    impl EjecutorMision for Captura {
        fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
            panic!("Se requiere el manifiesto con su política efectiva")
        }
        fn ejecutar_manifiesto(&self, m: &crate::mission::ManifiestoMision, _: &str, _: &Arc<AtomicBool>) -> Result<crate::evidence::EvidenciaCorrida, String> {
            assert_eq!(m.turno.permisos, self.modo);
            self.llamadas.fetch_add(1, Ordering::SeqCst);
            Err("Interrupción de prueba antes de invocar agentes".into())
        }
    }
    for modo in [None, Some(ModoPermisos::Completo), Some(ModoPermisos::Medio), Some(ModoPermisos::Estricto)] {
        for concurrencia in [1, 2] {
            let base = std::env::temp_dir().join(format!("permisos-despacho-{}", uuid::Uuid::new_v4()));
            let repo = base.join("repo");
            let sha = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
            let mut e = entrada();
            e.politica.permisos = modo;
            e.politica.concurrencia_maxima_fases = concurrencia;
            e.politica.intentos_totales = 1;
            e.politica.intentos_por_agente = 1;
            let m = &mut e.tareas[0].variantes[0].manifiesto;
            m["project"]["repo"] = json!(repo);
            m["project"]["base_commit"] = json!(sha);
            if modo.is_some() { aplicar(&mut e, true).unwrap(); }
            else { e.politica.modo = Modo::AutonomoControlado; }
            let mut o = e.construir();
            o.pausado = false;
            o.tareas[0].intento_aprobado = true;
            let mut store = JsonObjetivosStore::abrir(&base.join("datos")).unwrap();
            store.crear(&o).unwrap();
            let captura = Captura { modo, llamadas: AtomicUsize::new(0) };
            crate::autonomia::paso_objetivo(&mut store, &captura, &base.join("datos"), &crate::misiones_activas::MisionesActivas::nueva(2), &o.id).unwrap();
            assert_eq!(captura.llamadas.load(Ordering::SeqCst), 1);
            drop(store);
            std::fs::remove_dir_all(base).unwrap();
        }
    }
}
