use super::*;
use serde_json::json;
use crate::objetivos::{NuevoObjetivo, EstadoTarea, Objetivo};
use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
use std::{fs, path::PathBuf};

struct Temporal(PathBuf);
impl Temporal { fn nuevo() -> Self { Self(std::env::temp_dir().join(format!("fallos-{}", uuid::Uuid::new_v4()))) } }
impl Drop for Temporal { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

#[cfg(unix)]
#[test] fn libera_candado_aunque_un_hijo_herede_el_descriptor() {
    let dir=Temporal::nuevo(); fs::create_dir_all(&dir.0).unwrap();
    let ruta=dir.0.join("candado");
    let f=fs::OpenOptions::new().write(true).create_new(true).open(&ruta).unwrap();
    f.try_lock().unwrap(); let guardia=GuardiaArchivo(f);
    let mut tuberia=[0;2]; assert_eq!(unsafe { libc::pipe(tuberia.as_mut_ptr()) },0);
    let pid=unsafe { libc::fork() }; assert!(pid >= 0);
    if pid == 0 {
        // Tras fork solo usamos llamadas seguras: el proceso de pruebas tiene otros hilos.
        unsafe { libc::close(tuberia[1]); let mut b=0u8; libc::read(tuberia[0], (&mut b as *mut u8).cast(),1); libc::_exit(0); }
    }
    unsafe { libc::close(tuberia[0]); }
    drop(guardia);
    let otro=fs::OpenOptions::new().write(true).open(&ruta).unwrap();
    let resultado=otro.try_lock();
    unsafe { libc::write(tuberia[1], b"x".as_ptr().cast(),1); libc::close(tuberia[1]); libc::waitpid(pid,std::ptr::null_mut(),0); }
    assert!(resultado.is_ok(),"{resultado:?}");
}

macro_rules! regla {
    ($nombre:ident, $motivo:expr, $culpa:ident, $sub:ident, $id:expr) => {
        #[test] fn $nombre() {
            assert_eq!(clasificar(&Entrada { motivo: $motivo, ..Default::default() }), (Culpa::$culpa, Subcausa::$sub, $id));
        }
    }
}
regla!(m01_perdida, "El worktree de la fase se perdió; revise y vuelva a ejecutarla", Motor, PerdidaEstado, "M01");
regla!(m02_alcance, "MANIFEST_SCOPE_EMPTY: asignación 'a' sin write_scope", Motor, Alcance, "M02");
regla!(m03_snapshot, "El árbol preparado para guardar difiere del árbol auditado", Motor, Snapshot, "M03");
regla!(m04_dependencias, "BLOQUEO: PREPARACION_SIN_APROBAR: aprueba castor.json en la vista del proyecto antes de iniciar la misión", Motor, InstalacionDependencias, "M04");
regla!(m05_worktree, "FASE_WORKTREE_EXISTE: el worktree de esta fase ya existe", Motor, GitWorktree, "M05");
regla!(m06_integracion, "CONFLICTO_INTEGRACION: la rama no se integra limpiamente", Motor, Integracion, "M06");
regla!(m07_manifiesto, "BLOQUEO: el manifiesto no es válido contra la nueva base", Motor, Manifiesto, "M07");
regla!(m08_checkpoint, "BLOCKED: CHECKPOINT_INVALIDO", Motor, Checkpoint, "M08");
regla!(m09_sandbox, "TEST_SANDBOX_CANARY_FAILED", Motor, Sandbox, "M09");
regla!(m09_arranque, "AUDITOR_REPAIR: ARRANQUE_MOTOR: ARRANQUE_FALLIDO: causa=exit 127; Operation not permitted", Motor, Sandbox, "M09");
regla!(m10_presupuesto, "BLOQUEO: presupuesto de invocaciones agotado", Motor, PresupuestoInvocaciones, "M10");
regla!(m12_procesos, "pruebas no ejecutables: TERMINATION_LEAK: el hijo salió con descendientes activos", Motor, ProcesosSobrantesPruebas, "M12");
regla!(m13_contrato, "Auditoría: REPAIR quimera.arranque.json es inválido: unknown field 'comando'", Motor, ContratoArranqueAmbiguo, "M13");

