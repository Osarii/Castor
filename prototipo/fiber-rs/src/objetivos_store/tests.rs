use super::*;

#[test]
fn eventos_se_anexan_y_filtran_con_el_mismo_json_pretty() {
    let dir = std::env::temp_dir().join(format!("fiber-eventos-{}", Uuid::new_v4()));
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    for (id, texto) in [("uno", "ámbito"), ("otro", "segundo"), ("uno", "final")] {
        store.registrar_evento(id, "prueba", json!({"texto": texto})).unwrap();
    }
    let bytes = fs::read(&store.ruta_eventos).unwrap();
    let registros: Vec<RegistroEvento> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(bytes, serde_json::to_vec_pretty(&registros).unwrap());
    assert_eq!(registros.iter().map(|e| e.secuencia).collect::<Vec<_>>(), [1, 2, 3]);
    let filtrados = store.eventos("uno").unwrap();
    assert_eq!(filtrados.as_array().unwrap().len(), 2);
    assert_eq!(filtrados[1]["documento"]["texto"], "final");
    assert!(store.eventos("desconocido").unwrap().as_array().unwrap().is_empty());
    drop(store);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn corrupcion_incluso_tras_el_evento_buscado_no_se_oculta_ni_sobrescribe() {
    let dir = std::env::temp_dir().join(format!("fiber-eventos-{}", Uuid::new_v4()));
    let store = JsonObjetivosStore::abrir(&dir).unwrap();
    store.registrar_evento("uno", "prueba", Value::Null).unwrap();
    let bueno = fs::read_to_string(&store.ruta_eventos).unwrap();
    for corrupto in [format!("{bueno} basura"), bueno.replacen("\n]", ", {}\n]", 1), "null".into()] {
        fs::write(&store.ruta_eventos, &corrupto).unwrap();
        assert!(store.eventos("uno").unwrap_err().contains("STORE_EVENTS_CORRUPTED"));
        assert!(store.registrar_evento("uno", "prueba", Value::Null).unwrap_err().contains("STORE_EVENTS_CORRUPTED"));
        assert_eq!(fs::read_to_string(&store.ruta_eventos).unwrap(), corrupto);
        assert!(!fs::read_dir(&dir).unwrap().any(|e| e.unwrap().file_name().to_string_lossy().starts_with(".tmp.")));
    }
    drop(store);
    assert!(JsonObjetivosStore::abrir(&dir).err().unwrap().contains("STORE_EVENTS_CORRUPTED"));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn escritura_fallida_conserva_destino_y_limpia_temporal() {
    let dir = std::env::temp_dir().join(format!("fiber-atomico-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let ruta = dir.join("documento.json");
    fs::write(&ruta, b"original").unwrap();
    let result = JsonObjetivosStore::escribir_atomico_con(&ruta, |writer| {
        writer.write_all(b"parcial").unwrap();
        Err("error de escritura simulado".into())
    });
    assert!(result.is_err());
    assert_eq!(fs::read(&ruta).unwrap(), b"original");
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn lectura_sin_candado_no_crea_lock_y_refleja_cambios() {
    let dir = std::env::temp_dir().join(format!("fiber-lectura-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let lock = dir.join("objetivos.worker.lock");

    // Lectura en directorio vacío: no crea archivo de bloqueo
    assert!(JsonObjetivosStore::listar_solo_lectura(&dir).unwrap().is_empty());
    assert!(!lock.exists());

    // Incluso con un candado exclusivo activo, las lecturas solo lectura funcionan sin bloquear
    let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
    assert!(lock.exists());
    assert!(JsonObjetivosStore::listar_solo_lectura(&dir).unwrap().is_empty());

    let v0 = version_cambios();
    let objetivo = NuevoObjetivo {
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        solicitud_id: "obj-lectura".into(),
        titulo: "Objetivo lectura".into(),
        politica: crate::objetivos::Politica::default(),
        tareas: vec![],
    }.construir();
    store.crear(&objetivo).unwrap();
    assert_ne!(version_cambios(), v0);

    // La caché refleja inmediatamente el nuevo objetivo y las actualizaciones
    let leidos = JsonObjetivosStore::listar_solo_lectura(&dir).unwrap();
    assert_eq!(leidos.len(), 1);
    assert_eq!(leidos[0].titulo, "Objetivo lectura");

    store.cambiar("obj-lectura", "renombrar", &mut |o| {
        o.titulo = "Renombrado".into();
        Ok(())
    }).unwrap();
    assert_eq!(JsonObjetivosStore::obtener_solo_lectura(&dir, "obj-lectura").unwrap().titulo, "Renombrado");

    drop(store);
    fs::remove_dir_all(dir).unwrap();
}
