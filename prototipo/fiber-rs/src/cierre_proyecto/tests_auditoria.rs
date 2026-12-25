use super::*;

fn cerrar(data: &Path, o: &Objetivo, auditar: &mut auditoria::Invocar) -> CierreProyecto {
    ejecutar_con_compuerta(
        data,
        o,
        "final",
        false,
        &AtomicBool::new(false),
        real::lanzar,
        auditar,
        |_, _| {
            let mut b: serde_json::Value = serde_json::from_str(&borrador(false)).unwrap();
            b["fases"] = json!(vec!["Hecho"; o.tareas.len()]);
            (Ok(b.to_string()), vec![])
        },
        |_, _, _| Ok(vec![]),
    )
    .unwrap();
    leer(data, &o.id).unwrap().unwrap()
}

fn informe(niveles: &[&str]) -> Result<auditoria::Respuesta, String> {
    let hallazgos:Vec<_> = niveles.iter().enumerate().map(|(i,g)|json!({
        "gravedad":g,"archivo":"package.json","linea":1,"problema":format!("defecto {i}"),"evidencia":"dato"
    })).collect();
    serde_json::from_value(json!({"skills":[],"hallazgos":hallazgos})).map_err(|e| e.to_string())
}

#[test]
fn una_reparacion_con_todas_las_altas_y_segunda_pasada() {
    let (temp, mut o) = proyecto(false);
    o.tareas[0].entrada.variantes[0].manifiesto["assignments"] = json!([
        {"id":"desarrollo","agent":"codex","write_scope":["package.json"]}
    ]);
    let c = cerrar(&temp.0, &o, &mut |_, _| informe(&["alta", "media", "alta"]));
    let error = c.error_recorrido.unwrap();
    assert!(
        error.contains("defecto 0") && error.contains("defecto 2") && !error.contains("defecto 1")
    );
    let anterior = c.commit.unwrap();
    assert!(agregar_reparacion(&mut o, &anterior, &error).unwrap());
    let repo = temp.0.join("repo");
    let arbol = git_seguro(&repo, &["write-tree"]).unwrap();
    let nuevo = crate::safe_git::commit_tree(&repo, &arbol, &anterior, "Corrección").unwrap();
    o.tareas[1].estado = EstadoTarea::Verificada;
    o.tareas[1].integrada_en = Some(nuevo.clone());
    let segunda = cerrar(&temp.0, &o, &mut |_, _| informe(&["alta"]));
    assert!(segunda.error_recorrido.is_none());
    assert_eq!(segunda.auditoria_final.unwrap().commit, nuevo);
    assert!(segunda.resumen.unwrap().contains("defecto 0"));
    assert!(!agregar_reparacion(&mut o, &nuevo, &error).unwrap());
    assert!(!pendiente(&temp.0, &o));
}

#[test]
fn medias_y_bajas_solo_resumen_y_commit_unico() {
    let (temp, o) = proyecto(false);
    let mut c = cerrar(&temp.0, &o, &mut |_, _| informe(&["media", "baja"]));
    assert!(c.error_recorrido.is_none());
    assert!(c.resumen.as_ref().unwrap().contains("defecto 1"));
    c.estado = EstadoCierre::Fallido;
    c.guardar(&temp.0, &o.id).unwrap();
    rehacer(&temp.0, &o).unwrap();
    let c = cerrar(&temp.0, &o, &mut |_, _| panic!());
    assert_eq!(c.estado, EstadoCierre::Terminado);
    assert_eq!(c.auditoria_final.unwrap().hallazgos.len(), 2);
}

#[test]
fn cuota_espera_y_conserva_el_motivo() {
    let (temp, o) = proyecto(false);
    let mut c = cerrar(&temp.0, &o, &mut |_, _| {
        Err(crate::cuota_espera::formatear_error(
            "codex",
            Some(ahora_secs() + 60),
            "Cuota",
        ))
    });
    assert_eq!(c.estado, EstadoCierre::EsperaCuota);
    c.espera.as_mut().unwrap().hasta_unix = 0;
    c.guardar(&temp.0, &o.id).unwrap();
    let mut otra = cerrar(&temp.0, &o, &mut |_, _| {
        Err(crate::cuota_espera::formatear_error("codex", None, "Cuota"))
    });
    assert_eq!(otra.estado, EstadoCierre::EsperaCuota);
    assert_eq!(otra.espera.as_ref().unwrap().agente, "codex");
    otra.espera.as_mut().unwrap().hasta_unix = 0;
    otra.guardar(&temp.0, &o.id).unwrap();
    let fin = cerrar(&temp.0, &o, &mut |_, _| informe(&["media"]));
    assert_eq!(fin.estado, EstadoCierre::Terminado);
    assert!(fin.espera.is_none());
    let resultado = fin.auditoria_final.unwrap();
    assert!(resultado.error.is_none());
    assert_eq!(resultado.hallazgos.len(), 1);
    assert!(fin.resumen.unwrap().contains("defecto 0"));
}

#[test]
fn tope_cancelacion_error_y_cierre_viejo() {
    let (temp, mut o) = proyecto(false);
    let mut c = CierreProyecto::default();
    let viejo = serde_json::to_value(&c).unwrap();
    assert!(viejo.get("auditoria_final").is_none());
    assert!(
        serde_json::from_value::<CierreProyecto>(viejo)
            .unwrap()
            .auditoria_final
            .is_none()
    );
    let p = ProyectoCierre::nuevo(&o, None).unwrap();
    o.politica.max_invocaciones = Some(0);
    assert!(
        auditoria::ejecutar(
            &mut c,
            &temp.0,
            &o,
            &p,
            "run",
            &AtomicBool::new(false),
            &mut |_, _| panic!()
        )
        .unwrap()
    );
    assert!(c.resumen.unwrap().contains("máximo"));
    let (temp, o) = proyecto(false);
    let p = ProyectoCierre::nuevo(&o, None).unwrap();
    assert!(
        auditoria::ejecutar(
            &mut CierreProyecto::default(),
            &temp.0,
            &o,
            &p,
            "run",
            &AtomicBool::new(true),
            &mut |_, _| panic!()
        )
        .is_err()
    );
    let c = cerrar(&temp.0, &o, &mut |_, _| Err("JSON inválido".into()));
    assert_eq!(c.estado, EstadoCierre::Terminado);
    assert!(c.resumen.unwrap().contains("JSON inválido"));
}
