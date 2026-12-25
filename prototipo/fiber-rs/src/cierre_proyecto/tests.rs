use super::*;
use crate::{
    objetivos::{NuevoObjetivo, Politica, TareaInput, Variante},
    safe_git::git_seguro,
};
use recorrido::{Accion, EstadoPaso, EvidenciaPaso};
use serde_json::json;

pub(super) fn proyecto(web: bool) -> (contexto::CarpetaTemporal, Objetivo) {
    let temp = contexto::CarpetaTemporal::nueva().unwrap();
    let repo = temp.0.join("repo");
    let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
    let archivo = if web { "index.html" } else { "package.json" };
    fs::write(
        repo.join(archivo),
        if web {
            "<h1>Panel</h1>"
        } else {
            r#"{"bin":"cli.ts"}"#
        },
    )
    .unwrap();
    git_seguro(&repo, &["add", "--", archivo]).unwrap();
    let arbol = git_seguro(&repo, &["write-tree"]).unwrap();
    let finalizado =
        crate::safe_git::commit_tree(&repo, &arbol, &base, "Entrega de prueba").unwrap();
    let plan = json!({"id":"1", "titulo":"Conectar el panel", "detalle":"Prueba objetivo", "area": if web { "frontend" } else { "backend" },
        "archivos":[archivo], "ruta_captura": web.then_some("/"),
        "endpoints": if web { vec![] } else { vec!["/salud"] }});
    let variante = Variante {
        agente: "codex".into(),
        manifiesto: json!({
            "schema":"orchestor.mission/v1",
            "project":{"id":"proyecto", "repo":repo, "base_commit":base, "test_command":"bun test"},
            "objective":"Construir el panel", "authorized_files":[archivo], "assignments":[],
            "datos_proyecto":{"plan_fase":plan, "pedido_aceptado":"Especificación aprobada"},
        }),
    };
    let mut o = NuevoObjetivo {
        solicitud_id: Uuid::new_v4().to_string(),
        titulo: "Panel de registros".into(),
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        politica: Politica::default(),
        tareas: vec![TareaInput {
            id: "fase-1".into(),
            criterio: "Conectar el panel".into(),
            depende_de: vec![],
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None,
            cuenta: None,
            variantes: vec![variante],
        }],
    }
    .construir();
    o.pausado = false;
    o.tareas[0].estado = EstadoTarea::Verificada;
    o.tareas[0].integrada_en = Some(finalizado);
    (temp, o)
}

fn borrador(web: bool) -> String {
    let pasos = if web {
        vec![
            json!({"ruta":"/","accion":"navegar","titulo":"Inicio","explicacion":"Se abre el panel."});
            4
        ]
    } else {
        vec![]
    };
    json!({"construido":["Un panel.","Un flujo."], "ejecucion":"Según la documentación.",
        "fases":["Se conectó el panel."], "pruebas":"Se usaron los resultados registrados.",
        "pendientes":"Sin más resultados registrados.", "pasos":pasos})
    .to_string()
}

