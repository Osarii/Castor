use super::*;
use crate::mission::{PresupuestoManifiesto, ProyectoManifiesto};
use std::cell::RefCell;

#[test]
fn plantilla_directa_no_invoca_redactor_y_creativa_solo_pide_su_clave() {
    use crate::plantillas::load_template_zip;
    let _ = load_template_zip;
    let dir =
        std::env::temp_dir().join(format!("fiber-plantillas-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    fn zip(manifest: &[u8], html: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in [("plantilla.json", manifest), ("index.html", html)] {
            let offset = out.len() as u32;
            out.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
            let mut crc = 0xffff_ffffu32;
            for &byte in data {
                let mut x = (crc ^ byte as u32) & 0xff;
                for _ in 0..8 {
                    x = if x & 1 != 0 {
                        0xedb8_8320 ^ (x >> 1)
                    } else {
                        x >> 1
                    };
                }
                crc = (crc >> 8) ^ x;
            }
            let crc = !crc;
            out.extend(crc.to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out.extend(name.as_bytes());
            out.extend(data);
            central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
            central.extend(crc.to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0; 12]);
            central.extend(offset.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let start = out.len() as u32;
        out.extend(&central);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend(2u16.to_le_bytes());
        out.extend(2u16.to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(start.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }
    struct Doble(std::cell::Cell<u32>);
    impl ProveedorMision for Doble {
        fn preparar_plantilla(&self, archivos: &[(String, Vec<u8>)]) -> Result<Vec<String>, String> {
            Ok(archivos.iter().map(|(ruta, _)| ruta.clone()).collect())
        }
        fn redactar(&self, prompt: &str) -> Result<Value, String> {
            self.0.set(self.0.get() + 1);
            assert!(prompt.contains("hero.titulo"));
            assert!(!prompt.contains("\"empresa.nombre\""));
            Ok(serde_json::json!({"hero.titulo":"Hola"}))
        }
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            panic!()
        }
        fn implementar(
            &self,
            _: &AsignacionMision,
            _: &str,
            _: &str,
            _: u32,
        ) -> Result<SalidaImplementador, String> {
            panic!()
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            Ok(ResultadoPruebasAisladas {
                ok: true,
                passed: 1,
                failed: 0,
                output: String::new(),
            })
        }
        fn auditar(
            &self,
            _: &[String],
            _: &ResultadoPruebasAisladas,
            _: u32,
        ) -> Result<RespuestaAuditor, String> {
            Ok(RespuestaAuditor {
                verdict: VeredictoAuditoria::Pass,
                findings: vec![],
            })
        }
    }
    let mut m = manifiesto_s0();
    m.project.repo = dir.to_string_lossy().into();
    m.assignments = vec![AsignacionMision {
        id: "codex-1".into(),
        agent: "codex".into(),
        write_scope: vec!["src/index.html".into()],
                config: None,
    }];
    m.authorized_files = vec!["src/index.html".into()];
    m.plantilla = Some("crm-basico".into());
    m.datos_proyecto = Some(serde_json::json!({"empresa":{"nombre":"ACME"}}));
    let direct = br#"{"version":1,"salida":"src","campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre"}}}"#;
    let creative = br#"{"version":1,"salida":"src","campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre"},"hero.titulo":{"fuente":"redactar","descripcion":"Titular","max":20}}}"#;
    let doble = Doble(std::cell::Cell::new(0));
    std::fs::write(
        dir.join("crm-basico.zip"),
        zip(direct, b"<h1>{{empresa.nombre}}</h1>"),
    )
    .unwrap();
    let result = ejecutar_mision_plantilla(&m, &doble, &dir);
    assert_eq!(result.status, "VERIFIED", "{result:?}");
    assert_eq!(doble.0.get(), 0);
    std::fs::write(
        dir.join("crm-basico.zip"),
        zip(
            creative,
            b"<h1>{{empresa.nombre}}</h1><p>{{hero.titulo}}</p>",
        ),
    )
    .unwrap();
    assert_eq!(
        ejecutar_mision_plantilla(&m, &doble, &dir).status,
        "VERIFIED"
    );
    assert_eq!(doble.0.get(), 1);
    assert!(!dir.join("src/index.html").exists());
    std::fs::remove_dir_all(dir).unwrap();
}

fn manifiesto_s0() -> ManifiestoMision {
    ManifiestoMision { turno: Default::default(),
        schema: "orchestor.e2e-manifest/v1".into(),
        name: Some("S0".into()),
        project: ProyectoManifiesto {
            id: "p1".into(),
            repo: "/tmp/repo".into(),
            base_commit: "a".repeat(40),
            test_command: Some("cargo test".into()),
        },
        objective: "Implementar dos módulos independientes con pruebas.".into(),
        plantilla: None,
        datos_proyecto: None,
        supervisor: None,
        auditor: None,
        supervisor_config: None,
        auditor_config: None,
        assignments: vec![
            AsignacionMision {
                id: "codex-1".into(),
                agent: "codex".into(),
                write_scope: vec!["src/a.js".into(), "tests/a.test.js".into()],
                config: None,
            },
            AsignacionMision {
                id: "agy-1".into(),
                agent: "antigravity".into(),
                write_scope: vec!["src/b.js".into(), "tests/b.test.js".into()],
                config: None,
            },
        ],
        authorized_files: vec![
            "src/a.js".into(),
            "tests/a.test.js".into(),
            "src/b.js".into(),
            "tests/b.test.js".into(),
        ],
        budget: Some(PresupuestoManifiesto {
            max_provider_invocations: 10,
            max_repairs: Some(2),
            timeout_per_invocation_ms: Some(60_000), silence_timeout_ms: None,
        }),
    }
}

struct DobleMision {
    veredictos: Vec<RespuestaAuditor>,
    llamar_fuera_de_scope: bool,
    fallar_supervisor: bool,
    llamadas_impl: RefCell<Vec<(String, u32)>>,
}

struct ReparacionRegistrada {
    auditor: RespuestaAuditor,
    instrucciones: String,
    prompts: RefCell<Vec<(String, String)>>,
    salida_pruebas_fallidas: Option<String>,
}

impl ProveedorMision for ReparacionRegistrada {
    fn supervisar(&self, m: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        Ok(PlanSupervisor {
            instrucciones_por_agente: m.assignments.iter()
                .map(|a| (a.id.clone(), self.instrucciones.clone())).collect(),
        })
    }

    fn implementar(&self, a: &AsignacionMision, _: &str, instrucciones: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
        if ciclo > 0 {
            self.prompts.borrow_mut().push((a.id.clone(), instrucciones.into()));
        }
        Ok(SalidaImplementador { archivos_modificados: a.write_scope.clone(), exit_code: 0 })
    }

    fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        if let Some(output) = &self.salida_pruebas_fallidas {
            return Ok(ResultadoPruebasAisladas { ok: false, passed: 0, failed: 1, output: output.clone() });
        }
        Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "ok".into() })
    }

    fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
        Ok(if ciclo == 0 { self.auditor.clone() } else {
            RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] }
        })
    }
}

