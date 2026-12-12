use std::sync::Arc;
use std::time::{Duration, Instant};

use fiber_rs::autonomia::{comando, paso_objetivo};
use fiber_rs::fases_integracion::integrar_fase;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::objetivos::EstadoTarea;
use fiber_rs::objetivos_store::ObjetivosStore;
use fiber_rs::runner::EjecutorMision;
use fiber_rs::safe_git::{archivos_modificados, git_seguro, head_sha};
use std::sync::atomic::Ordering;
use serde_json::json;

use super::ayuda::*;

fn ejecutar(e: &Entorno, id: &str, limite_global: usize) {
    let ejecutor = EjecutorFases::con_pausa(50);
    let mut store = e.store();
    paso_objetivo(&mut store, ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(limite_global), id).unwrap();
}

fn integrar(e: &Entorno, id: &str, tarea: &str) -> Result<serde_json::Value, String> {
    let ejecutor: Arc<dyn EjecutorMision> = EjecutorFases::con_pausa(0);
    comando(&e.data, ejecutor, "confirmar_integracion", json!({"id": id, "tarea": tarea}))
}

#[test]
fn la_compuerta_integra_la_rama_y_mueve_la_base_de_las_pendientes() {
    let e = Entorno::nuevo();
    let mut manual = e.tarea("manual", "src/manual.rs", &[]);
    manual.revision_manual = true;
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("dep", "src/dep.rs", &["a"]), manual]);
    ejecutar(&e, &id, 4);
    assert_eq!(e.tarea_de(&id, "dep").estado, EstadoTarea::EsperandoAprobacion);

    let rama = e.tarea_de(&id, "a").rama_fase.unwrap();
    let resultado = integrar(&e, &id, "a").unwrap();
    let nueva_base = head_sha(&e.repo).unwrap();
    assert_ne!(nueva_base, e.base);
    assert_eq!(std::fs::read_to_string(e.repo.join("src/a.rs")).unwrap(), "contenido de a\n");
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());
    assert!(!e.rama_existe(&rama), "la rama integrada se elimina");
    assert!(!e.data.join("fases-meta").join(format!("{}.json", rama.trim_start_matches("castor/fase/"))).exists());
    assert!(resultado["tareas"].as_array().unwrap().iter().any(|t| t["entrada"]["id"] == "a" && t["integrada_en"] == nueva_base));

    // Los manifiestos que no empezaron se mueven a la nueva base y la dependiente queda confirmada.
    let manual = e.tarea_de(&id, "manual");
    assert_eq!(manual.entrada.variantes[0].manifiesto["project"]["base_commit"], nueva_base.as_str());
    let dep = e.tarea_de(&id, "dep");
    assert_eq!(dep.base_integrada.as_deref(), Some(nueva_base.as_str()));
    assert_eq!(dep.estado, EstadoTarea::EsperandoAprobacion);
    assert!(dep.motivo.starts_with("BLOQUEO:"));
    let ejecutor: Arc<dyn EjecutorMision> = EjecutorFases::con_pausa(0);
    comando(&e.data, ejecutor.clone(), "revisar_recuperacion", json!({"id": id, "tarea": "dep"})).unwrap();
    comando(&e.data, ejecutor, "aprobar_tarea", json!({"id": id, "tarea": "dep", "confirmado": true})).unwrap();

    // La dependiente ahora corre sobre la base integrada y ve el archivo de su dependencia.
    ejecutar(&e, &id, 4);
    let dep = e.tarea_de(&id, "dep");
    assert_eq!(dep.estado, EstadoTarea::Verificada, "{}", dep.motivo);
    assert_eq!(dep.entrada.variantes[0].manifiesto["project"]["base_commit"], nueva_base.as_str());
    assert!(integrar(&e, &id, "a").is_err(), "una fase ya integrada no se integra dos veces");
}

#[test]
fn un_conflicto_con_la_base_que_se_movio_se_detecta_y_no_deja_rastro() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])]);
    ejecutar(&e, &id, 4);
    // El operador cambia la base: edita el mismo archivo que la fase `a`.
    std::fs::create_dir_all(e.repo.join("src")).unwrap();
    std::fs::write(e.repo.join("src/a.rs"), "otro contenido\n").unwrap();
    git_seguro(&e.repo, &["add", "-A"]).unwrap();
    git_seguro(&e.repo, &["commit", "-m", "cambio del operador"]).unwrap();
    let cabeza = head_sha(&e.repo).unwrap();

    let err = integrar(&e, &id, "a").unwrap_err();
    assert!(err.contains("CONFLICTO_INTEGRACION"), "{err}");
    assert!(err.contains("conflicto en src/a.rs"), "{err}");
    assert_eq!(head_sha(&e.repo).unwrap(), cabeza, "el merge fallido se aborta");
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());
    let a = e.tarea_de(&id, "a");
    assert_eq!(a.estado, EstadoTarea::Verificada);
    assert!(a.rama_fase.is_some() && a.motivo.contains("CONFLICTO_INTEGRACION"));
    // La otra fase no depende de la primera y se integra sin problema sobre la base nueva.
    integrar(&e, &id, "b").unwrap();
    assert!(e.repo.join("src/b.rs").exists());
}