#[test]
fn solo_fases_integradas_disparan_y_el_resumen_se_guarda_una_vez() {
    let (temp, mut o) = proyecto(true);
    let commit = o.tareas[0].integrada_en.take().unwrap();
    assert!(!pendiente(&temp.0, &o));
    ejecutar_con(
        &temp.0,
        &o,
        "cierre",
        |_, _| panic!("Aún falta integrar"),
        |_, _, _| unreachable!(),
    )
    .unwrap();
    o.tareas[0].integrada_en = Some(commit.clone());
    let run = Uuid::new_v4().to_string();
    o.tareas[0].mision = Some(run.clone());
    crate::objetivo_resultado::guardar_resultado(
        &temp.0,
        &crate::evidence::EvidenciaCorrida {
            run_id: run,
            project_id: "proyecto".into(),
            mode: "fase".into(),
            status: "VERIFIED".into(),
            objective: "Construir el panel".into(),
            changed_files: vec!["index.html".into()],
            provider_invocations: 1,
            receipts: vec![],
            audit_verdict: Some("PASS".into()),
            reason: None,
            error: None,
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
            extra: json!({"test_output":"1 prueba exitosa"}),
        },
    )
    .unwrap();
    assert!(pendiente(&temp.0, &o));
    ejecutar_con(
        &temp.0,
        &o,
        "cierre",
        |p, prompt| {
            assert!(p.web);
            for evidencia in [
                "Conectar el panel",
                &commit,
                "1 prueba exitosa",
                "PASS",
                "Especificación aprobada",
                "<h1>Panel</h1>",
            ] {
                assert!(
                    prompt.contains(evidencia),
                    "Falta {evidencia} en el contexto"
                );
            }
            assert_eq!(
                copia(p, |repo| fs::read_to_string(repo.join("index.html"))
                    .map_err(|e| e.to_string()))
                .unwrap(),
                "<h1>Panel</h1>"
            );
            (Ok(borrador(true)), vec![])
        },
        |_, pasos, progreso| {
            recorrido::ejecutar(pasos, progreso, |i, _| {
                if i == 1 {
                    Err("El navegador agotó el tiempo de espera.".into())
                } else {
                    Ok(EvidenciaPaso::Captura(format!("captura-simulada-{i}")))
                }
            })
        },
    )
    .unwrap();
    assert!(!pendiente(&temp.0, &o));
    ejecutar_con(
        &temp.0,
        &o,
        "otra",
        |_, _| panic!("Ya se redactó"),
        |_, _, _| unreachable!(),
    )
    .unwrap();
    let cierre = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(cierre.estado, EstadoCierre::Terminado, "{cierre:?}");
    assert!(cierre.terminado_en.as_deref().and_then(crate::objetivos::parsear_tiempo_rfc3339).is_some());
    assert_eq!(cierre.pasos[0].estado, EstadoPaso::Funciono);
    assert!(cierre.pasos[0].captura.is_some());
    assert_eq!(cierre.pasos[1].estado, EstadoPaso::Fallido);
    assert!(cierre.pasos[1].captura.is_none());
    assert_eq!(
        cierre.pasos[1].error.as_deref(),
        Some("El navegador agotó el tiempo de espera.")
    );
    let resumen = cierre.resumen.unwrap();
    assert!(resumen.contains(&commit));
    assert!(resumen.contains("Invocaciones reales registradas: 1"));
}

#[test]
fn sin_web_usa_get_y_comandos_informativos_del_bin_declarado() {
    let (temp, o) = proyecto(false);
    ejecutar_con(
        &temp.0,
        &o,
        "cierre",
        |p, _| {
            assert!(!p.web);
            (Ok(borrador(false)), vec![])
        },
        |_, pasos, progreso| {
            assert_eq!(
                pasos.iter().map(|p| p.accion).collect::<Vec<_>>(),
                [Accion::Get, Accion::Cli, Accion::Cli]
            );
            assert_eq!(pasos[0].ruta, "/salud");
            assert_eq!(pasos[1].texto.as_deref(), Some("--help"));
            recorrido::ejecutar(pasos, progreso, |_, _| {
                Ok(EvidenciaPaso::Respuesta {
                    texto: "Respuesta simulada".into(),
                    error: None,
                })
            })
        },
    )
    .unwrap();
    let cierre = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(cierre.estado, EstadoCierre::Terminado);
    assert_eq!(cierre.pasos.len(), 3);
    assert!(
        cierre
            .pasos
            .iter()
            .all(|p| p.respuesta.is_some() && p.captura.is_none())
    );
}