fn registrar_reparacion(instrucciones: &str, hallazgos: &[(&str, &str)]) -> ReparacionRegistrada {
    ReparacionRegistrada {
        auditor: RespuestaAuditor {
            verdict: VeredictoAuditoria::Repair,
            findings: hallazgos.iter().map(|(file, message)| HallazgoAuditor {
                file: (*file).into(), message: (*message).into(), severity: None,
            }).collect(),
        },
        instrucciones: instrucciones.into(),
        prompts: RefCell::new(vec![]),
        salida_pruebas_fallidas: None,
    }
}

#[test]
fn repair_con_plan_largo_conserva_el_hallazgo_propio_completo() {
    let plan = "Prepará la landing. ".repeat(140);
    let motivo = format!("La captura muestra un formulario sin estilo. {}", "á".repeat(2500));
    let doble = registrar_reparacion(&plan, &[("src/a.js", &motivo)]);
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "VERIFIED");
    let prompts = doble.prompts.borrow();
    assert_eq!(prompts.len(), 1);
    assert_eq!(prompts[0].0, "codex-1");
    let detalle = prompts[0].1.strip_prefix(&format!("{plan}\n\n")).unwrap();
    assert!(detalle.starts_with("Hallazgos del auditor a corregir:\n- src/a.js: La captura muestra un formulario sin estilo."));
    assert!(detalle.ends_with(&motivo));
}

#[test]
fn repair_sin_archivo_se_envia_como_hallazgo_general() {
    let mut doble = registrar_reparacion("Revisá el formulario.", &[]);
    doble.auditor.findings.push(serde_json::from_value(serde_json::json!({
        "message": "El formulario oculta el botón en móvil."
    })).unwrap());
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "VERIFIED");
    let prompts = doble.prompts.borrow();
    assert_eq!(prompts.len(), 2);
    for (_, prompt) in prompts.iter() {
        assert!(prompt.contains("General: El formulario oculta el botón en móvil."));
    }
}

#[test]
fn repair_con_solo_hallazgos_de_otro_dueno_los_presenta_como_generales() {
    let m = manifiesto_s0();
    let doble = registrar_reparacion("Revisá el formulario.", &[("src/b.js", "Falta anunciar el error.")]);
    let prompt = instrucciones_auditoria(&doble.instrucciones, &m.assignments, "codex-1", &doble.auditor.findings);
    assert!(prompt.contains("- General (src/b.js): Falta anunciar el error."));
}

#[test]
fn repair_incluye_hallazgos_generales_junto_al_hallazgo_propio() {
    let doble = registrar_reparacion("Revisá el formulario.", &[
        ("src/a.js", "Falta validar el formulario."),
        ("src/b.js", "Falta anunciar el error."),
        ("guia.md", "El ejemplo contradice la validación."),
        ("", "El formulario debe funcionar en móvil."),
    ]);
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "VERIFIED");
    let prompts = doble.prompts.borrow();
    assert_eq!(prompts.len(), 2);
    let (id, prompt) = &prompts[0];
    assert_eq!(id, "codex-1");
    assert!(prompt.contains("corregir:\n- src/a.js: Falta validar el formulario."));
    assert!(prompt.contains("- General (src/b.js): Falta anunciar el error."));
    assert!(prompt.contains("- General (guia.md): El ejemplo contradice la validación."));
    assert!(prompt.contains("- General: El formulario debe funcionar en móvil."));
}