#[test]
fn dos_integraciones_simultaneas_se_serializan() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])]);
    ejecutar(&e, &id, 4);
    let (r1, r2) = std::thread::scope(|s| {
        let h1 = s.spawn(|| integrar_fase(&mut e.store(), &e.data, &id, "a"));
        let h2 = s.spawn(|| integrar_fase(&mut e.store(), &e.data, &id, "b"));
        (h1.join().unwrap(), h2.join().unwrap())
    });
    r1.unwrap();
    r2.unwrap();
    assert!(e.repo.join("src/a.rs").exists() && e.repo.join("src/b.rs").exists());
    let fusiones = git_seguro(&e.repo, &["rev-list", "--merges", "--count", "HEAD"]).unwrap();
    assert_eq!(fusiones, "2", "cada fase entra con su propia fusión, una tras otra");
    assert!(archivos_modificados(&e.repo).unwrap().is_empty());
}

#[test]
fn no_se_integra_con_cambios_en_staging() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])]);
    ejecutar(&e, &id, 4);
    std::fs::write(e.repo.join("LEEME.md"), "edición en staging\n").unwrap();
    git_seguro(&e.repo, &["add", "--", "LEEME.md"]).unwrap();
    std::fs::write(e.repo.join("LEEME.md"), "base\n").unwrap();
    let error = integrar(&e, &id, "a").unwrap_err();
    assert!(error.contains("archivos con seguimiento (LEEME.md)"), "{error}");
    assert_eq!(git_seguro(&e.repo, &["show", ":LEEME.md"]).unwrap(), "edición en staging");
    assert_eq!(head_sha(&e.repo).unwrap(), e.base);
    assert!(e.tarea_de(&id, "a").rama_fase.is_some());
}

#[test]
fn se_informa_el_choque_detectado_por_git_en_un_disco_sin_distincion_de_mayusculas() {
    let e = Entorno::nuevo();
    if !e.repo.join("leeme.md").exists() { return; }
    let id = e.objetivo(2, vec![e.tarea("a", "Aplicacion.py", &[]), e.tarea("b", "otra.py", &[])]);
    ejecutar(&e, &id, 4);
    let suelto = e.repo.join("aplicacion.py");
    std::fs::write(&suelto, "contenido local").unwrap();
    let error = integrar(&e, &id, "a").unwrap_err();
    assert!(error.contains("archivos sin seguimiento (Aplicacion.py)"), "{error}");
    assert_eq!(std::fs::read_to_string(suelto).unwrap(), "contenido local");
    assert_eq!(head_sha(&e.repo).unwrap(), e.base);
}

#[test]
fn integrar_conserva_la_base_del_checkpoint_de_la_fase_fallida() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("ok", "src/ok.rs", &[]), e.tarea("mal", "src/mal.rs", &[])]);
    let ejecutor = EjecutorFases::con_pausa(50);
    ejecutor.fallar.lock().unwrap().insert("mal".into());
    paso_objetivo(&mut e.store(), ejecutor.as_ref(), &e.data, &MisionesActivas::nueva(2), &id).unwrap();
    integrar(&e, &id, "ok").unwrap();
    let nueva_base = head_sha(&e.repo).unwrap();
    let mal = e.tarea_de(&id, "mal");
    assert!(mal.intentos > 0);
    assert_ne!(mal.estado, EstadoTarea::Verificada);
    assert_ne!(nueva_base, e.base);
    assert_eq!(mal.entrada.variantes[0].manifiesto["project"]["base_commit"], e.base);
    assert_eq!(mal.checkpoint.unwrap().base_commit, e.base);
}