#[test] fn contrato_ambiguo_no_se_atribuye_a_ia_por_el_prefijo_repair() {
    assert_eq!(clasificar(&Entrada { motivo: "AUDITOR_REPAIR: quimera.arranque.json: campos desconocidos en la raíz: inventado", criterio_cumplible: true, ..Default::default() }),
        (Culpa::Motor, Subcausa::ContratoArranqueAmbiguo, "M13"));
}
regla!(i01_compila, "error: could not compile `app`", Ia, NoCompila, "I01");
regla!(i02_pruebas, "TESTS_REQUIRED_FOR_PASS: Las pruebas del candidato fallaron.", Ia, PruebasFallan, "I02");
regla!(i03_rendicion, "FAILED: IMPLEMENTER_NO_CHANGES", Ia, SeRindio, "I03");
regla!(i04_silencio, "SILENCIO: El agente dejó de responder hace 20 min [desde_ms=100]; requiere Reanudar o Cancelar", Ia, SilencioAgente, "I04");
regla!(i05_fuera, "FAILED: SCOPE_VIOLATION: OUT_OF_SCOPE src/otra.rs", Ia, FueraDeAlcance, "I05");
regla!(e01_cuota, "CEREBRO_CUPOS_ESPERA: codex sin cuota", Entorno, Cuota, "E01");
regla!(e01_429, "FAILED: HTTP 429 Too Many Requests", Entorno, Cuota, "E01");
regla!(e01_usage, "ERROR: You’ve hit your usage limit.", Entorno, Cuota, "E01");
regla!(e02_red, "could not resolve host", Entorno, Red, "E02");
regla!(e03_disco, "No space left on device", Entorno, Disco, "E03");
regla!(e04_permisos, "Permission denied", Entorno, PermisoSistema, "E04");
regla!(d01_reinicio, "SILENCIO: Reinicio solicitado por el operador", Indeterminado, CanceladaPorOperador, "D01");
regla!(d01_cancelacion, "Misión cancelada por el operador", Indeterminado, CanceladaPorOperador, "D01");
regla!(d02_vacio, "  ", Indeterminado, MotivoVacio, "D02");
regla!(d03_ambigua, "SILENCIO: permission denied", Indeterminado, SinRegla, "D03");
regla!(d04_desconocido, "Algo que no conocemos", Indeterminado, SinRegla, "D04");
regla!(hallazgo_no_es_escritura_del_agente, "FINDING_OUT_OF_SCOPE: LICENSE", Indeterminado, SinRegla, "D04");

#[test] fn m00_bun_lock_encargos_61_67_y_mini_tickets_2_fase_2() {
    let archivos = clasificacion::archivos_exigidos("bun.lock versionado");
    let bloqueados: Vec<_> = archivos.into_iter().filter(|f| !crate::scope_audit::ruta_autorizada(f, &["src/**".into()])).collect();
    for motivo in ["AUDITOR_REPAIR: bun.lock versionado", "SCOPE_VIOLATION: bun.lock"] {
        assert_eq!(clasificar(&Entrada { motivo, archivos_exigidos_bloqueados: &bloqueados, criterio_cumplible: true, ..Default::default() }),
            (Culpa::Motor, Subcausa::CriterioImposiblePorAlcance, "M00"));
    }
}
#[test] fn i06_auditor_solo_culpa_si_criterio_cumplible() {
    assert_eq!(clasificar(&Entrada { motivo:"AUDITOR_REPAIR: falta criterio", criterio_cumplible:true, ..Default::default() }), (Culpa::Ia, Subcausa::CriterioIncumplido, "I06"));
    assert_eq!(clasificar(&Entrada { motivo:"AUDITOR_REPAIR: falta criterio", ..Default::default() }).0, Culpa::Indeterminado);
}
#[test] fn archivo_exigido_permitido_no_encubre_la_infraccion_del_agente() {
    let archivos: Vec<String>=vec!["src/a.rs".into()]; let alcance=vec!["src/**".into()];
    let bloqueados: Vec<_> = archivos.into_iter().filter(|f| !crate::scope_audit::ruta_autorizada(f, &alcance)).collect();
    assert_eq!(clasificar(&Entrada { motivo:"SCOPE_VIOLATION: OUT_OF_SCOPE docs/otra.md", archivos_exigidos_bloqueados:&bloqueados, ..Default::default() }),
        (Culpa::Ia, Subcausa::FueraDeAlcance,"I05"));
}
#[test] fn cuota_prevalece_sobre_silencio_y_problemas_de_alcance() {
    assert_eq!(clasificar(&Entrada { motivo:"SILENCIO: CEREBRO_CUPOS_ESPERA: usage limit", archivos_exigidos_bloqueados:&["bun.lock".into()], repeticiones_sin_cambios:3, ..Default::default() }),
        (Culpa::Entorno,Subcausa::Cuota,"E01"));
}
#[test] fn m11_tres_repeticiones_sin_cambios() {
    for n in 1..=3 {
        let d = clasificar(&Entrada { motivo:"La reparación repitió el fallo anterior", repeticiones_sin_cambios:n, ..Default::default() });
        assert_eq!(d, if n == 3 { (Culpa::Motor, Subcausa::ReparacionSinSalida, "M11") } else { (Culpa::Indeterminado, Subcausa::SinRegla, "D04") });
    }
}

