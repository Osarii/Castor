use super::*;

pub(super) fn loopback(repo: &Path, data: &Path) {
    for permisos in [None, Some(fiber_rs::permisos::ModoPermisos::Medio)] {
        let (fase, ev) = ejecutar(repo, data, 8, false, permisos).unwrap();
        fase.eliminar_todo(data);
        assert_eq!(ev.status, "VERIFIED", "{ev:?}");
    }
}

pub(super) fn bucle(repo: &Path, data: &Path) {
    let (fase, ev) = ejecutar(repo, data, 9, false, None).unwrap();
    fase.eliminar_todo(data);
    assert_eq!(ev.reason.as_deref(), Some("REPAIR_REPEATED_CAUSE"), "{ev:?}");
    assert!(ev.error.as_deref().unwrap().starts_with("La reparación repite el mismo fallo:"));
    let reparaciones = ev.receipts.iter().filter(|r| r.role == "reparación").count();
    assert_eq!(reparaciones, 2, "{ev:?}");
}

pub(super) fn procesos(repo: &Path, data: &Path) {
    let d = fiber_rs::registro_fallos::clasificar(&fiber_rs::registro_fallos::Entrada { motivo:"pruebas no ejecutables: TERMINATION_LEAK: el hijo salió con descendientes activos", ..Default::default() });
    assert_eq!(serde_json::to_value(d.0).unwrap(), "motor");
    assert_eq!(serde_json::to_value(d.1).unwrap(), "procesos_sobrantes_pruebas");
    for numero in [4, 5] {
        let (fase, ev) = ejecutar(repo, data, numero, false, Some(fiber_rs::permisos::ModoPermisos::Medio)).unwrap();
        let evidencia = serde_json::to_string(&ev).unwrap();
        fase.eliminar_todo(data);
        if numero == 4 {
            assert_eq!(ev.status, "VERIFIED", "{evidencia}");
            assert!(evidencia.contains(fiber_rs::isolation::AVISO_PROCESOS_PRUEBAS), "{evidencia}");
        } else {
            assert_ne!(ev.status, "VERIFIED", "{evidencia}");
            assert!(!evidencia.contains("TERMINATION_LEAK"), "{evidencia}");
            assert!(evidencia.contains("expect(received)") || evidencia.contains("pruebas del candidato fallaron"), "{evidencia}");
        }
    }
}

pub(super) fn contrato(repo: &Path, data: &Path) {
    let d = fiber_rs::registro_fallos::clasificar(&fiber_rs::registro_fallos::Entrada { motivo:"AUDITOR_REPAIR: quimera.arranque.json: campos desconocidos en la raíz: inventado", criterio_cumplible:true, ..Default::default() });
    assert_eq!(serde_json::to_value(d.0).unwrap(), "motor");
    assert_eq!(serde_json::to_value(d.1).unwrap(), "contrato_arranque_ambiguo");
    for numero in [6, 7] {
        let (fase, ev) = ejecutar(repo, data, numero, false, None).unwrap();
        fase.eliminar_todo(data);
        if numero == 6 { assert_eq!(ev.status, "VERIFIED", "{ev:?}"); }
        else {
            assert_ne!(ev.status, "VERIFIED", "{ev:?}");
            let texto = serde_json::to_string(&ev).unwrap();
            assert!(texto.contains("campos desconocidos en la raíz: inventado"), "{texto}");
        }
    }
}
