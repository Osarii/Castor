use super::*;
use crate::{agents::{ConfigAgentes, construir_solicitud_rol, RolAgente}, isolation::SalidaAislada};
use crate::proveedor_real::evento_terminal::analizar_con_ahora;
use std::sync::{Arc, atomic::{AtomicU32, Ordering}};

struct Entorno { raiz: PathBuf, data: PathBuf, cfg: ConfigAgentes }
impl Entorno {
    fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("cupos-{}", uuid::Uuid::new_v4()));
        let cfg = ConfigAgentes { claude_bin: "no-ejecutar".into(), codex_bin: "no-ejecutar".into(), agy_bin: "no-ejecutar".into(),
            home_dir: raiz.clone(), codex_home: raiz.join("codex"), claude_config_dir: raiz.join("claude"), agy_home: raiz.join("agy"),
            worktree: raiz.clone(), permitir_llavero_agy: false};
        Self { data: raiz.join("cerebro"), raiz, cfg }
    }
    fn config(&self, config: Value) {
        super::super::comando(&self.data, "cupos_guardar", json!({"config":config})).unwrap();
    }
    fn llamar(&self, p: &str, salida: SalidaAislada) -> Result<SalidaAislada, String> {
        let mut sol = construir_solicitud_rol(&self.cfg, p, RolAgente::Revision, "prueba").unwrap();
        ejecutar(Some(&self.data), &self.cfg, p, "supervisor", &mut sol, |_| Ok(salida))
    }
}
impl Drop for Entorno { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.raiz); } }
fn salida(codigo: i32, texto: &str) -> SalidaAislada { SalidaAislada { exit_code: codigo, stdout: texto.into(), stderr: String::new() } }