fn objetivo() -> Objetivo {
    serde_json::from_value::<NuevoObjetivo>(json!({"solicitud_id":uuid::Uuid::new_v4().to_string(),"titulo":"Mini Tickets 2", "tareas":[{"id":"fase-2","criterio":"bun.lock versionado","variantes":[{"agente":"codex","manifiesto":{
        "schema":"orchestor.mission/v1","name":"Fase 2", "project":{"id":"p","repo":"/tmp/repo","base_commit":"0123456789abcdef0123456789abcdef01234567"},
        "objective":"bun.lock versionado","assignments":[{"id":"a","agent":"codex","write_scope":["src/**"]}],"authorized_files":["src/**"]
    }}]}]})).unwrap().construir()
}
fn incidente() -> Incidente {
    Incidente { ts: 1735689600, version:1, quimera_version:"0.1.0".into(), quimera_commit:None,
        proyecto:Identidad {id:"p".into(),nombre:"Proyecto".into()}, mision:Some("m1".into()), fase:Fase{id:"f1".into(),titulo:"Fase".into()}, intento:1, ronda:None,
        agente:Agente{proveedor:Some("codex".into()),modelo:None},rol:"implementador".into(), evento:Evento::Fallo, motivo_crudo:"Error".into(),
        clasificacion:Culpa::Motor, subcausa:Subcausa::Checkpoint,regla:"M08".into(),evidencia:Default::default() }
}
#[test] fn un_incidente_un_registro_aunque_pase_por_dos_funciones() {
    let dir = Temporal::nuevo();
    let mut store = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = objetivo(); store.crear(&o).unwrap();
    let fallar = &mut |o: &mut Objetivo| { o.tareas[0].estado = EstadoTarea::FallidaAuditoria; o.tareas[0].motivo = "AUDITOR_REPAIR: bun.lock versionado".into(); Ok(()) };
    store.cambiar(&o.id,"resultado",fallar).unwrap();
    store.cambiar_con_detalle(&o.id,"conciliar",json!({}),fallar).unwrap();
    let resumen = resumen(&dir.0,&json!({})).unwrap();
    assert_eq!(resumen["total"],1);
    assert_eq!(resumen["recientes"][0]["subcausa"],"criterio_imposible_por_alcance");
}
#[test] fn fallo_de_escritura_no_cambia_estado_ni_resultado() {
    let dir = Temporal::nuevo(); let mut store = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = objetivo(); store.crear(&o).unwrap(); fs::write(dir.0.join("registro-fallos"),"bloqueo").unwrap();
    let resultado = store.cambiar(&o.id,"resultado",&mut |o| { o.tareas[0].estado = EstadoTarea::Fallida; o.tareas[0].motivo = "FAILED: prueba".into(); Ok(()) }).unwrap();
    assert_eq!(resultado.tareas[0].estado,EstadoTarea::Fallida);
    assert_eq!(store.obtener(&o.id).unwrap().tareas[0],resultado.tareas[0]);
}
#[test] fn sanea_antes_de_truncar_y_limita_evidencia() {
    let dir = Temporal::nuevo();
    let token = "token-falso-encargo-75-123456789";
    crate::secretos::guardar("FALLO_TOKEN",token).unwrap();
    let mut i = incidente(); i.motivo_crudo = format!("{}{}", "á".repeat(1990),token);
    i.evidencia.ultimas_lineas = (0..40).map(|_| token.into()).collect();
    agregar(&dir.0,&i).unwrap();
    let texto = fs::read_to_string(dir.0.join("registro-fallos/2025-01.jsonl")).unwrap();
    crate::secretos::borrar("FALLO_TOKEN");
    assert!(!texto.contains(token)); assert!(!texto.contains("token-falso"));
    let i: Incidente = serde_json::from_str(texto.trim()).unwrap();
    assert_eq!(i.motivo_crudo.chars().count(),2000); assert_eq!(i.evidencia.ultimas_lineas.len(),20);
}
#[test] fn todos_los_eventos_y_ninguno_en_una_actualizacion_normal() {
    let dir = Temporal::nuevo(); let mut store = JsonObjetivosStore::abrir(&dir.0).unwrap();
    let o = objetivo(); store.crear(&o).unwrap();
    for estado in [EstadoTarea::Fallida,EstadoTarea::Parcial,EstadoTarea::Bloqueada,EstadoTarea::Descartada] {
        store.cambiar(&o.id,"estado",&mut |o| { o.tareas[0].estado=estado.clone(); o.tareas[0].motivo="motivo".into(); Ok(()) }).unwrap();
    }
    let m = serde_json::from_value::<crate::mission::ManifiestoMision>(o.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
    registrar_reparacion(&dir.0,"m1",&m,&m.assignments[0],"AUDITOR_REPAIR: bun.lock versionado",0,1);
    store.cambiar(&o.id,"metadatos",&mut |o| { o.avisos.push("aviso".into()); Ok(()) }).unwrap();
    let r = resumen(&dir.0,&json!({})).unwrap(); assert_eq!(r["total"],5);
    let eventos: std::collections::BTreeSet<_> = r["recientes"].as_array().unwrap().iter().map(|i| i["evento"].as_str().unwrap()).collect();
    assert_eq!(eventos.len(),5);
}
#[test] fn consulta_filtra_cuenta_y_no_escribe() {
    let dir = Temporal::nuevo();
    for (culpa,subcausa) in [(Culpa::Motor,Subcausa::Checkpoint),(Culpa::Motor,Subcausa::Sandbox),(Culpa::Ia,Subcausa::NoCompila),(Culpa::Entorno,Subcausa::Cuota)] {
        let mut i=incidente(); i.clasificacion=culpa; i.subcausa=subcausa; i.motivo_crudo="á".repeat(500); agregar(&dir.0,&i).unwrap();
    }
    let ruta=dir.0.join("registro-fallos/2025-01.jsonl"); let antes=fs::read(&ruta).unwrap(); let meta=fs::metadata(&ruta).unwrap().modified().unwrap();
    let r=resumen(&dir.0,&json!({"limite":2,"desde":"2025-01-01","proyecto":"p","agente":"codex"})).unwrap();
    assert_eq!(r["total"],4); assert_eq!(r["recientes"].as_array().unwrap().len(),2);
    assert_eq!(r["por_clasificacion"].as_array().unwrap().iter().find(|r| r["nombre"]=="motor").unwrap()["porcentaje"],50.0);
    assert_eq!(r["motor_top3"].as_array().unwrap().len(),2);
    assert_eq!(r["recientes"][0]["motivo"].as_str().unwrap().chars().count(),200);
    assert_eq!(resumen(&dir.0,&json!({"clasificacion":"ia"})).unwrap()["total"],1);
    assert_eq!(resumen(&dir.0,&json!({"desde":"2025-01-02"})).unwrap()["total"],0);
    assert!(resumen(&dir.0,&json!({"desde":"2025-02-31"})).is_err());
    assert_eq!(antes,fs::read(&ruta).unwrap()); assert_eq!(meta,fs::metadata(&ruta).unwrap().modified().unwrap());
    assert_eq!(fs::read_dir(&dir.0).unwrap().count(),1);
}
#[test] fn consulta_vacia_no_crea_directorios() {
    let dir=Temporal::nuevo(); assert_eq!(resumen(&dir.0,&json!({})).unwrap()["total"],0); assert!(!dir.0.exists());
}
#[test] fn script_sin_node_con_carpeta_y_filtro_fecha() {
    let dir=Temporal::nuevo(); agregar(&dir.0,&incidente()).unwrap();
    let mut i=incidente(); i.clasificacion=Culpa::Ia; i.subcausa=Subcausa::PruebasFallan; agregar(&dir.0,&i).unwrap();
    let script=Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/resumen-fallos.zsh");
    for (fecha,total) in [("1970-01-01",2),("2025-01-01",2),("2025-01-02",0)] {
        let salida=std::process::Command::new("zsh").arg(&script).arg(&dir.0).args(["--desde",fecha]).env_remove("CASTOR_DATA_DIR").env_remove("ORCHESTOR_DATA_DIR").output().unwrap();
        assert!(salida.status.success(),"{}",String::from_utf8_lossy(&salida.stderr));
        let texto=String::from_utf8(salida.stdout).unwrap(); assert!(texto.contains(&format!("Total: {total}")),"{texto}");
        if total==2 { assert!(texto.contains("motor\t1\t50.00%")); assert!(texto.contains("checkpoint\t1\t50.00%")); }
    }
}
#[test] fn script_sobre_la_muestra_versionada() {
    let raiz=Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let salida=std::process::Command::new("zsh").arg(raiz.join("scripts/resumen-fallos.zsh"))
        .arg(raiz.join("scripts/muestras/fallos")).output().unwrap();
    assert!(salida.status.success(),"{}",String::from_utf8_lossy(&salida.stderr));
    let texto=String::from_utf8(salida.stdout).unwrap();
    assert!(texto.contains("Total: 2")); assert!(texto.contains("motor\t1\t50.00%")); assert!(texto.contains("ia\t1\t50.00%"));
}