#[test]
fn repair_sin_motivo_concreto_no_invoca_al_implementador() {
    let doble = registrar_reparacion("Revisá el formulario.", &[("src/a.js", " \n ")]);
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.reason, "AUDIT_UNPARSEABLE");
    assert_eq!(res.provider_invocations, 4);
    assert!(doble.prompts.borrow().is_empty());
}

#[test]
fn auditor_repair_por_arranque_del_motor_detiene_sin_reparar() {
    for motivo in [
        "ARRANQUE_FALLIDO: /bin/bash: vite: command not found",
        "ARRANQUE_FALLIDO: causa=exit 127",
        "ARRANQUE_FALLIDO: sandbox_apply: Operation not permitted",
        "ARRANQUE_MOTOR: no se pudo iniciar",
    ] {
        let doble = registrar_reparacion("Implementar interfaz", &[("src/a.js", motivo)]);
        let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
        assert_eq!(res.status, "BLOCKED", "{motivo}");
        assert_eq!(res.reason, "AUDITOR_BLOCK");
        assert!(res.error.as_deref().unwrap().contains(motivo));
        assert!(doble.prompts.borrow().is_empty());
        assert_eq!(crate::registro_fallos::clasificar(&crate::registro_fallos::Entrada {
            motivo: res.error.as_deref().unwrap(), criterio_cumplible: true, ..Default::default()
        }).0, crate::registro_fallos::Culpa::Motor);
    }
}

#[test]
fn prueba_fallida_sin_salida_no_dispara_reparacion() {
    let mut doble = registrar_reparacion("Revisá el formulario.", &[]);
    doble.salida_pruebas_fallidas = Some(" \n ".into());
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.reason, FALLO_PRUEBAS);
    assert_eq!(res.provider_invocations, 3);
    assert!(doble.prompts.borrow().is_empty());
}

impl ProveedorMision for DobleMision {
    fn supervisar(&self, m: &ManifiestoMision) -> Result<PlanSupervisor, String> {
        if self.fallar_supervisor {
            return Err("plan inparseable".into());
        }
        Ok(PlanSupervisor {
            instrucciones_por_agente: m.assignments.iter().map(|a| (a.id.clone(), a.id.clone())).collect(),
        })
    }

    fn implementar(
        &self,
        asig: &AsignacionMision,
        _objetivo: &str,
        instr: &str,
        ciclo: u32,
    ) -> Result<SalidaImplementador, String> {
        assert!(instr.starts_with(&asig.id), "{instr}");
        self.llamadas_impl
            .borrow_mut()
            .push((asig.id.clone(), ciclo));
        let archivos = if self.llamar_fuera_de_scope && asig.agent == "codex" {
            vec!["src/b.js".into()] // pertenece a antigravity
        } else {
            asig.write_scope.clone()
        };
        Ok(SalidaImplementador {
            archivos_modificados: archivos,
            exit_code: 0,
        })
    }

    fn correr_pruebas(&self, _archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        Ok(ResultadoPruebasAisladas {
            ok: true,
            passed: 4,
            failed: 0,
            output: "ok".into(),
        })
    }

    fn auditar(
        &self,
        _archivos: &[String],
        _pruebas: &ResultadoPruebasAisladas,
        ciclo: u32,
    ) -> Result<RespuestaAuditor, String> {
        Ok(self
            .veredictos
            .get(ciclo as usize)
            .cloned()
            .unwrap_or(RespuestaAuditor {
                verdict: VeredictoAuditoria::Pass,
                findings: vec![],
            }))
    }
}

#[test]
fn flujo_feliz_pass_en_primer_ciclo() {
    let doble = DobleMision {
        veredictos: vec![RespuestaAuditor {
            verdict: VeredictoAuditoria::Pass,
            findings: vec![],
        }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "VERIFIED");
    assert_eq!(res.cycles, 1);
    assert_eq!(res.provider_invocations, 4);
}

#[test]
fn pass_del_auditor_no_verifica_pruebas_fallidas() {
    struct PruebasFallidas;
    impl ProveedorMision for PruebasFallidas {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
        }
        fn implementar(&self, a: &AsignacionMision, _: &str, instrucciones: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
            if ciclo > 0 {
                assert!(instrucciones.contains("falló"));
                assert!(instrucciones.contains("nunca borres pruebas"));
            }
            Ok(SalidaImplementador { archivos_modificados: a.write_scope.clone(), exit_code: 0 })
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            Ok(ResultadoPruebasAisladas { ok: false, passed: 0, failed: 1, output: "falló".into() })
        }
        fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
            panic!("solo se audita un candidato que pasa las pruebas")
        }
    }
    let resultado = ejecutar_mision_s0(&manifiesto_s0(), &PruebasFallidas);
    assert_eq!(resultado.status, "BLOCKED");
    assert_eq!(resultado.reason, "REPAIR_REPEATED_CAUSE");
    assert_eq!(resultado.cycles, 2);
    assert_eq!(resultado.test_output.as_deref(), Some("falló"));
}

