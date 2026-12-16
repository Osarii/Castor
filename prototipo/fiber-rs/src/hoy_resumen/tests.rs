use super::*;
use crate::cierre_proyecto::{CierreProyecto, EstadoCierre};
use crate::evidence::EvidenciaCorrida;
use crate::objetivos::{EsperaCuota, EstadoTarea, Objetivo, Politica, Tarea, TareaInput, Variante};
use serde_json::{json, Value};

fn tarea_base(id: &str, estado: EstadoTarea, motivo: &str) -> Tarea {
    let mut t = Tarea::nueva(TareaInput {
        id: id.into(),
        criterio: format!("Criterio de {id}"),
        depende_de: vec![],
        variantes: vec![Variante {
            agente: "codex".into(),
            manifiesto: json!({
                "project": {
                    "id": "proy-1",
                    "repo": "/tmp/repo",
                    "base_commit": "0123456789abcdef0123456789abcdef01234567"
                }
            }),
        }],
        revision_manual: false,
        archivos_aceptacion: vec![],
        prueba_aceptacion: None,
        cuenta: None,
    });
    t.estado = estado;
    t.motivo = motivo.into();
    t
}

fn objetivo_con(tareas: Vec<Tarea>) -> Objetivo {
    Objetivo {
        mensajes: vec![],
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        id: "obj-1".into(),
        firma_solicitud: "firma-1".into(),
        titulo: "Proyecto demo".into(),
        politica: Politica::default(),
        pausado: false,
        cancelado: false,
        creado_en: "2026-12-16T10:00:00Z".into(),
        invocaciones_reservadas: 0,
        invocaciones_cierre: 0,
        vencido: false,
        revision_plan: 1,
        observaciones_host: vec![],
        tareas,
        avisos: vec![],
        fases_verificadas_corrida: 0,
    }
}

fn evidencia_con(error: Option<&str>, extra: Value) -> EvidenciaCorrida {
    EvidenciaCorrida {
        file_diffs: vec![],
        before_capture_id: None,
        after_capture_id: None,
        run_id: "run-1".into(),
        project_id: "proy-1".into(),
        mode: "fase".into(),
        status: "FAILED".into(),
        objective: "Obj".into(),
        changed_files: vec![],
        provider_invocations: 1,
        receipts: vec![],
        audit_verdict: None,
        reason: None,
        error: error.map(str::to_owned),
        extra,
    }
}

#[test]
fn detecta_pruebas_fallidas_con_conteo_exacto() {
    let t = tarea_base("fase-1", EstadoTarea::Fallida, "FAILED: TESTS_EXEC_FAILED");
    let ev = evidencia_con(
        None,
        json!({ "failed_test_output": " 12 pass\n 3 fail\nRan 15 tests" }),
    );
    let res = resumir_objetivo(&objetivo_con(vec![t]), None, Some(&ev), None);
    assert_eq!(res.categoria, CategoriaProyectoHoy::Fallo);
    assert_eq!(res.razon, "Fallaron 3 pruebas en la fase");
    assert_eq!(res.accion, AccionProyectoHoy::IrALaFase);
    assert!(res.necesita_de_vos);

    let t1 = tarea_base("fase-1", EstadoTarea::Fallida, "TESTS_EXEC_FAILED");
    let ev1 = evidencia_con(
        None,
        json!({ "test_output": "test modulo::caso_unico ... FAILED\n" }),
    );
    assert_eq!(
        razon_concreta_fase(&t1, Some(&ev1), None, None),
        "Falló 1 prueba en la fase"
    );
}

#[test]
fn detecta_error_de_compilacion() {
    let t = tarea_base("fase-2", EstadoTarea::Fallida, "FAILED: TESTS_EXEC_FAILED");
    let ev = evidencia_con(
        Some("error[E0308]: mismatched types\nerror: could not compile `app`"),
        json!({}),
    );
    assert_eq!(
        razon_concreta_fase(&t, Some(&ev), None, None),
        "No compiló: hay errores de compilación"
    );

    let t_ts = tarea_base(
        "fase-2",
        EstadoTarea::Fallida,
        "src/app.ts(10,3): error TS2322: Type 'string' is not assignable",
    );
    assert_eq!(
        razon_concreta_fase(&t_ts, None, None, None),
        "No compiló: hay errores de compilación"
    );
}