#[test]
fn integrar_mientras_otra_fase_espera_conserva_la_base_de_su_checkpoint() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("ok", "src/ok.rs", &[]), e.tarea("mal", "src/mal.rs", &[])]);
    let ejecutor = Arc::new(EjecutorFases { cita: 2, ..Default::default() });
    ejecutor.esperar_liberacion.lock().unwrap().insert("mal".into());
    ejecutor.fallar.lock().unwrap().insert("mal".into());
    let misiones = MisionesActivas::nueva(2);
    std::thread::scope(|s| {
        let hilo = s.spawn(|| paso_objetivo(&mut e.store(), ejecutor.as_ref(), &e.data, &misiones, &id).unwrap());
        let limite = Instant::now() + Duration::from_secs(10);
        while e.tarea_de(&id, "ok").estado != EstadoTarea::Verificada {
            assert!(Instant::now() < limite, "la fase exitosa debe terminar mientras la otra espera");
            std::thread::sleep(Duration::from_millis(10));
        }
        integrar(&e, &id, "ok").unwrap();
        let nueva_base = head_sha(&e.repo).unwrap();
        ejecutor.liberar.store(true, Ordering::SeqCst);
        assert!(hilo.join().unwrap());
        let mal = e.tarea_de(&id, "mal");
        assert_ne!(mal.estado, EstadoTarea::Verificada);
        assert_ne!(nueva_base, e.base);
        assert_eq!(mal.entrada.variantes[0].manifiesto["project"]["base_commit"], e.base);
        assert_eq!(mal.checkpoint.unwrap().base_commit, e.base);
    });
}

#[cfg(unix)]
#[test]
fn integrar_no_retiene_el_candado_del_almacen_durante_la_fusion() {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    // El PATH instrumentado vive solo en el subproceso, sin afectar las pruebas paralelas.
    if let Some(data) = std::env::var_os("QUIMERA_PRUEBA_FUSION_DATA") {
        let ejecutor: Arc<dyn EjecutorMision> = EjecutorFases::con_pausa(0);
        comando(std::path::Path::new(&data), ejecutor, "confirmar_integracion",
            json!({"id": std::env::var("QUIMERA_PRUEBA_FUSION_ID").unwrap(), "tarea": "a"})).unwrap();
        return;
    }

    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("b", "src/b.rs", &[])]);
    ejecutar(&e, &id, 4);
    let path = std::env::var_os("PATH").unwrap();
    let git = std::env::split_paths(&path).map(|p| p.join("git"))
        .find(|p| p.is_file()).unwrap().canonicalize().unwrap();
    let bin = e.data.join("bin-prueba");
    std::fs::create_dir_all(&bin).unwrap();
    let marca = e.data.join("candado-durante-fusion");
    let citar = |p: &std::path::Path| format!("'{}'", p.to_str().unwrap().replace('\'', "'\\''"));
    // Git seguro desactiva los hooks: observamos la llamada real sin cambiar sus argumentos.
    let observador = bin.join("git");
    std::fs::write(&observador, format!(
        "#!/bin/sh\nfor arg do\n  if [ \"$arg\" = merge ]; then\n    if [ -e {} ]; then echo tomado; else echo libre; fi > {}\n    break\n  fi\ndone\nexec {} \"$@\"\n",
        citar(&e.data.join("objetivos.worker.lock")), citar(&marca), citar(&git))).unwrap();
    std::fs::set_permissions(&observador, std::fs::Permissions::from_mode(0o755)).unwrap();

    // Conservamos además una trampa para comprobar que los hooks siguen desactivados.
    let marca_hook = e.data.join("hook-ejecutado");
    let hook = e.repo.join(".git/hooks/pre-merge-commit");
    std::fs::create_dir_all(hook.parent().unwrap()).unwrap();
    std::fs::write(&hook, format!("#!/bin/sh\necho ejecutado > {}\n", citar(&marca_hook))).unwrap();
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path_hijo = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(&path))).unwrap();
    let salida = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "integracion::integrar_no_retiene_el_candado_del_almacen_durante_la_fusion", "--nocapture"])
        .env("PATH", path_hijo)
        .env("QUIMERA_PRUEBA_FUSION_DATA", &e.data)
        .env("QUIMERA_PRUEBA_FUSION_ID", &id)
        .output().unwrap();
    assert!(salida.status.success(), "{}\n{}", String::from_utf8_lossy(&salida.stdout), String::from_utf8_lossy(&salida.stderr));
    assert_eq!(std::fs::read_to_string(&marca).unwrap().trim(), "libre");
    assert!(!marca_hook.exists(), "la integración no debe ejecutar hooks del repositorio");
    assert_eq!(std::fs::read_to_string(e.repo.join("src/a.rs")).unwrap(), "contenido de a\n");
    assert!(e.tarea_de(&id, "a").integrada_en.is_some());
}

