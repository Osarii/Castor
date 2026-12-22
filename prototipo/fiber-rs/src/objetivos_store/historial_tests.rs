use super::*;
use std::fs;

fn documento(estado: &str) -> Value {
    json!({"id": "uno", "cancelado": false, "avisos": ["largo"], "tareas": [{
        "entrada": {"id": "fase-1", "variantes": [{"manifiesto": {"plan": "x".repeat(500)}}]},
        "estado": estado, "motivo": "ámbito", "mision": "m1", "intentos": 1
    }]})
}

fn evento(secuencia: u64, id: &str, estado: &str) -> Value {
    json!({"secuencia": secuencia, "objetivo_id": id, "fecha": "2026-12-22T10:00:00Z", "tipo": "cambio", "documento": documento(estado)})
}

fn escribir(ruta: &Path, eventos: &[Value]) {
    let nuevo = ruta.with_extension("nuevo");
    fs::write(&nuevo, serde_json::to_vec_pretty(eventos).unwrap()).unwrap();
    fs::rename(nuevo, ruta).unwrap();
}

fn carpeta() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("fiber-historial-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn conserva_estados_y_fechas_sin_los_planes_y_lee_solo_lo_agregado() {
    let dir = carpeta();
    let ruta = dir.join("objetivos_eventos.json");
    assert_eq!(leer(&ruta, "uno").unwrap(), json!([]));
    let mut eventos = vec![evento(1, "uno", "en_curso"), evento(2, "otro", "pendiente"), evento(3, "uno", "en_curso")];
    escribir(&ruta, &eventos);
    let inicial = leer(&ruta, "uno").unwrap();
    assert_eq!(inicial[0]["documento"]["tareas"][0]["estado"], "en_curso");
    assert_eq!(inicial[0]["documento"]["tareas"][0]["entrada"], json!({"id": "fase-1"}));
    assert_eq!(inicial[0]["documento"]["tareas"][0]["motivo"], "ámbito");
    assert!(inicial[1]["documento"].is_null() && inicial[1]["fecha"].is_string());

    eventos.push(evento(4, "uno", "verificada"));
    escribir(&ruta, &eventos);
    let mapa = HISTORIALES.lock().unwrap().get(&ruta).unwrap().clone();
    mapa.lock().unwrap().por_objetivo.get_mut("uno").unwrap()[0]["tipo"] = "ya_leido".into();
    let crecido = leer(&ruta, "uno").unwrap();
    assert_eq!(crecido.as_array().unwrap().len(), 3);
    assert_eq!(crecido[0]["tipo"], "ya_leido");
    assert_eq!(crecido[2]["documento"]["tareas"][0]["estado"], "verificada");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn una_sustitucion_se_relee_completa_y_la_corrupcion_no_se_oculta() {
    let dir = carpeta();
    let ruta = dir.join("objetivos_eventos.json");
    escribir(&ruta, &[evento(1, "uno", "en_curso")]);
    leer(&ruta, "uno").unwrap();
    escribir(&ruta, &[evento(7, "uno", "verificada"), evento(8, "uno", "fallida")]);
    assert_eq!(leer(&ruta, "uno").unwrap()[0]["secuencia"], 7);
    let bueno = fs::read_to_string(&ruta).unwrap();
    for corrupto in [format!("{bueno} basura"), bueno.trim_end_matches(']').to_owned(), "null".into()] {
        fs::write(&ruta, corrupto).unwrap();
        assert!(leer(&ruta, "uno").unwrap_err().contains("STORE_EVENTS_CORRUPTED"));
    }
    fs::write(&ruta, bueno).unwrap();
    assert_eq!(leer(&ruta, "uno").unwrap().as_array().unwrap().len(), 2);
    fs::remove_dir_all(dir).unwrap();
}

/// Mide con una copia real: QUIMERA_EVENTOS=/ruta cargo test historial_real -- --ignored --nocapture
#[test]
#[ignore]
fn historial_real() {
    let ruta = PathBuf::from(std::env::var("QUIMERA_EVENTOS").unwrap());
    let ids: std::collections::BTreeSet<String> = serde_json::from_slice::<Vec<Value>>(&fs::read(&ruta).unwrap()).unwrap()
        .iter().map(|e| e["objetivo_id"].as_str().unwrap().to_owned()).collect();
    for id in ids {
        let inicio = std::time::Instant::now();
        let salida = leer(&ruta, &id).unwrap();
        println!("{:?} · {} KB", inicio.elapsed(), salida.to_string().len() / 1024);
    }
}