#[test]
fn detecta_dependencias_sin_instalar() {
    let t_pkg = tarea_base(
        "fase-1",
        EstadoTarea::Fallida,
        "Error: Cannot find module 'playwright'",
    );
    assert_eq!(
        razon_concreta_fase(&t_pkg, None, None, None),
        "Dependencias sin instalar: falta playwright"
    );

    let t_cmd = tarea_base("fase-1", EstadoTarea::Fallida, "sh: 1: vite: command not found");
    assert_eq!(
        razon_concreta_fase(&t_cmd, None, None, None),
        "Dependencias sin instalar: falta vite"
    );

    let t_prep = tarea_base("fase-1", EstadoTarea::Bloqueada, "PREPARACION_SIN_APROBAR");
    assert_eq!(
        razon_concreta_fase(&t_prep, None, None, None),
        "Falta aprobar la instalación de dependencias"
    );
}

#[test]
fn detecta_auditoria_incompleta_y_accion_volver_a_auditar() {
    let t = tarea_base(
        "fase-3",
        EstadoTarea::AuditoriaIncompleta,
        "AUDIT_DIFF_TRUNCADO: 42 archivos superan el tamaño",
    );
    let res = resumir_objetivo(&objetivo_con(vec![t]), None, None, None);
    assert_eq!(res.categoria, CategoriaProyectoHoy::Fallo);
    assert_eq!(res.accion, AccionProyectoHoy::VolverAAuditar);
    assert!(res.necesita_de_vos);
    assert!(res.razon.contains("Auditoría incompleta"));
    assert!(res.razon.contains("42 archivos"));

    let t_budget = tarea_base(
        "fase-3",
        EstadoTarea::AuditoriaIncompleta,
        "AUDIT_BUDGET_EXHAUSTED",
    );
    assert_eq!(
        razon_concreta_fase(&t_budget, None, None, None),
        "Auditoría incompleta: se agotó el presupuesto de revisión"
    );
}

#[test]
fn detecta_pausado_por_cuota_con_hora_de_regreso() {
    let mut t = tarea_base("fase-4", EstadoTarea::Pendiente, "");
    t.espera_cuota = Some(EsperaCuota {
        agente: "codex".into(),
        hasta_unix: 1_765_900_800,
        hora_conocida: true,
    });
    let res = resumir_objetivo(&objetivo_con(vec![t]), None, None, None);
    assert_eq!(res.categoria, CategoriaProyectoHoy::Pausado);
    assert!(res.razon.starts_with("Pausado por cuota de Codex · vuelve a las "));
    assert_eq!(res.accion, AccionProyectoHoy::IrALaFase);

    let t_txt = tarea_base(
        "fase-4",
        EstadoTarea::Bloqueada,
        "CEREBRO_CUPOS_ESPERA: claude hit your 5-hour limit; resets at 18:45",
    );
    assert_eq!(
        razon_concreta_fase(&t_txt, None, None, None),
        "Pausado por cuota de Claude · vuelve a las 18:45"
    );
}