#[test]
fn cuota_difiere_el_cierre_y_el_presupuesto_impide_redactar() {
    let (temp, mut o) = proyecto(false);
    let reinicio = ahora_secs() + 3600;
    ejecutar_con(
        &temp.0,
        &o,
        "cierre",
        |_, _| {
            (
                Err(crate::cuota_espera::formatear_error(
                    "claude",
                    Some(reinicio),
                    "Cuota agotada",
                )),
                vec![],
            )
        },
        |_, _, _| unreachable!(),
    )
    .unwrap();
    let mut cierre = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(cierre.estado, EstadoCierre::EsperaCuota);
    assert_eq!(cierre.espera.as_ref().unwrap().hasta_unix, reinicio);
    assert!(!pendiente(&temp.0, &o));
    assert!(!o.pausado);
    assert_eq!(cierre.invocaciones(), 0);
    cierre.espera.as_mut().unwrap().hasta_unix = ahora_secs();
    cierre.guardar(&temp.0, &o.id).unwrap();
    assert!(pendiente(&temp.0, &o));
    o.politica.max_invocaciones = Some(1);
    cierre.uso_interrumpido = 1;
    cierre.guardar(&temp.0, &o.id).unwrap();
    ejecutar_con(
        &temp.0,
        &o,
        "otro",
        |_, _| panic!("Presupuesto agotado"),
        |_, _, _| unreachable!(),
    )
    .unwrap();
    assert_eq!(
        leer(&temp.0, &o.id).unwrap().unwrap().estado,
        EstadoCierre::Fallido
    );
    rehacer(&temp.0, &o).unwrap();
    o.politica.max_invocaciones = Some(2);
    ejecutar_con(
        &temp.0,
        &o,
        "otro",
        |_, _| (Ok(borrador(false)), vec![]),
        |_, _, _| Ok(vec![]),
    )
    .unwrap();
    assert_eq!(
        leer(&temp.0, &o.id).unwrap().unwrap().estado,
        EstadoCierre::Terminado
    );
}

fn borrador_humo() -> String {
    let mut b: serde_json::Value = serde_json::from_str(&borrador(true)).unwrap();
    b["pasos"][3]["esperado"] = json!("[data-testid=resultado]");
    b.to_string()
}

#[test]
fn el_backend_que_falla_impide_el_cierre_y_origina_una_fase_de_arreglo() {
    let (temp, mut o) = proyecto(true);
    o.tareas[0].entrada.variantes[0].manifiesto["assignments"] = json!([
        {"id":"desarrollo", "agent":"codex", "write_scope":["index.html"]}
    ]);
    ejecutar_con_compuerta(
        &temp.0, &o, "humo", true, &AtomicBool::new(false), real::lanzar, &mut |_,_| Err("Sin agente".into()),
        |_, _| (Ok(borrador_humo()), vec![]),
        |_, _, _| Err("El backend salió con código 1. RuntimeError: falta DATABASE_URL.".into()),
    ).unwrap();
    let c = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(c.estado, EstadoCierre::Fallido);
    assert!(c.terminado_en.is_none());
    assert!(pendiente(&temp.0, &o));
    let (commit, error) = (c.commit.unwrap(), c.error_recorrido.unwrap());
    assert!(agregar_reparacion(&mut o, &commit, &error).unwrap());
    assert!(!agregar_reparacion(&mut o, &commit, &error).unwrap());
    assert!(!pendiente(&temp.0, &o));
    assert_eq!(o.estado(), crate::objetivos::EstadoObjetivo::EnCurso);
    assert_eq!(o.tareas[1].entrada.criterio, "Hacer funcionar la app completa");
    assert_eq!(o.tareas[1].entrada.depende_de, ["fase-1"]);
    assert!(o.tareas[1].motivo.contains("RuntimeError: falta DATABASE_URL"));
    assert!(o.lista(1));
}