#[test]
fn salida_fallida_conserva_los_extremos_utf8() {
    let salida = salida_fallida(&format!("Inicio\n{}\nÚltimo fallo", "á€🚀".repeat(5000)));
    assert!(salida.starts_with("Inicio\n"));
    assert!(salida.ends_with("\nÚltimo fallo"));
    assert!(salida.len() <= 12_000);
}

#[test]
fn sin_cambios_bloquea_antes_de_pruebas_y_auditoria() {
    struct SinCambios;
    impl ProveedorMision for SinCambios {
        fn supervisar(&self, m: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
        }
        fn implementar(&self, _a: &AsignacionMision, _o: &str, _i: &str, _c: u32) -> Result<SalidaImplementador, String> {
            Ok(SalidaImplementador { archivos_modificados: vec![], exit_code: 0 })
        }
        fn correr_pruebas(&self, _archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            panic!("no deben ejecutarse pruebas sin cambios")
        }
        fn auditar(&self, _archivos: &[String], _pruebas: &ResultadoPruebasAisladas, _ciclo: u32) -> Result<RespuestaAuditor, String> {
            panic!("no debe ejecutarse auditoría sin cambios")
        }
    }
    let res = ejecutar_mision_s0(&manifiesto_s0(), &SinCambios);
    assert_eq!(res.status, "BLOCKED");
    assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES");
    assert_eq!(res.cycles, 1);
    assert_eq!(res.provider_invocations, 2);
    assert!(res.changed_files.is_empty());
    assert_eq!(res.audit_verdict, None);
    assert_eq!(res.error.as_deref(), Some("El implementador codex (codex-1) terminó sin modificar archivos"));
}

#[test]
fn fase_reconstruida_sin_cambios_nuevos_audita_el_trabajo_previo() {
    use crate::{evidence, fase_silencio, fases_git::FaseWorktree, safe_git};
    use std::fs;

    struct SinCambios {
        llamadas: RefCell<Vec<String>>,
        reparar: bool,
    }
    impl ProveedorMision for SinCambios {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
        }
        fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
            self.llamadas.borrow_mut().push(format!("implementar:{ciclo}"));
            Ok(SalidaImplementador { archivos_modificados: vec![], exit_code: 0 })
        }
        fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            assert_eq!(archivos, ["src/a.js", "tests/a.test.js"]);
            self.llamadas.borrow_mut().push("pruebas".into());
            Ok(ResultadoPruebasAisladas { ok: true, passed: 35, failed: 0, output: "35 pass".into() })
        }
        fn auditar(&self, archivos: &[String], pruebas: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
            assert_eq!(archivos, ["src/a.js", "tests/a.test.js"]);
            assert_eq!(pruebas.passed, 35);
            self.llamadas.borrow_mut().push("auditar".into());
            Ok(RespuestaAuditor {
                verdict: if self.reparar { VeredictoAuditoria::Repair } else { VeredictoAuditoria::Pass },
                findings: if self.reparar { vec![HallazgoAuditor {
                    file: "src/a.js".into(), message: "Falta validar nulo".into(), severity: None,
                }] } else { vec![] },
            })
        }
    }

    for (sin_trabajo, reparar) in [(false, false), (true, false), (false, true)] {
        let data = std::env::temp_dir().join(format!("reanudar-completa-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        let base = safe_git::inicializar_repo_desechable(&repo).unwrap();
        let mut m = manifiesto_s0();
        m.assignments.truncate(1);
        m.authorized_files = m.assignments[0].write_scope.clone();
        m.project.repo = repo.to_string_lossy().into_owned();
        m.project.base_commit = base.clone();
        let run = uuid::Uuid::new_v4().to_string();
        let anterior = FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        for archivo in &m.authorized_files {
            let ruta = anterior.ruta().join(archivo);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, "trabajo guardado\n").unwrap();
        }
        let diffs = evidence::diff_checkpoint(anterior.ruta(), &base, &m.authorized_files).unwrap();
        anterior.eliminar_todo(&data);
        let ev = serde_json::from_value(serde_json::json!({
            "run_id":run, "project_id":"p1", "objective":m.objective, "mode":"mission",
            "status":"BLOCKED", "changed_files":m.authorized_files,
            "provider_invocations":0, "receipts":[], "extra":{}, "file_diffs":diffs
        })).unwrap();
        crate::objetivo_resultado::guardar_resultado(&data, &ev).unwrap();
        let checkpoint = fase_silencio::recuperar(&data, &m, &run).unwrap().unwrap();
        let fase = fase_silencio::retomar(&data, &m, &checkpoint, &uuid::Uuid::new_v4().to_string()).unwrap();
        m.project.repo = fase.ruta.clone();
        if sin_trabajo {
            safe_git::git_seguro(fase.ruta(), &["reset", "--hard", &base]).unwrap();
        }
        let proveedor = SinCambios { llamadas: RefCell::new(vec![]), reparar };
        let res = ejecutar_mision_s0(&m, &proveedor);
        fase.eliminar_todo(&data);
        fs::remove_dir_all(data).unwrap();
        if sin_trabajo {
            assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES", "{res:?}");
            assert_eq!(res.status, "BLOCKED");
            assert!(res.changed_files.is_empty());
            assert_eq!(res.error.as_deref(), Some("El implementador codex (codex-1) terminó sin modificar archivos"));
            assert_eq!(*proveedor.llamadas.borrow(), ["implementar:0"]);
        } else {
            assert_eq!(res.reason, if reparar { "REPAIR_NO_CHANGES" } else { "AUDITOR_PASS" }, "{res:?}");
            assert_eq!(res.status, if reparar { "BLOCKED" } else { "VERIFIED" });
            assert_eq!(res.changed_files, m.authorized_files);
            let mut esperadas = vec!["implementar:0", "pruebas", "auditar"];
            if reparar { esperadas.push("implementar:1"); }
            assert_eq!(*proveedor.llamadas.borrow(), esperadas);
        }
    }
}