#[test]
fn una_fase_en_conflicto_se_reejecuta_sobre_la_base_nueva_y_se_integra() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("dep", "src/dep.rs", &["a"])]);
    ejecutar(&e, &id, 4);
    let reejecutar = |datos: serde_json::Value| {
        let ejecutor: Arc<dyn EjecutorMision> = EjecutorFases::con_pausa(0);
        comando(&e.data, ejecutor, "reejecutar_fase", datos)
    };
    let pedido = json!({"id": id, "tarea": "a", "confirmado": true});
    assert!(reejecutar(pedido.clone()).is_err(), "sin conflicto no hay nada que reejecutar");

    std::fs::create_dir_all(e.repo.join("src")).unwrap();
    std::fs::write(e.repo.join("src/a.rs"), "otro contenido\n").unwrap();
    git_seguro(&e.repo, &["add", "-A"]).unwrap();
    git_seguro(&e.repo, &["commit", "-m", "cambio del operador"]).unwrap();
    let cabeza = head_sha(&e.repo).unwrap();
    integrar(&e, &id, "a").unwrap_err();
    let rama_vieja = e.tarea_de(&id, "a").rama_fase.unwrap();

    assert!(reejecutar(json!({"id": id, "tarea": "a"})).unwrap_err().contains("confirmado"));
    assert!(e.rama_existe(&rama_vieja));
    e.store().cambiar(&id, "pausa_por_limite", &mut |o| {
        o.pausado = true;
        o.fases_verificadas_corrida = 1;
        o.politica.max_fases_por_corrida = Some(1);
        Ok(())
    }).unwrap();
    reejecutar(pedido).unwrap();
    let reanudado = e.store().obtener(&id).unwrap();
    assert!(!reanudado.pausado);
    assert_eq!(reanudado.fases_verificadas_corrida, 0);
    assert!(!e.rama_existe(&rama_vieja));
    let a = e.tarea_de(&id, "a");
    assert_eq!(a.estado, EstadoTarea::Pendiente);
    assert_eq!(a.entrada.variantes[0].manifiesto["project"]["base_commit"], cabeza.as_str());

    ejecutar(&e, &id, 4);
    assert_eq!(e.tarea_de(&id, "a").estado, EstadoTarea::Verificada);
    integrar(&e, &id, "a").unwrap();
    assert_eq!(std::fs::read_to_string(e.repo.join("src/a.rs")).unwrap(), "contenido de a\n");
    assert_eq!(e.tarea_de(&id, "dep").estado, EstadoTarea::EsperandoAprobacion);
    assert!(e.tarea_de(&id, "dep").base_integrada.is_some());
}

#[test]
fn integrar_respeta_proyectos_estados_y_bases_con_dependencias_seriales() {
    let e = Entorno::nuevo();
    let id = e.objetivo(2, vec![e.tarea("a", "src/a.rs", &[]), e.tarea("dep", "src/dep.rs", &["a"])]);
    ejecutar(&e, &id, 4);
    e.store().cambiar(&id, "preparar_regresion", &mut |o| {
        let mut plantilla = o.tareas[1].clone();
        plantilla.entrada.depende_de = vec!["serial".into()];
        plantilla.estado = EstadoTarea::Pendiente;
        let mut serial = plantilla.clone();
        serial.entrada.id = "serial".into();
        serial.estado = EstadoTarea::Verificada;
        serial.entrada.depende_de.clear();
        o.tareas.push(serial);
        for (nombre, estado) in [("pendiente", EstadoTarea::Pendiente), ("fallida", EstadoTarea::Fallida), ("aprobacion", EstadoTarea::EsperandoAprobacion)] {
            let mut t = plantilla.clone();
            t.entrada.id = nombre.into();
            t.estado = estado;
            t.base_integrada = Some(e.base.clone());
            o.tareas.push(t);
        }
        let mut serial_pendiente = plantilla.clone();
        serial_pendiente.entrada.id = "serial_pendiente".into();
        o.tareas.push(serial_pendiente);
        for nombre in ["otro_repo", "otro_id"] {
            let mut t = plantilla.clone();
            t.entrada.id = nombre.into();
            t.entrada.variantes[0].manifiesto["project"][if nombre == "otro_repo" { "repo" } else { "id" }] = json!("otro");
            o.tareas.push(t);
        }
        Ok(())
    }).unwrap();
    integrar(&e, &id, "a").unwrap();
    let base = head_sha(&e.repo).unwrap();
    for (nombre, estado) in [("pendiente", EstadoTarea::Pendiente), ("fallida", EstadoTarea::Fallida), ("aprobacion", EstadoTarea::EsperandoAprobacion)] {
        let t = e.tarea_de(&id, nombre);
        assert_eq!(t.estado, estado);
        assert_eq!(t.base_integrada.as_deref(), Some(base.as_str()));
        assert_eq!(t.entrada.variantes[0].manifiesto["project"]["base_commit"], base);
    }
    assert_eq!(e.tarea_de(&id, "serial_pendiente").base_integrada.as_deref(), Some(base.as_str()));
    for nombre in ["otro_repo", "otro_id"] {
        let t = e.tarea_de(&id, nombre);
        assert_eq!(t.entrada.variantes[0].manifiesto["project"]["base_commit"], e.base);
        assert!(t.base_integrada.is_none());
    }
}
