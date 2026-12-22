use super::*;

/// Mide sobre una copia real: QUIMERA_DATOS=/copia cargo test escritura_real -- --ignored --nocapture
/// La carpeta debe tener copias de `objetivos.json` y `objetivos_eventos.json`; se trabaja en otra copia.
#[test]
#[ignore]
fn escritura_real() {
    let origen = PathBuf::from(std::env::var("QUIMERA_DATOS").unwrap());
    let dir = std::env::temp_dir().join(format!("fiber-escritura-real-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    for nombre in ["objetivos.json", "objetivos_eventos.json"] { fs::copy(origen.join(nombre), dir.join(nombre)).unwrap(); }
    let mut store = StorePorOperacion::nuevo(dir.clone());
    let id = store.listar().unwrap()[0].id.clone();
    let vueltas = std::env::var("VUELTAS").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    let mut tiempos = Vec::new();
    for _ in 0..vueltas {
        let inicio = std::time::Instant::now();
        store.cambiar(&id, "medicion", &mut |_| Ok(())).unwrap();
        tiempos.push(inicio.elapsed());
    }
    let mut resto = tiempos[1..].to_vec();
    resto.sort();
    println!("primera {:?} · mediana del resto {:?} · peor {:?}", tiempos[0], resto[resto.len() / 2], resto[resto.len() - 1]);
    let bytes = fs::read(dir.join("objetivos_eventos.json")).unwrap();
    let registros: Vec<RegistroEvento> = serde_json::from_slice(&bytes).unwrap();
    assert!(registros.windows(2).all(|par| par[1].secuencia == par[0].secuencia + 1));
    let original = fs::read(origen.join("objetivos_eventos.json")).unwrap();
    assert!(bytes.starts_with(original.trim_ascii_end().strip_suffix(b"]").unwrap().trim_ascii_end()));
    println!("{} eventos · {} bytes", registros.len(), bytes.len());
    fs::remove_dir_all(dir).unwrap();
}

fn carpeta() -> PathBuf {
    std::env::temp_dir().join(format!("fiber-escritura-{}", Uuid::new_v4()))
}

fn registros(ruta: &Path) -> Vec<RegistroEvento> {
    serde_json::from_slice(&fs::read(ruta).unwrap()).unwrap()
}

fn secuencias(ruta: &Path) -> Vec<u64> {
    registros(ruta).iter().map(|e| e.secuencia).collect()
}

fn objetivo(id: &str) -> Objetivo {
    NuevoObjetivo {
        cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
        solicitud_id: id.into(), titulo: "Corte".into(),
        politica: crate::objetivos::Politica::default(), tareas: vec![],
    }.construir()
}

#[test]
fn historiales_existentes_se_continuan_sin_tocar_sus_bytes() {
    let previos = json!([
        {"secuencia": 4, "objetivo_id": "uno", "fecha": "2026-12-01T10:00:00Z", "tipo": "creado", "documento": {"texto": "ámbito ]} \n"}},
        {"secuencia": 5, "objetivo_id": "otro", "fecha": "2026-12-01T10:00:01Z", "tipo": "eliminado", "documento": null},
    ]);
    let pretty = serde_json::to_string_pretty(&previos).unwrap();
    for (previo, esperadas) in [
        (pretty.clone(), vec![4, 5, 6, 7]),
        (previos.to_string(), vec![4, 5, 6, 7]),
        (format!("\n {pretty}\n\n"), vec![4, 5, 6, 7]),
        ("[]".into(), vec![1, 2]),
        ("[ \n ]\n".into(), vec![1, 2]),
    ] {
        let dir = carpeta();
        fs::create_dir_all(&dir).unwrap();
        let ruta = dir.join("objetivos_eventos.json");
        fs::write(&ruta, &previo).unwrap();
        let antes = JsonObjetivosStore::historial_solo_lectura(&dir, "uno").unwrap().as_array().unwrap().len();
        let store = JsonObjetivosStore::abrir(&dir).unwrap();
        store.registrar_evento("uno", "nuevo", json!({"texto": "a"})).unwrap();
        store.registrar_evento("uno", "nuevo", json!({"texto": "b"})).unwrap();
        assert_eq!(secuencias(&ruta), esperadas);
        let conservado = previo.trim_end().trim_end_matches(']').trim_end();
        assert!(fs::read_to_string(&ruta).unwrap().starts_with(conservado));
        // Los dos lectores ven lo mismo, también el incremental que ya tenía un cursor.
        assert_eq!(store.eventos("uno").unwrap().as_array().unwrap().len(), antes + 2);
        assert_eq!(JsonObjetivosStore::historial_solo_lectura(&dir, "uno").unwrap().as_array().unwrap().len(), antes + 2);
        drop(store);
        fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn un_temporal_cortado_a_la_mitad_no_afecta_al_historial_ni_a_la_secuencia() {
    let dir = carpeta();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.registrar_evento("uno", "primero", json!({"texto": "a"})).unwrap();
    let publicado = fs::read(&store.ruta_eventos).unwrap();
    // El corte ocurre con el evento a medio escribir y sin publicar.
    let tmp = store.preparar_evento("uno", "cortado", json!({"texto": "x".repeat(4000)})).unwrap();
    let largo = fs::metadata(&tmp).unwrap().len();
    fs::OpenOptions::new().write(true).open(&tmp).unwrap().set_len(largo - 2000).unwrap();
    assert_eq!(fs::read(&store.ruta_eventos).unwrap(), publicado);
    let ruta = store.ruta_eventos.clone();
    // Sigue igual en el mismo proceso y después de reiniciar, sin memoria de lo comprobado.
    store.registrar_evento("uno", "segundo", Value::Null).unwrap();
    assert_eq!(secuencias(&ruta), [1, 2]);
    drop(store);
    eventos::olvidar(&ruta);
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.registrar_evento("uno", "tercero", Value::Null).unwrap();
    assert_eq!(registros(&ruta).iter().map(|e| e.tipo.as_str()).collect::<Vec<_>>(), ["primero", "segundo", "tercero"]);
    assert_eq!(secuencias(&ruta), [1, 2, 3]);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupcion_en_medio_se_detecta_aunque_el_final_este_sano() {
    let dir = carpeta();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    for _ in 0..3 { store.registrar_evento("uno", "prueba", json!({"texto": "sano"})).unwrap(); }
    // Mismo largo y mismo final: solo cambia un byte de un evento viejo, con el archivo ya comprobado.
    let corrupto = fs::read_to_string(&store.ruta_eventos).unwrap().replacen("\"tipo\":", "\"tipo\"#", 1);
    fs::write(&store.ruta_eventos, &corrupto).unwrap();
    for _ in 0..2 {
        assert!(store.registrar_evento("uno", "prueba", Value::Null).unwrap_err().contains("STORE_EVENTS_CORRUPTED"));
    }
    assert_eq!(fs::read_to_string(&store.ruta_eventos).unwrap(), corrupto);
    assert!(!fs::read_dir(&dir).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".tmp.")));
    drop(store);
    assert!(JsonObjetivosStore::abrir(&dir).err().unwrap().contains("STORE_EVENTS_CORRUPTED"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lo_agregado_por_otro_proceso_se_cuenta_en_la_secuencia() {
    let dir = carpeta();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.registrar_evento("uno", "propio", Value::Null).unwrap();
    let mut todos = registros(&store.ruta_eventos);
    todos.push(RegistroEvento { secuencia: 2, tipo: "ajeno".into(), ..todos[0].clone() });
    JsonObjetivosStore::guardar_json(&store.ruta_eventos, &todos).unwrap();
    store.registrar_evento("uno", "propio", Value::Null).unwrap();
    assert_eq!(secuencias(&store.ruta_eventos), [1, 2, 3]);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn el_historial_queda_privado_aunque_el_original_no_lo_fuera() {
    use std::os::unix::fs::PermissionsExt;
    let dir = carpeta();
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.registrar_evento("uno", "a", Value::Null).unwrap();
    fs::set_permissions(&store.ruta_eventos, fs::Permissions::from_mode(0o644)).unwrap();
    store.registrar_evento("uno", "b", Value::Null).unwrap();
    assert_eq!(fs::metadata(&store.ruta_eventos).unwrap().permissions().mode() & 0o777, 0o600);
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

/// Proceso hijo de la prueba siguiente: guarda cambios sin parar hasta que lo matan.
#[test]
#[ignore]
fn escritor_hasta_el_corte() {
    let Ok(dir) = std::env::var("QUIMERA_CORTE") else { return };
    let mut store = StorePorOperacion::nuevo(dir.into());
    let relleno = "x".repeat(200_000);
    loop { store.cambiar_con_detalle("corte", "avance", json!({"relleno": relleno}), &mut |_| Ok(())).unwrap(); }
}

#[test]
fn matar_el_proceso_mientras_guarda_no_pierde_ni_dana_eventos() {
    let dir = carpeta();
    let ruta = dir.join("objetivos_eventos.json");
    let mut store = StorePorOperacion::nuevo(dir.clone());
    store.crear(&objetivo("corte")).unwrap();
    let mut anterior = fs::read(&ruta).unwrap();
    for vuelta in 0..6u64 {
        let mut hijo = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "objetivos_store::escritura_tests::escritor_hasta_el_corte", "--ignored"])
            .env("QUIMERA_CORTE", &dir)
            .stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null())
            .spawn().unwrap();
        let limite = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while fs::metadata(&ruta).unwrap().len() <= anterior.len() as u64 {
            assert!(std::time::Instant::now() < limite, "el proceso hijo no guardó nada");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        std::thread::sleep(std::time::Duration::from_millis(7 * vuelta + 1));
        hijo.kill().unwrap();
        hijo.wait().unwrap();
        // Todo lo publicado antes del corte sigue idéntico y lo nuevo continúa la secuencia.
        let actual = fs::read(&ruta).unwrap();
        let sin_cierre = anterior.strip_suffix(b"\n]").unwrap();
        assert!(actual.starts_with(sin_cierre));
        // Defecto aparte del candado: si muere entre crearlo y anotar su PID, queda vacío y nadie lo recupera.
        let candado = dir.join("objetivos.worker.lock");
        if fs::read(&candado).is_ok_and(|pid| pid.is_empty()) { fs::remove_file(&candado).unwrap(); }
        store.cambiar("corte", "tras_el_corte", &mut |_| Ok(())).unwrap();
        let vistas = secuencias(&ruta);
        assert_eq!(vistas, (1..=vistas.len() as u64).collect::<Vec<_>>());
        anterior = fs::read(&ruta).unwrap();
    }
    assert_eq!(store.obtener("corte").unwrap().titulo, "Corte");
    fs::remove_dir_all(dir).unwrap();
}