#[test]
fn implementador_sin_cambios_se_detecta_aunque_otro_si_modifique() {
    struct UnoSinCambios;
    impl ProveedorMision for UnoSinCambios {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> { Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }) }
        fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
            Ok(SalidaImplementador { archivos_modificados: if a.agent == "antigravity" { vec![] } else { a.write_scope.clone() }, exit_code: 0 })
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> { panic!("no deben correr pruebas") }
        fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> { panic!("no debe auditar") }
    }
    let res = ejecutar_mision_s0(&manifiesto_s0(), &UnoSinCambios);
    assert_eq!(res.reason, "IMPLEMENTER_NO_CHANGES");
    assert_eq!(res.error.as_deref(), Some("El implementador antigravity (agy-1) no agregó cambios en este intento"));
    assert_eq!(res.changed_files, vec!["src/a.js", "tests/a.test.js"]);
}

#[test]
fn reparacion_exige_cambios_al_agente_con_hallazgos() {
    struct SinCambioEnReparacion(RefCell<Vec<(String, u32)>>);
    impl ProveedorMision for SinCambioEnReparacion {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> { Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() }) }
        fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
            self.0.borrow_mut().push((a.agent.clone(), ciclo));
            Ok(SalidaImplementador { archivos_modificados: if ciclo == 1 { vec![] } else { a.write_scope.clone() }, exit_code: 0 })
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> { Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "ok".into() }) }
        fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
            Ok(if ciclo == 0 { RespuestaAuditor { verdict: VeredictoAuditoria::Repair, findings: vec![
                HallazgoAuditor { file: "src/a.js".into(), message: "Primer hallazgo".into(), severity: None },
                HallazgoAuditor { file: "src/a.js".into(), message: "Falta validar nulo".into(), severity: None },
            ] } } else { RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] } })
        }
    }
    let doble = SinCambioEnReparacion(RefCell::new(vec![]));
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "BLOCKED");
    assert_eq!(res.reason, "REPAIR_NO_CHANGES");
    assert_eq!(res.error.as_deref(), Some("La reparación no cambió nada: el problema sigue. src/a.js: Falta validar nulo"));
    assert!(!res.changed_files.is_empty());
    assert!(!res.error.as_deref().unwrap().contains("Primer hallazgo"));
    assert!(res.error.as_deref().unwrap().chars().count() <= 200);
    assert_eq!(res.cycles, 2);
    assert_eq!(*doble.0.borrow(), vec![("codex".into(), 0), ("antigravity".into(), 0), ("codex".into(), 1)]);
}

#[test]
fn reparacion_sin_cambios_conserva_la_prueba_que_sigue_fallando() {
    struct PruebaFallida;
    impl ProveedorMision for PruebaFallida {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
        }
        fn implementar(&self, a: &AsignacionMision, _: &str, _: &str, ciclo: u32) -> Result<SalidaImplementador, String> {
            Ok(SalidaImplementador { archivos_modificados: if ciclo == 0 { a.write_scope.clone() } else { vec![] }, exit_code: 0 })
        }
        fn correr_pruebas(&self, _: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            Ok(ResultadoPruebasAisladas { ok: false, passed: 1, failed: 1,
                output: "bun test\n(fail) rechaza tickets vacíos\n1 pass\n1 fail".into() })
        }
        fn auditar(&self, _: &[String], _: &ResultadoPruebasAisladas, _: u32) -> Result<RespuestaAuditor, String> {
            panic!("no se audita una prueba fallida")
        }
    }
    let res = ejecutar_mision_s0(&manifiesto_s0(), &PruebaFallida);
    assert_eq!(res.reason, "REPAIR_NO_CHANGES");
    assert_eq!(res.cycles, 2);
    assert_eq!(res.error.as_deref(), Some("La reparación no cambió nada: el problema sigue. Falló la prueba: rechaza tickets vacíos."));
    assert!(res.test_output.unwrap().contains("1 pass\n1 fail"));
    assert!(!res.changed_files.is_empty());
}

