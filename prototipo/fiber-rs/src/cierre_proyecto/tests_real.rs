use super::*;
#[test]
fn cierre_json_con_prosa_y_compatibilidad() {
    for texto in [
        format!("Aquí está\n{}", borrador(false)),
        format!("```json\n{}\n```", borrador(false)),
    ] {
        assert!(validar(&texto, 1, false).is_ok());
    }
    let viejo = serde_json::to_value(CierreProyecto::default()).unwrap();
    assert!(viejo.get("prueba_real").is_none());
    assert!(
        serde_json::from_value::<CierreProyecto>(viejo)
            .unwrap()
            .prueba_real
            .is_none()
    );
}

#[test]
fn prueba_real_sin_sesion() {
    let (temp, mut o) = proyecto(false);
    preparar_medicion(
        &temp.0,
        &mut o,
        r#"await Bun.write(process.env.QUIMERA_PRUEBA_RESULTADO,JSON.stringify({metricas:{filas:42}}))"#,
    );
    let proyecto = ProyectoCierre::nuevo(&o, None).unwrap();
    let cancelar = AtomicBool::new(false);
    for lanzar in [
        (|_: &crate::isolation::SolicitudAislada, _: &AtomicBool| Err("TIMEOUT".into()))
            as real::Lanzar,
        |_, _| {
            Ok(crate::isolation::SalidaAislada {
                exit_code: 1,
                stdout: String::new(),
                stderr: String::new(),
            })
        },
    ] {
        let fallo = real::medir(lanzar, &temp.0, &proyecto, &cancelar)
            .unwrap()
            .unwrap();
        assert!(fallo.error.is_some());
        assert!(!fallo.regresion);
    }
    ejecutar_con_compuerta(
        &temp.0,
        &o,
        "sin-sesion",
        true,
        &AtomicBool::new(false),
        |sol, _| {
            assert_eq!(sol.timeout_ms, Some(60_000));
            assert_eq!(sol.escritura_rw, [sol.cwd.clone()]);
            assert!(!sol.permitir_red);
            let ruta = &sol
                .env
                .iter()
                .find(|(k, _)| k == "QUIMERA_PRUEBA_RESULTADO")
                .unwrap()
                .1;
            fs::write(ruta, r#"{"metricas":{"filas":42}}"#).unwrap();
            Ok(crate::isolation::SalidaAislada {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        },
        &mut |_,_| Err("Sin agente".into()),
        |_, _| (Err("Sin sesión".into()), vec![]),
        |_, _, _| panic!(),
    )
    .unwrap();
    let c = leer(&temp.0, &o.id).unwrap().unwrap();
    let r = c.prueba_real.unwrap();
    assert_eq!(r.error, None);
    assert_eq!(r.ahora["filas"], 42.);
    assert!(c.resumen.unwrap().contains("Primera medición"));
    assert!(c.error_recorrido.is_none());
    let mala = real::medir(
        |sol, _| {
            let ruta = &sol
                .env
                .iter()
                .find(|(k, _)| k == "QUIMERA_PRUEBA_RESULTADO")
                .unwrap()
                .1;
            fs::write(ruta, r#"{"metricas":{"filas":31}}"#).unwrap();
            Ok(crate::isolation::SalidaAislada {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        },
        &temp.0,
        &proyecto,
        &cancelar,
    )
    .unwrap()
    .unwrap();
    assert!(mala.regresion);
    assert_eq!(mala.antes["filas"], 42.);
    assert!(mala.error.unwrap().contains("filas"));
    let nueva = real::medir(|_, _| Err("TIMEOUT".into()), &temp.0, &proyecto, &cancelar)
        .unwrap()
        .unwrap();
    assert_eq!(nueva.antes["filas"], 42.);
}

#[test]
fn dos_reparaciones_reales_como_maximo() {
    let (_temp, mut o) = proyecto(true);
    o.tareas[0].entrada.variantes[0].manifiesto["assignments"] = json!([
        {"id":"desarrollo", "agent":"codex", "write_scope":["index.html"]}
    ]);
    o.politica.intentos_totales = 5;
    for esperado in [true, true, false] {
        let commit = o.tareas.last().unwrap().integrada_en.clone().unwrap();
        assert_eq!(
            agregar_reparacion(&mut o, &commit, "Prueba real: filas antes 5 ahora 3").unwrap(),
            esperado
        );
        let t = o.tareas.last_mut().unwrap();
        t.integrada_en = Some(commit);
        t.estado = EstadoTarea::Verificada;
        t.motivo = "Integrada".into();
    }
}

#[test]
fn datos_ausentes_y_errores_del_proceso() {
    let (temp, o) = proyecto(false);
    let p = ProyectoCierre::nuevo(&o, None).unwrap();
    let repo = temp.0.join("repo");
    fs::write(repo.join(".gitignore"), "quimera.prueba-real.local.json\n").unwrap();
    fs::write(
        repo.join("quimera.prueba-real.local.json"),
        json!({"datos":temp.0.join("ausentes")}).to_string(),
    )
    .unwrap();
    let mut r = real::Resultado::default();
    assert!(real::datos(&p.repo, &mut r).is_err());
    assert!(!r.regresion);
}

fn preparar_medicion(raiz: &Path, o: &mut Objetivo, script: &str) {
    let repo = raiz.join("repo");
    fs::write(
        repo.join("quimera.prueba-real.json"),
        r#"{"comando":["bun","real.ts"],"minutos":1,"metricas":{"filas":{"mejor":"mayor"}}}"#,
    )
    .unwrap();
    fs::write(repo.join("real.ts"), script).unwrap();
    git_seguro(&repo, &["add", "--", "real.ts", "quimera.prueba-real.json"]).unwrap();
    let arbol = git_seguro(&repo, &["write-tree"]).unwrap();
    let base = o.tareas[0].integrada_en.clone().unwrap();
    o.tareas[0].integrada_en =
        Some(crate::safe_git::commit_tree(&repo, &arbol, &base, "Medición").unwrap());
}

#[test]
fn referencia_por_carpeta() {
    let (temp, mut o) = proyecto(false);
    preparar_medicion(&temp.0, &mut o, "");
    let cancelar = AtomicBool::new(false);
    let primero = ProyectoCierre::nuevo(&o, None).unwrap();
    let r = real::medir(
        |sol, _| {
            let (_, ruta) = sol.env.iter().find(|(k, _)| k == "QUIMERA_PRUEBA_RESULTADO").unwrap();
            fs::write(ruta, r#"{"metricas":{"filas":42}}"#).unwrap();
            Ok(crate::isolation::SalidaAislada {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            })
        },
        &temp.0,
        &primero,
        &cancelar,
    ).unwrap().unwrap();
    assert_eq!(r.error, None);

    let consultar = |objetivo: &Objetivo| {
        let p = ProyectoCierre::nuevo(objetivo, None).unwrap();
        real::medir(|_, _| Err("TIMEOUT".into()), &temp.0, &p, &cancelar)
            .unwrap().unwrap().antes
    };
    let mut ronda = o.clone();
    ronda.id = Uuid::new_v4().to_string();
    ronda.tareas[0].entrada.variantes[0].manifiesto["project"]["id"] = json!("otra-ronda");
    assert_eq!(consultar(&ronda)["filas"], 42.);

    let (otra, mut distinto) = proyecto(false);
    preparar_medicion(&otra.0, &mut distinto, "");
    assert!(consultar(&distinto).is_empty());
}

#[cfg(target_os = "macos")]
#[test]
#[ignore]
fn prueba_real_con_aislamiento() {
    let (temp, mut o) = proyecto(false);
    let datos = temp.0.join("datos");
    fs::create_dir(&datos).unwrap();
    fs::write(datos.join("filas"), "42").unwrap();
    let repo = temp.0.join("repo");
    fs::write(repo.join(".gitignore"), "quimera.prueba-real.local.json\n").unwrap();
    fs::write(
        repo.join("quimera.prueba-real.local.json"),
        json!({"datos": datos}).to_string(),
    ).unwrap();
    preparar_medicion(&temp.0, &mut o, r#"
        import { readFileSync, writeFileSync } from "node:fs";
        const dir = process.env.QUIMERA_PRUEBA_DATOS;
        const filas = Number(readFileSync(dir + "/filas", "utf8"));
        try {
            writeFileSync(dir + "/nuevo", "x");
            throw new Error("Se permitió escribir en datos");
        } catch (e) {
            if (!["EPERM", "EACCES"].includes(e.code)) throw e;
        }
        const bloqueado = await fetch("https://example.com/").then(() => false, () => true);
        if (!bloqueado) throw new Error("Se permitió salir a internet");
        await Bun.write(process.env.QUIMERA_PRUEBA_RESULTADO, JSON.stringify({metricas: {filas}}));
    "#);
    let p = ProyectoCierre::nuevo(&o, None).unwrap();
    let r = real::medir(real::lanzar, &temp.0, &p, &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    assert_eq!(r.error, None);
    assert_eq!(r.ahora["filas"], 42.);
}
