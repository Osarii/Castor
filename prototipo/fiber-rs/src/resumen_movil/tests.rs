use super::*;
use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use serde_json::json;

const SECRETO: &str = "/Users/persona/repositorio-privado";

pub(crate) fn dir() -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("quimera-movil-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

pub(crate) fn objetivo(data: &Path, estados: &[EstadoTarea]) -> Objetivo {
    let tareas = (1..=estados.len()).map(|n| TareaInput {
        id: format!("fase-{n}"), criterio: format!("Instrucciones internas {n}"), depende_de: vec![], revision_manual: false,
        archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
        variantes: vec![Variante { agente: "codex".into(), manifiesto: json!({
            "schema":"orchestor.mission/v1", "project":{"id":"p", "repo":SECRETO, "base_commit":"a".repeat(40), "test_command":"true"},
            "objective":"prueba", "assignments":[{"id":"a", "agent":"codex", "write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"], "budget":{"max_provider_invocations":3,"max_repairs":0},
            "datos_proyecto":{"plan_fase":{"titulo":format!("Pantalla {n}")}}
        }) }],
    }).collect();
    let mut o = NuevoObjetivo {
        cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
        solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Brújula Tica".into(), tareas,
        politica: Politica { modo: Modo::AutonomoControlado, ..Politica::default() },
    }.construir();
    o.pausado = false;
    for (t, e) in o.tareas.iter_mut().zip(estados) { t.estado = e.clone(); t.motivo.clear(); }
    StorePorOperacion::nuevo(data.to_path_buf()).crear(&o).unwrap();
    o
}

fn vista(o: &Objetivo) -> ProyectoMovil { resumir(Path::new("/inexistente"), o, false) }
fn nombres(p: &ProyectoMovil) -> Vec<(AccionMovil, Option<&str>)> {
    p.acciones.iter().map(|a| (a.accion, a.fase.as_deref())).collect()
}

#[test]
fn una_fase_en_curso_permite_pausar_y_cancelar_solo_esa_fase() {
    let d = dir();
    let p = vista(&objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::EnCurso, EstadoTarea::Pendiente]));
    assert_eq!(p.estado, EstadoProyectoMovil::Trabajando);
    assert_eq!(p.fase_actual, Some(1));
    assert_eq!(p.fases[1].titulo, "Pantalla 2");
    assert_eq!(p.agente.as_deref(), Some("Codex"));
    assert_eq!(nombres(&p), [(AccionMovil::Pausar, None), (AccionMovil::CancelarFase, Some("fase-2"))]);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn una_revision_incompleta_pide_atencion_y_ofrece_volver_a_auditar() {
    let d = dir();
    let mut o = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::AuditoriaIncompleta]);
    o.tareas[1].motivo = "AUDIT_DIFF_TRUNCADO: 23 archivos".into();
    let p = vista(&o);
    assert_eq!(p.estado, EstadoProyectoMovil::Atencion);
    assert_eq!(nombres(&p), [(AccionMovil::VolverAAuditar, Some("fase-2"))]);
    let aviso = p.aviso.unwrap();
    assert!(aviso.detalle.contains("por partes"), "{}", aviso.detalle);
    assert!(aviso.revisor.is_some());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn continuar_sigue_la_misma_regla_que_el_motor() {
    let d = dir();
    let mut o = objetivo(&d, &[EstadoTarea::Fallida]);
    assert_eq!(nombres(&vista(&o)), [(AccionMovil::Continuar, Some("fase-1"))]);
    // Una aprobación que el motor no permite reintentar se resuelve en la Mac.
    o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
    o.tareas[0].motivo = "Esperando autorización".into();
    assert_eq!(crate::fases_integracion::admite_reintento(&o, &o.tareas[0]), false);
    let p = vista(&o);
    assert!(p.acciones.is_empty());
    assert_eq!(p.estado, EstadoProyectoMovil::Atencion);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn un_proyecto_pausado_se_continua_entero_y_uno_cerrado_no_admite_nada() {
    let d = dir();
    let mut o = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::Pendiente]);
    o.pausado = true;
    let p = vista(&o);
    assert_eq!(p.estado, EstadoProyectoMovil::Pausado);
    assert_eq!(nombres(&p), [(AccionMovil::Continuar, None)]);
    o.cancelado = true;
    assert_eq!(vista(&o).estado, EstadoProyectoMovil::Cancelado);
    assert!(vista(&o).acciones.is_empty());
    o.cancelado = false;
    o.tareas[1].estado = EstadoTarea::Verificada;
    assert_eq!(vista(&o).estado, EstadoProyectoMovil::Terminado);
    assert!(vista(&o).acciones.is_empty());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn no_expone_rutas_instrucciones_ni_registros() {
    let d = dir();
    let o = objetivo(&d, &[EstadoTarea::Fallida, EstadoTarea::Pendiente]);
    let mut store = StorePorOperacion::nuevo(d.clone());
    store.cambiar(&o.id, "preparar", &mut |o| {
        o.tareas[0].motivo = format!("stderr: {{\"ruta\":\"{SECRETO}\"}} TESTS_EXEC_FAILED");
        Ok(())
    }).unwrap();
    let texto = serde_json::to_string(&(listar(&d, &|_| false).unwrap(), detalle(&d, &o.id, false).unwrap().unwrap())).unwrap();
    for privado in [SECRETO, "Instrucciones internas", "TESTS_EXEC_FAILED", "manifiesto", "authorized_files", "stderr"] {
        assert!(!texto.contains(privado), "se expuso {privado}: {texto}");
    }
    assert!(detalle(&d, "otro", false).unwrap().is_none());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn recorta_textos_largos_sin_partir_caracteres() {
    assert_eq!(recortar("  uno \n dos ", 20), "uno dos");
    let corto = recortar(&"ñ".repeat(50), 10);
    assert_eq!(corto.chars().count(), 10);
    assert!(corto.ends_with('…'));
}

#[test]
fn una_pregunta_llega_completa_y_solo_se_responde_la_vigente() {
    let d = dir();
    let creado = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::Pendiente]);
    let larga = format!("¿Cuál opción preferís?\n1. Mapa en {SECRETO}/mapa\n2. {}", "lista ".repeat(150));
    let mision = uuid::Uuid::new_v4().to_string();
    let mut store = StorePorOperacion::nuevo(d.clone());
    store.cambiar(&creado.id, "preguntar", &mut |o| {
        o.tareas[1].estado = EstadoTarea::EsperandoAprobacion;
        o.tareas[1].motivo = format!("CEREBRO_PREGUNTA: {larga}");
        o.tareas[1].mision = Some(mision.clone());
        Ok(())
    }).unwrap();
    let p = listar(&d, &|_| false).unwrap().remove(0);
    let aviso = p.aviso.unwrap();
    let pregunta = aviso.pregunta.unwrap();
    assert_eq!((aviso.fase.as_str(), pregunta.mision.as_str()), ("fase-2", mision.as_str()));
    assert!(pregunta.texto.starts_with("¿Cuál opción preferís?\n1. Mapa en "), "{}", pregunta.texto);
    assert!(pregunta.texto.chars().count() > MAX_DETALLE && !pregunta.texto.contains(SECRETO));

    let datos = |fase: &str, mision: &str| datos_respuesta(&d, &creado.id, fase, mision, "La 2").unwrap();
    let vigente = datos("fase-2", &mision).unwrap();
    assert_eq!((vigente["repo"].as_str(), vigente["respuesta"].as_str()), (Some(SECRETO), Some("La 2")));
    assert!(datos("fase-1", &mision).is_none());
    assert!(datos("fase-2", "otra").is_none());
    assert!(datos_respuesta(&d, "otro", "fase-2", &mision, "La 2").unwrap().is_none());
    store.cambiar(&creado.id, "cancelar", &mut |o| { o.cancelado = true; Ok(()) }).unwrap();
    assert!(datos("fase-2", &mision).is_none());
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn canceladas_solo_si_no_hay_otra_vigente() {
    let d = dir();
    let cancelar = |o: &Objetivo| StorePorOperacion::nuevo(d.clone()).cambiar(&o.id, "cancelar", &mut |o| {
        o.cancelado = true;
        Ok(())
    }).unwrap();
    let a = objetivo(&d, &[EstadoTarea::Pendiente]);
    cancelar(&a);
    let contar = || listar(&d, &|_| false).unwrap().len();
    assert_eq!(contar(), 1);
    let b = objetivo(&d, &[EstadoTarea::Pendiente]);
    assert_eq!(contar(), 1);
    assert!(detalle(&d, &a.id, false).unwrap().is_some());
    cancelar(&b);
    assert_eq!(contar(), 2);
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn rondas_por_carpeta() {
    let d = dir();
    let mut a = objetivo(&d, &[EstadoTarea::Pendiente, EstadoTarea::Pendiente]);
    assert!(listar(&d, &|_| false).unwrap()[0].grupo.is_none());
    let mut b = objetivo(&d, &[EstadoTarea::Pendiente]);
    let lista = listar(&d, &|_| false).unwrap();
    assert_eq!(lista[0].grupo.as_ref().unwrap().id, lista[1].grupo.as_ref().unwrap().id);
    assert_eq!(detalle(&d, &a.id, false).unwrap().unwrap().proyecto.grupo,
        lista.iter().find(|p| p.id == a.id).unwrap().grupo);
    assert!(!serde_json::to_string(&lista).unwrap().contains(SECRETO));
    a.creado_en = "2025".into();
    b.creado_en = "2027".into();
    b.tareas[0].entrada.variantes[0].manifiesto["project"]["repo"] = json!(format!(" {SECRETO}/\\ "));
    let mut medio = b.clone();
    medio.creado_en = "2026".into();
    medio.cancelado = true;
    let mut rondas = [b, medio, a];
    let numeros = |os: &[Objetivo]| agrupar(os).into_iter().map(|g| g.map(|x| x.ronda)).collect::<Vec<_>>();
    assert_eq!(numeros(&rondas), [Some(2), None, Some(1)]);
    assert_eq!(agrupar(&rondas)[0].as_ref().unwrap().id, rondas[2].id);
    for o in &mut rondas { o.cancelado = true; }
    assert_eq!(numeros(&rondas), [Some(3), Some(2), Some(1)]);
    rondas[0].tareas[0].entrada.variantes[0].manifiesto["project"]["repo"] = json!("otra");
    assert_eq!(numeros(&rondas), [None, Some(2), Some(1)]);
    rondas[2].tareas[1].entrada.variantes[0].manifiesto["project"]["repo"] = json!("otra");
    assert_eq!(numeros(&rondas), [None, None, None]);
    std::fs::remove_dir_all(d).unwrap();
}