#[test]
fn apagado_no_escribe_ni_cambia_solicitud_o_salida() {
    let e = Entorno::nuevo();
    let estado = super::super::comando(&e.data, "cupos_estado", Value::Null).unwrap();
    assert_eq!(estado["config"], json!({"recordar":false,"diario":null,"escalera":{}}));
    assert_eq!(e.llamar("codex", salida(1, "cuota agotada")).unwrap().stdout, "cuota agotada");
    assert!(!e.raiz.exists());
}
#[test]
fn tope_atomico_no_lanza_de_mas_y_reinicia_solo_al_avanzar_dia() {
    let e = Entorno::nuevo(); e.config(json!({"recordar":false,"diario":2,"escalera":{}}));
    let llamadas = Arc::new(AtomicU32::new(0));
    std::thread::scope(|s| {
        let hilos: Vec<_> = (0..8).map(|_| s.spawn(|| {
            let mut sol = construir_solicitud_rol(&e.cfg, "codex", RolAgente::Revision, "p").unwrap();
            ejecutar(Some(&e.data), &e.cfg, "codex", "supervisor", &mut sol, |_| { llamadas.fetch_add(1, Ordering::SeqCst); Ok(salida(0, "")) })
        })).collect();
        assert_eq!(hilos.into_iter().map(|h| h.join().unwrap()).filter(Result::is_ok).count(), 2);
    });
    assert_eq!(llamadas.load(Ordering::SeqCst), 2);
    let hoy = super::super::lecciones::ahora() / 86400;
    almacen::cambiar(&e.data, |d| { d.dia = hoy + 1; Ok(()) }).unwrap();
    assert!(e.llamar("claude", salida(0, "")).unwrap_err().contains("CEREBRO_CUPOS_ESPERA"));
    almacen::cambiar(&e.data, |d| { d.dia = hoy - 1; Ok(()) }).unwrap();
    assert!(e.llamar("claude", salida(0, "")).is_ok());
    assert_eq!(almacen::leer(&e.data).unwrap().invocaciones, 1);
}
#[test]
fn recuerda_por_perfil_y_proveedor_sin_reintentar_y_vence_en_fecha() {
    let e = Entorno::nuevo(); e.config(json!({"recordar":true,"diario":null,"escalera":{}}));
    let resultado = e.llamar("codex", salida(1, r#"{"type":"error","error":{"code":"usage_limit_reached","retry_after":60}}"#)).unwrap_err();
    assert!(resultado.starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert!(e.llamar("codex", salida(0, "no debe llegar")).is_err());
    assert!(e.llamar("claude", salida(0, "")).is_ok());
    let mut otra = e.cfg.clone(); otra.codex_home = e.raiz.join("otra");
    let mut sol = construir_solicitud_rol(&otra, "codex", RolAgente::Revision, "p").unwrap();
    assert!(ejecutar(Some(&e.data), &otra, "codex", "supervisor", &mut sol, |_| Ok(salida(0, ""))).is_ok());
    let k = clave("codex", &e.cfg.codex_home);
    almacen::cambiar(&e.data, |d| { d.cuentas.get_mut(&k).unwrap().bloqueo.as_mut().unwrap().hasta = Some(1); Ok(()) }).unwrap();
    assert!(e.llamar("codex", salida(0, "")).is_ok());
    assert_eq!(almacen::leer(&e.data).unwrap().invocaciones, 4);
}
#[test]
fn fecha_desconocida_solo_lectura_fresca_completa_o_confirmacion_explicita() {
    let e = Entorno::nuevo(); e.config(json!({"recordar":true,"diario":null,"escalera":{}}));
    e.llamar("codex", salida(1, "cuota agotada")).unwrap_err();
    let mut v = json!({"motivo":null,"datos":{"primary":{"usedPercent":10},"secondary":{"usedPercent":10}},"recibidoEn":1});
    assert!(confirmar_lectura(&e.data, "codex", &e.cfg.codex_home, &v).is_err());
    assert!(e.llamar("codex", salida(0, "")).is_err());
    v["recibidoEn"] = json!(ahora_ms() + 1); v["datos"]["primary"]["usedPercent"] = Value::Null;
    confirmar_lectura(&e.data, "codex", &e.cfg.codex_home, &v).unwrap();
    assert!(e.llamar("codex", salida(0, "")).is_err());
    v["datos"]["primary"]["usedPercent"] = json!(10);
    confirmar_lectura(&e.data, "codex", &e.cfg.codex_home, &v).unwrap();
    assert!(e.llamar("codex", salida(0, "")).is_ok());
    e.llamar("claude", salida(1, "cuota agotada")).unwrap_err();
    let k = clave("claude", &e.cfg.claude_config_dir);
    assert!(comando(&e.data, "cupos_confirmar", json!({"clave":k})).is_err());
    comando(&e.data, "cupos_confirmar", json!({"clave":k,"confirmado":true})).unwrap();
    assert!(e.llamar("claude", salida(0, "")).is_ok());
}
#[test]
fn escalera_sin_repetir_conserva_esfuerzo_y_sube_solo_por_fallo_del_cli() {
    let e = Entorno::nuevo(); e.config(json!({"recordar":false,"diario":null,"escalera":{"codex":["economico","caro"]}}));
    let mut sol = construir_solicitud_rol(&e.cfg, "codex", RolAgente::Revision, "prompt").unwrap();
    crate::agents::aplicar_modelo(&mut sol, "codex", &crate::mission::ConfigModelo { modelo:Some("anterior".into()), esfuerzo:Some("high".into()) });
    for (modelo, codigo, texto) in [("economico",1,"fallo"),("caro",0,"listo"),("economico",1,"OAuth expired"),("economico",1,"cuota agotada"),("economico",0,"listo")] {
        let mut llamadas = 0;
        ejecutar(Some(&e.data), &e.cfg, "codex", "supervisor", &mut sol, |s| {
            llamadas += 1;
            assert_eq!(s.args.iter().filter(|a| a.as_str() == "-m").count(), 1);
            assert!(s.args.windows(2).any(|a| a == ["-m", modelo]));
            assert!(s.args.contains(&"model_reasoning_effort=high".into()) && s.args.contains(&"prompt".into()));
            Ok(salida(codigo, texto))
        }).unwrap();
        assert_eq!(llamadas, 1);
    }
}
#[test]
fn cupos_registra_la_cuota_del_resultado_anidado_de_gravity() {
    let e = Entorno::nuevo();
    e.config(json!({"recordar":true,"diario":null,"escalera":{}}));
    let evento = r#"{"event":"result","result":{"status":"ERROR","error":{"code":"RESOURCE_EXHAUSTED"}}}"#;
    assert!(e.llamar("agy", salida(0, evento)).unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    let estado = almacen::leer(&e.data).unwrap();
    let cuenta = &estado.cuentas[&clave("agy", &e.cfg.agy_home)];
    assert!(cuenta.bloqueo.is_some() && cuenta.pasos.is_empty());
}

#[test]
fn escalera_respeta_el_evento_terminal_con_codigo_cero() {
    let e = Entorno::nuevo();
    e.config(json!({"recordar":false,"diario":null,"escalera":{"codex":["economico","caro"],"claude":["economico","caro"]}}));
    for (agente, modelo, texto) in [
        ("codex", "economico", r#"{"type":"turn.failed","error":{"message":"fallo interno"}}"#),
        ("codex", "caro", r#"{"type":"turn.failed","error":{"code":"usage_limit_reached"}}"#),
        ("codex", "caro", r#"{"type":"turn.completed"}"#),
        ("codex", "economico", r#"{"type":"turn.completed"}"#),
        ("claude", "economico", r#"{"type":"result","is_error":true,"result":"OAuth expired"}"#),
        ("claude", "economico", r#"{"type":"result","is_error":true,"result":"fallo interno"}"#),
        ("claude", "caro", r#"{"type":"result","is_error":false}"#),
    ] {
        let mut sol = construir_solicitud_rol(&e.cfg, agente, RolAgente::Revision, "prueba").unwrap();
        ejecutar(Some(&e.data), &e.cfg, agente, "auditor", &mut sol, |sol| {
            assert!(sol.args.windows(2).any(|a| matches!(a[0].as_str(), "-m" | "--model") && a[1] == modelo), "{agente}: {texto}");
            Ok(salida(0, texto))
        }).unwrap();
    }
}

#[test]
fn escalera_no_interpreta_el_prompt_como_opciones() {
    let e = Entorno::nuevo();
    e.config(json!({"recordar":false,"diario":null,"escalera":{"claude":["economico","caro"],"codex":["economico","caro"],"agy":["economico","caro"]}}));
    for p in ["claude", "codex", "agy"] {
        for prompt in ["--model", "-m", "-p", "--print", "--"] {
            let mut sol = construir_solicitud_rol(&e.cfg, p, RolAgente::Revision, prompt).unwrap();
            crate::agents::aplicar_modelo(&mut sol, p, &crate::mission::ConfigModelo { modelo: Some("anterior".into()), esfuerzo: None });
            let mut esperado = sol.args.clone();
            let i = esperado.iter().position(|a| a == "anterior").unwrap();
            esperado[i] = "economico".into();
            ejecutar(Some(&e.data), &e.cfg, p, "supervisor", &mut sol, |s| {
                assert_eq!(s.args, esperado, "Proveedor {p}, prompt {prompt}");
                Ok(salida(0, ""))
            }).unwrap();
        }
    }
}
#[test]
fn senales_no_confunden_respuestas_normales_y_combinan_ventanas() {
    assert!(!analizar_con_ahora("codex", &salida(0, r#"{"result":"explica rate limit"}"#), 100).es_cuota());
    assert!(!analizar_con_ahora("codex", &salida(1, "conexión interrumpida"), 100).es_cuota());
    let larga = format!("{}{}", "salida\n".repeat(4096), r#"{"is_error":true,"result":"cuota agotada"}"#);
    assert!(analizar_con_ahora("claude", &salida(0, &larga), 100).es_cuota());
    let mut v = json!({"datos":{"primary":{"usedPercent":100,"resetsAt":super::super::lecciones::ahora()+60},"secondary":{"usedPercent":100}},"motivo":null});
    assert!(senales::lectura(&v).unwrap().unwrap().hasta.is_none());
    v["datos"]["secondary"]["resetsAt"] = json!(super::super::lecciones::ahora()+120);
    assert_eq!(senales::lectura(&v).unwrap().unwrap().hasta, v["datos"]["secondary"]["resetsAt"].as_u64());
}

#[test]
fn senales_literales_bloquean_los_tres_proveedores_sin_escalar() {
    for p in ["codex", "claude", "agy"] {
        for texto in [
            "ERROR: You’ve hit your usage limit. Upgrade to Pro (https://chatgpt.com/explore/pro), visit https://chatgpt.com/settings/usage to purchase more credits or try again at 10:06 PM.",
            "usage limit", "rate limit", "429", "RESOURCE_EXHAUSTED", "quota",
        ] {
            let e = Entorno::nuevo();
            e.config(json!({"recordar":true,"diario":null,"escalera":{(p):["economico","caro"]}}));
            assert!(e.llamar(p, SalidaAislada { exit_code:1, stdout:String::new(), stderr:texto.into() }).unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"), "{p}: {texto}");
            let mut sol = construir_solicitud_rol(&e.cfg, p, RolAgente::Revision, "p").unwrap();
            assert!(ejecutar(Some(&e.data), &e.cfg, p, "supervisor", &mut sol, |_| panic!("No repetir {p}")).is_err());
            let d = almacen::leer(&e.data).unwrap();
            assert_eq!(d.invocaciones, 1);
            assert!(d.cuentas.values().all(|c| c.bloqueo.is_some() && c.pasos.is_empty()));
        }
    }
    for texto in ["conexión interrumpida", "archivo 14290 ausente", "quotations inválidas"] {
        assert!(!analizar_con_ahora("codex", &salida(1, texto), 100).es_cuota(), "{texto}");
    }
    for texto in ["usage limit", "rate limit", "429", "RESOURCE_EXHAUSTED", "quota"] {
        assert!(!analizar_con_ahora("codex", &salida(0, texto), 100).es_cuota(), "Una explicación exitosa no bloquea: {texto}");
    }
}

#[test]
fn tope_compartido_y_escalera_con_ejecutor_simulado_para_cada_proveedor() {
    for p in ["codex", "claude", "agy"] {
        let e = Entorno::nuevo();
        e.config(json!({"recordar":true,"diario":3,"escalera":{(p):["economico","caro"]}}));
        for (modelo, codigo) in [("economico",1),("caro",0),("economico",0)] {
            let mut sol = construir_solicitud_rol(&e.cfg, p, RolAgente::Revision, "prompt").unwrap();
            let mut llamadas = 0;
            ejecutar(Some(&e.data), &e.cfg, p, "supervisor", &mut sol, |s| {
                llamadas += 1;
                assert!(s.args.windows(2).any(|a| matches!(a[0].as_str(), "-m" | "--model") && a[1] == modelo), "{p}: {modelo}");
                Ok(salida(codigo, "resultado común"))
            }).unwrap();
            assert_eq!(llamadas, 1);
        }
        for siguiente in ["codex", "claude", "agy"] {
            let mut sol = construir_solicitud_rol(&e.cfg, siguiente, RolAgente::Revision, "p").unwrap();
            assert!(ejecutar(Some(&e.data), &e.cfg, siguiente, "supervisor", &mut sol, |_| panic!("Tope agotado por {p}")).unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
        }
        assert_eq!(almacen::leer(&e.data).unwrap().invocaciones, 3);
    }
}
#[test]
fn valida_configuracion_y_conserva_almacen_danado() {
    let e = Entorno::nuevo();
    for c in [json!({"recordar":true,"diario":0,"escalera":{}}),json!({"recordar":true,"diario":null,"escalera":{"codex":["a","a"]}}),json!({"recordar":true,"diario":null,"escalera":{"otro":["a","b"]}})] {
        assert!(comando(&e.data, "cupos_guardar", json!({"config":c})).is_err());
    }
    assert!(!e.raiz.exists());
    std::fs::create_dir_all(e.data.join("cupos")).unwrap();
    std::fs::write(e.data.join("cupos/estado.json"), "dañado").unwrap();
    assert!(e.llamar("codex", salida(0, "")).is_err());
    assert_eq!(std::fs::read_to_string(e.data.join("cupos/estado.json")).unwrap(), "dañado");
}
#[test]
fn desactivar_durante_invocacion_no_guarda_bloqueo_ni_escala() {
    let e = Entorno::nuevo(); e.config(json!({"recordar":true,"diario":null,"escalera":{}}));
    let mut sol = construir_solicitud_rol(&e.cfg, "codex", RolAgente::Revision, "p").unwrap();
    let resultado = ejecutar(Some(&e.data), &e.cfg, "codex", "supervisor", &mut sol, |_| {
        e.config(json!({"recordar":false,"diario":null,"escalera":{}}));
        Ok(salida(1, "cuota agotada"))
    });
    assert!(resultado.unwrap_err().starts_with("CEREBRO_CUPOS_ESPERA:"));
    assert!(almacen::leer(&e.data).unwrap().cuentas.values().all(|c| c.bloqueo.is_none() && c.pasos.is_empty()));
}
#[cfg(unix)]
#[test]
fn rechaza_enlaces_sin_escribir_fuera_del_almacen() {
    let e = Entorno::nuevo(); std::fs::create_dir_all(&e.data).unwrap();
    std::os::unix::fs::symlink(&e.raiz, e.data.join("cupos")).unwrap();
    assert!(comando(&e.data, "cupos_estado", Value::Null).is_err());
    assert!(comando(&e.data, "cupos_guardar", json!({"config":{"recordar":true,"diario":null,"escalera":{}}})).is_err());
    assert!(!e.raiz.join("estado.json").exists());
}