#[test]
fn detecta_otras_causas_y_respaldo_sin_dato() {
    let casos = [
        ("CLAUDE_AUTH_FAILED", "Falta iniciar sesión en el proveedor"),
        ("CONFLICTO_INTEGRACION", "Conflicto de Git al integrar la fase"),
        ("SCOPE_VIOLATION", "Cambió archivos fuera del alcance autorizado"),
        ("sandbox_apply: Operation not permitted", "El sistema denegó un permiso durante la fase"),
        ("ENETUNREACH: sin acceso", "Sin conexión de red durante la fase"),
        ("SILENCIO: sin actividad", "Se detuvo por falta de actividad o tiempo agotado"),
        ("AUDITOR_BLOCK", "La revisión encontró problemas que corregir"),
        ("IMPLEMENTER_NO_CHANGES", "El agente terminó sin guardar cambios"),
        ("MAX_REPAIRS_EXCEEDED", "Se agotaron los intentos permitidos para la fase"),
    ];
    for (motivo, esperado) in casos {
        let t = tarea_base("fase-1", EstadoTarea::Fallida, motivo);
        assert_eq!(razon_concreta_fase(&t, None, None, None), esperado, "motivo={motivo}");
    }

    let vacia = tarea_base("fase-1", EstadoTarea::Fallida, "");
    assert_eq!(razon_concreta_fase(&vacia, None, None, None), RAZON_SIN_DATO);
    let generica = tarea_base("fase-1", EstadoTarea::Fallida, "IMPLEMENTER_FAILED");
    assert_eq!(razon_concreta_fase(&generica, None, None, None), RAZON_SIN_DATO);
}

#[test]
fn asigna_una_sola_accion_por_estado_de_proyecto() {
    // 1. Pausado -> Reanudar
    let mut obj_pausado = objetivo_con(vec![tarea_base("fase-1", EstadoTarea::Pendiente, "")]);
    obj_pausado.pausado = true;
    let r_pausado = resumir_objetivo(&obj_pausado, None, None, None);
    assert_eq!(r_pausado.categoria, CategoriaProyectoHoy::Pausado);
    assert_eq!(r_pausado.accion, AccionProyectoHoy::Reanudar);
    assert!(r_pausado.necesita_de_vos);

    // 2. Terminado con cierre -> Ver recorrido
    let obj_fin = objetivo_con(vec![tarea_base("fase-1", EstadoTarea::Verificada, "")]);
    let mut cierre_ok = CierreProyecto::default();
    cierre_ok.estado = EstadoCierre::Terminado;
    let r_fin = resumir_objetivo(&obj_fin, Some(&cierre_ok), None, None);
    assert_eq!(r_fin.categoria, CategoriaProyectoHoy::Terminado);
    assert_eq!(r_fin.accion, AccionProyectoHoy::VerRecorrido);
    assert!(r_fin.terminado);

    // 2b. Cierre fallido con error concreto
    let mut cierre_err = CierreProyecto::default();
    cierre_err.estado = EstadoCierre::Fallido;
    cierre_err.error = Some("ARRANQUE_FALLIDO: no respondió el servidor".into());
    let r_cerr = resumir_objetivo(&obj_fin, Some(&cierre_err), None, None);
    assert_eq!(r_cerr.categoria, CategoriaProyectoHoy::Fallo);
    assert_eq!(r_cerr.accion, AccionProyectoHoy::IrALaFase);
    assert!(r_cerr.necesita_de_vos);
    assert_eq!(r_cerr.razon, "No pudo arrancar la app para verificar la fase");

    // 3. Sin fases -> Abrir
    let r_sin = resumen_sin_fases("proy-vacio");
    assert_eq!(r_sin.categoria, CategoriaProyectoHoy::SinFases);
    assert_eq!(r_sin.accion, AccionProyectoHoy::Abrir);
    assert!(!r_sin.necesita_de_vos);

    // 4. Auditoría incompleta -> Volver a auditar
    let obj_aud = objetivo_con(vec![tarea_base(
        "fase-1",
        EstadoTarea::AuditoriaIncompleta,
        "AUDIT_INCOMPLETE",
    )]);
    assert_eq!(
        resumir_objetivo(&obj_aud, None, None, None).accion,
        AccionProyectoHoy::VolverAAuditar
    );

    // 5. Fallida -> Ir a la fase
    let obj_err = objetivo_con(vec![tarea_base("fase-1", EstadoTarea::Fallida, "TESTS_EXEC_FAILED")]);
    assert_eq!(
        resumir_objetivo(&obj_err, None, None, None).accion,
        AccionProyectoHoy::IrALaFase
    );
}