#[test]
fn el_servicio_que_requiere_instalacion_bloquea_y_explica_como_continuar() {
    let (temp, o) = proyecto(true);
    let entorno = temp.0.join("entorno");
    fs::create_dir(&entorno).unwrap();
    fs::write(entorno.join("quimera.arranque.json"), r#"
        {"requisitos_sistema":[{"programa":"quimera-test-postgres-inexistente",
        "servicio":"PostgreSQL","comando":"brew install postgresql@16"}]}
    "#).unwrap();
    ejecutar_con_compuerta(
        &temp.0, &o, "humo", true, &AtomicBool::new(false), real::lanzar, &mut |_,_| Err("Sin agente".into()),
        |_, _| (Ok(borrador_humo()), vec![]),
        |_, _, _| crate::arranque_proyecto::con_app(&entorno, &AtomicBool::new(false), 8000, |_, _| {
            panic!("No debe arrancar sin el requisito del sistema")
        }),
    ).unwrap();
    let c = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(c.estado, EstadoCierre::Fallido);
    assert!(c.terminado_en.is_none());
    assert!(c.error_recorrido.is_none());
    assert!(!pendiente(&temp.0, &o));
    let aviso = c.error.unwrap();
    assert!(aviso.contains("Falta PostgreSQL"));
    assert!(aviso.contains("brew install postgresql@16"));
}

#[test]
fn el_recorrido_fallido_se_repite_tras_integrar_una_reparacion() {
    let (temp, mut o) = proyecto(true);
    o.tareas[0].entrada.variantes[0].manifiesto["assignments"] = json!([
        {"id":"desarrollo", "agent":"codex", "write_scope":["index.html"]}
    ]);
    ejecutar_con_compuerta(&temp.0, &o, "fallo", true, &AtomicBool::new(false), real::lanzar, &mut |_,_| Err("Sin agente".into()),
        |_, _| (Ok(borrador_humo()), vec![]),
        |_, pasos, progreso| recorrido::ejecutar(pasos, progreso, |_, _| Err("HTTP 500".into())),
    ).unwrap();
    let fallido = leer(&temp.0, &o.id).unwrap().unwrap();
    let anterior = fallido.commit.unwrap();
    assert!(agregar_reparacion(&mut o, &anterior, &fallido.error_recorrido.unwrap()).unwrap());
    let repo = temp.0.join("repo");
    let arbol = git_seguro(&repo, &["write-tree"]).unwrap();
    let nuevo = crate::safe_git::commit_tree(&repo, &arbol, &anterior, "Reparación de prueba").unwrap();
    o.tareas[1].estado = EstadoTarea::Verificada;
    o.tareas[1].integrada_en = Some(nuevo.clone());
    assert!(pendiente(&temp.0, &o));
    ejecutar_con_compuerta(&temp.0, &o, "repetido", true, &AtomicBool::new(false), real::lanzar, &mut |_,_| Err("Sin agente".into()),
        |p, _| {
            assert_eq!(p.commit, nuevo);
            let mut b: serde_json::Value = serde_json::from_str(&borrador_humo()).unwrap();
            b["fases"] = json!(["Panel", "Reparación"]);
            (Ok(b.to_string()), vec![])
        },
        |_, pasos, progreso| recorrido::ejecutar(pasos, progreso, |i, _| Ok(EvidenciaPaso::Captura(i.to_string()))),
    ).unwrap();
    let cierre = leer(&temp.0, &o.id).unwrap().unwrap();
    assert_eq!(cierre.estado, EstadoCierre::Terminado);
    assert_eq!(cierre.commit, Some(nuevo));
    assert!(cierre.humo_superado);
    assert!(cierre.error_recorrido.is_none());
    assert!(!pendiente(&temp.0, &o));
}

#[test]
fn permite_verificar_un_cierre_web_anterior_a_la_compuerta() {
    let (temp, o) = proyecto(true);
    ejecutar_con(
        &temp.0, &o, "legacy",
        |_, _| (Ok(borrador(true)), vec![]),
        |_, pasos, progreso| recorrido::ejecutar(pasos, progreso, |_, _| Ok(EvidenciaPaso::Captura("id".into()))),
    ).unwrap();
    assert!(!leer(&temp.0, &o.id).unwrap().unwrap().humo_superado);
    rehacer(&temp.0, &o).unwrap();
    let anterior = leer(&temp.0, &o.id).unwrap().unwrap();
    assert!(anterior.resumen.is_none());
    assert!(anterior.terminado_en.is_none());
    assert!(pendiente(&temp.0, &o));
}

#[path = "tests_real.rs"]
mod pruebas_reales;

#[path="tests_auditoria.rs"]
mod pruebas_auditoria;