#[test]
fn agota_max_repairs_y_bloquea() {
    let rep = RespuestaAuditor {
        verdict: VeredictoAuditoria::Repair,
        findings: vec![HallazgoAuditor {
            file: "src/a.js".into(),
            message: "Sigue fallando".into(),
            severity: None,
        }],
    };
    let doble = DobleMision {
        veredictos: vec![rep.clone(), rep.clone(), rep],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let res = ejecutar_mision_s0(&manifiesto_s0(), &doble);
    assert_eq!(res.status, "BLOCKED");
    assert_eq!(res.reason, "REPAIR_REPEATED_CAUSE");
    assert!(res.error.as_deref().unwrap().contains("[unknown] src/a.js: Sigue fallando"));
}

#[test]
fn hallazgo_fuera_de_alcance_y_repair_sin_hallazgos_explican_bloqueo() {
    let crear = |findings| DobleMision {
        veredictos: vec![RespuestaAuditor { verdict: VeredictoAuditoria::Repair, findings }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let fuera = crear(vec![HallazgoAuditor {
        file: "otro/archivo.js".into(), message: "Cambio inseguro".into(), severity: Some("high".into()),
    }]);
    let res = ejecutar_mision_s0(&manifiesto_s0(), &fuera);
    assert_eq!(res.reason, "FINDING_OUT_OF_SCOPE");
    assert!(res.error.as_deref().unwrap().contains("[high] otro/archivo.js: Cambio inseguro"));

    let manifiesto = manifiesto_s0();
    let sin_hallazgos = crear(vec![]);
    let res = ejecutar_mision_s0(&manifiesto, &sin_hallazgos);
    assert_eq!(res.reason, "AUDIT_UNPARSEABLE");
    assert_eq!(res.cycles, 1);
    assert_eq!(res.provider_invocations, 4);
    assert!(res.error.as_deref().unwrap().contains("REPAIR sin hallazgos"));
}

#[test]
fn violacion_de_alcance_y_auditor_block_y_fallo_de_supervisor() {
    let doble_scope = DobleMision {
        veredictos: vec![],
        llamar_fuera_de_scope: true,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    assert_eq!(
        ejecutar_mision_s0(&manifiesto_s0(), &doble_scope).reason,
        "SCOPE_VIOLATION"
    );

    assert_eq!(*doble_scope.llamadas_impl.borrow(), vec![("codex-1".into(), 0)]);

    let doble_block = DobleMision {
        veredictos: vec![RespuestaAuditor {
            verdict: VeredictoAuditoria::Block,
            findings: vec![HallazgoAuditor {
                file: "src/a.js".into(),
                message: "Riesgo crítico".into(),
                severity: Some("high".into()),
            }],
        }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let bloqueado = ejecutar_mision_s0(&manifiesto_s0(), &doble_block);
    assert_eq!(bloqueado.reason, "AUDITOR_BLOCK");
    assert!(bloqueado.error.as_deref().unwrap().contains("[high] src/a.js: Riesgo crítico"));

    let doble_sup = DobleMision {
        veredictos: vec![],
        llamar_fuera_de_scope: false,
        fallar_supervisor: true,
        llamadas_impl: RefCell::new(vec![]),
    };
    assert_eq!(
        ejecutar_mision_s0(&manifiesto_s0(), &doble_sup).status,
        "FAILED"
    );
}

#[test]
fn asignaciones_del_mismo_agente_reciben_instrucciones_y_reparaciones_separadas() {
    let mut m = manifiesto_s0();
    m.assignments[1].agent = "codex".into();
    let doble = DobleMision {
        veredictos: vec![RespuestaAuditor {
            verdict: VeredictoAuditoria::Repair,
            findings: vec![HallazgoAuditor { file: "src/b.js".into(), message: "Reparar b".into(), severity: None }],
        }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let res = ejecutar_mision_s0(&m, &doble);
    assert_eq!(res.status, "VERIFIED");
    assert_eq!(*doble.llamadas_impl.borrow(), vec![("codex-1".into(), 0), ("agy-1".into(), 0), ("agy-1".into(), 1)]);
}

#[test]
fn repair_con_solo_medium_o_low_aprueba_si_pruebas_pasan_y_high_si_repara() {
    let solo_medium = DobleMision {
        veredictos: vec![RespuestaAuditor {
            verdict: VeredictoAuditoria::Repair,
            findings: vec![HallazgoAuditor { file: "src/a.js".into(), message: "Detalle teórico".into(), severity: Some("medium".into()) }],
        }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let res = ejecutar_mision_s0(&manifiesto_s0(), &solo_medium);
    assert_eq!(res.status, "VERIFIED");
    assert_eq!(res.reason, "AUDITOR_PASS");
    assert_eq!(res.cycles, 1);

    // Un hallazgo high sí debe disparar la reparación antes de aprobar.
    let con_high = DobleMision {
        veredictos: vec![RespuestaAuditor {
            verdict: VeredictoAuditoria::Repair,
            findings: vec![HallazgoAuditor { file: "src/a.js".into(), message: "Fallo grave".into(), severity: Some("high".into()) }],
        }],
        llamar_fuera_de_scope: false,
        fallar_supervisor: false,
        llamadas_impl: RefCell::new(vec![]),
    };
    let res_high = ejecutar_mision_s0(&manifiesto_s0(), &con_high);
    assert_eq!(res_high.status, "VERIFIED");
    assert_eq!(res_high.cycles, 2);
}

mod chat_nuevo {
    use super::*;
    use std::{cell::Cell, fs, path::Path};
    use crate::chat_nuevo::Sesion;

    #[derive(Clone, Copy)]
    enum Conducta {
        Coopera,
        Ignora,
        SinAvance,
        PasoParcial,
        SinNotas,
        Cuota,
        Cancela,
    }

    struct Ejecutor<'a> {
        repo: &'a Path,
        conducta: Conducta,
        pasos: usize,
        activo: bool,
        llamadas: RefCell<Vec<&'static str>>,
        sesiones: Cell<usize>,
    }

    impl ProveedorMision for Ejecutor<'_> {
        fn supervisar(&self, _: &ManifiestoMision) -> Result<PlanSupervisor, String> {
            self.llamadas.borrow_mut().push("supervisor");
            Ok(PlanSupervisor { instrucciones_por_agente: BTreeMap::new() })
        }

        fn implementar(&self, _: &AsignacionMision, _: &str, _: &str, _: u32) -> Result<SalidaImplementador, String> {
            unreachable!("La orquestación envía la sesión al proveedor")
        }

        fn implementar_sesion(
            &self, asignacion: &AsignacionMision, _: &str, prompt: &str, ciclo: u32, chat: Option<&Sesion>,
        ) -> Result<SalidaImplementador, String> {
            assert_eq!(ciclo, 0);
            self.llamadas.borrow_mut().push("implementación");
            let sesion = self.sesiones.get() + 1;
            self.sesiones.set(sesion);
            let senal = self.repo.join(".quimera/cerrar-sesion");
            assert!(!senal.exists());
            assert_eq!(chat.is_some(), self.activo && self.pasos > 0 && asignacion.agent == "codex");
            assert_eq!(prompt.contains(crate::chat_nuevo::CONSIGNA), chat.is_some());
            if sesion > 1 {
                assert!(prompt.contains(&format!("Notas de la sesión {}", sesion - 1)));
                assert!(!self.repo.join(crate::relevo_fase::ARCHIVO).exists());
            }
            if sesion == 2 && matches!(self.conducta, Conducta::Cuota) {
                return Err(crate::cuota_espera::formatear_error("codex", None, "usage limit"));
            }
            if let Some(chat) = chat {
                chat.comenzar(prompt);
                let evento = serde_json::json!({
                    "type": "item.completed", "item": {"type": "agent_message", "text": "a".repeat(400_000)}
                }).to_string();
                chat.observar(&evento);
                assert_eq!(senal.is_file(), chat.puede_pedir_cierre);
            }
            fs::create_dir_all(self.repo.join(".quimera")).unwrap();
            let cantidad = match self.conducta {
                Conducta::Ignora => self.pasos,
                Conducta::SinAvance | Conducta::PasoParcial => 1,
                _ => sesion.min(self.pasos),
            };
            fs::write(self.repo.join(crate::avance_fase::ARCHIVO_AVANCE),
                serde_json::json!({"terminados": (0..cantidad).collect::<Vec<_>>()}).to_string()).unwrap();
            if !matches!(self.conducta, Conducta::SinNotas) {
                fs::write(self.repo.join(crate::relevo_fase::ARCHIVO), format!("Notas de la sesión {sesion}")).unwrap();
            }
            if sesion > 1 && matches!(self.conducta, Conducta::SinAvance) {
                return Ok(SalidaImplementador { archivos_modificados: Vec::new(), exit_code: 0 });
            }
            let archivo = &asignacion.write_scope[0];
            let ruta = self.repo.join(archivo);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, format!("Trabajo de la sesión {sesion}")).unwrap();
            Ok(SalidaImplementador { archivos_modificados: vec![archivo.clone()], exit_code: 0 })
        }

        fn verificar_continuacion(&self) -> Result<(), String> {
            if matches!(self.conducta, Conducta::Cancela) {
                return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
            }
            Ok(())
        }

        fn correr_pruebas(&self, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
            assert_eq!(archivos, ["src/a.js"]);
            self.llamadas.borrow_mut().push("pruebas");
            Ok(ResultadoPruebasAisladas { ok: true, passed: 1, failed: 0, output: "1 pass".into() })
        }

        fn auditar(&self, archivos: &[String], pruebas: &ResultadoPruebasAisladas, ciclo: u32) -> Result<RespuestaAuditor, String> {
            assert_eq!(archivos, ["src/a.js"]);
            assert_eq!(ciclo, 0);
            assert!(pruebas.ok);
            self.llamadas.borrow_mut().push("auditoría");
            Ok(RespuestaAuditor { verdict: VeredictoAuditoria::Pass, findings: vec![] })
        }
    }

    fn correr(conducta: Conducta, pasos: usize, presupuesto: u32, tope: Option<u32>,
              activo: bool, agente: &str, sesiones: usize, motivo: &str) {
        let data = std::env::temp_dir().join(format!("fase-chat-{}", uuid::Uuid::new_v4()));
        let repo = data.join("repo");
        let base = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let run = uuid::Uuid::new_v4().to_string();
        let fase = crate::fases_git::FaseWorktree::crear(&data, &repo, &run, &base).unwrap();
        let mut m = manifiesto_s0();
        m.assignments.truncate(1);
        m.assignments[0].agent = agente.into();
        m.authorized_files = m.assignments[0].write_scope.clone();
        m.project.repo = fase.ruta.clone();
        m.project.base_commit = base;
        m.budget.as_mut().unwrap().max_provider_invocations = presupuesto;
        m.turno.tope_invocaciones = tope;
        let plan = crate::planificacion_fases::FasePrevista {
            id: "1".into(), pasos: (0..pasos).map(|n| format!("Paso {n}")).collect(), ..Default::default()
        };
        m.datos_proyecto = Some(serde_json::json!({"plan_fase": plan}));
        assert!(crate::chat_nuevo::activo(&data));
        if !activo {
            crate::chat_nuevo::guardar(&data, false).unwrap();
            assert!(!crate::chat_nuevo::activo(&data));
        }
        let doble = Ejecutor { repo: fase.ruta(), conducta, pasos, activo,
            llamadas: RefCell::default(), sesiones: Cell::new(0) };
        let resultado = ejecutar_mision_s0(&m, &doble);
        fase.eliminar_todo(&data);
        fs::remove_dir_all(data).unwrap();
        assert_eq!(resultado.reason, motivo, "{resultado:?}");
        assert_eq!(resultado.cycles, 1);
        assert_eq!(doble.sesiones.get(), sesiones);
        let mut esperadas = vec!["supervisor"];
        esperadas.extend(std::iter::repeat_n("implementación", sesiones));
        if motivo == "AUDITOR_PASS" { esperadas.extend(["pruebas", "auditoría"]); }
        assert_eq!(*doble.llamadas.borrow(), esperadas);
        assert_eq!(resultado.provider_invocations, 1 + sesiones as u32 + u32::from(motivo == "AUDITOR_PASS"));
    }

    #[test]
    fn continua_con_relevo_y_luego_prueba_y_audita_una_vez() {
        correr(Conducta::Coopera, 3, 5, None, true, "codex", 3, "AUDITOR_PASS");
    }

    #[test]
    fn agente_que_ignora_la_senal_y_termina_todo_sigue_a_pruebas() {
        correr(Conducta::Ignora, 3, 10, None, true, "codex", 1, "AUDITOR_PASS");
    }

    #[test]
    fn sin_avance_nuevo_o_sin_notas_de_la_sesion_no_abre_otro_chat() {
        correr(Conducta::SinAvance, 8, 10, None, true, "codex", 2, "AUDITOR_PASS");
        correr(Conducta::SinNotas, 8, 10, None, true, "codex", 1, "AUDITOR_PASS");
    }

    #[test]
    fn archivos_nuevos_sin_completar_un_paso_abren_otro_chat_hasta_el_tope() {
        correr(Conducta::PasoParcial, 8, 20, None, true, "codex", 6, "AUDITOR_PASS");
    }

    #[test]
    fn abre_como_maximo_seis_sesiones() {
        correr(Conducta::Coopera, 12, 20, None, true, "codex", 6, "AUDITOR_PASS");
    }

    #[test]
    fn presupuesto_justo_reserva_la_auditoria_y_respeta_el_tope_del_operador() {
        correr(Conducta::Coopera, 8, 3, None, true, "codex", 1, "AUDITOR_PASS");
        correr(Conducta::Coopera, 8, 10, Some(4), true, "codex", 2, "AUDITOR_PASS");
    }

    #[test]
    fn cuota_en_la_segunda_sesion_conserva_el_resultado_de_cuota() {
        correr(Conducta::Cuota, 8, 10, None, true, "codex", 2, crate::cuota_espera::MOTIVO_CUOTA_AGOTADA);
    }

    #[test]
    fn cancelacion_entre_sesiones_detiene_la_fase() {
        correr(Conducta::Cancela, 8, 10, None, true, "codex", 1, "IMPLEMENTER_FAILED");
    }

    #[test]
    fn sin_pasos_sin_ajuste_o_sin_codex_no_se_ofrece_continuacion() {
        correr(Conducta::Coopera, 0, 10, None, true, "codex", 1, "AUDITOR_PASS");
        correr(Conducta::Coopera, 8, 10, None, false, "codex", 1, "AUDITOR_PASS");
        correr(Conducta::Coopera, 8, 10, None, true, "claude", 1, "AUDITOR_PASS");
        correr(Conducta::Coopera, 8, 10, None, true, "antigravity", 1, "AUDITOR_PASS");
    }
}
