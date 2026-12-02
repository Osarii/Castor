use serde::{Deserialize, Serialize};
use std::{fs, io::{BufRead, BufReader, Write}, path::Path};

const LIMITE: usize = 4096;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasoActividad {
    pub id: String,
    pub tipo: String,
    pub titulo: String,
    pub subtitulo: Option<String>,
    pub ruta: Option<String>,
    pub duracion_ms: Option<u64>,
    pub fallo: bool,
    pub en_curso: bool,
    pub cuerpo_tipo: Option<String>,
    pub cuerpo: Option<String>,
    pub comando: Option<String>,
    pub codigo_salida: Option<i32>,
    #[serde(default)]
    pub rol: Option<String>,
    #[serde(default)]
    pub agente: Option<String>,
    #[serde(default)]
    pub ts: Option<u64>,
    #[serde(default)]
    pub truncado: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActividadCorrida {
    pub pasos: Vec<PasoActividad>,
    pub total: usize,
    #[serde(default)]
    pub alcance: AlcanceActividad,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AlcanceActividad {
    #[serde(default)]
    pub definido: bool,
    #[serde(default)]
    pub fuera: Vec<String>,
}

pub fn agregar_eventos(data: &Path, mision: &str, eventos: &[PasoActividad]) -> Result<(), String> {
    static ESCRITURA: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ESCRITURA.lock().map_err(|e| e.to_string())?;
    if eventos.is_empty() { return Ok(()); }
    let dir = data.join("objetivos-actividad");
    crate::datos_locales::crear_directorio(&dir).map_err(|e| format!("No se pudo crear el registro de actividad: {e}"))?;
    let ruta = dir.join(format!("{}.jsonl", nombre_seguro(mision)?));
    let mut archivo = crate::datos_locales::opciones_archivo().create(true).append(true).open(ruta)
        .map_err(|e| format!("No se pudo abrir el registro de actividad: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        archivo.set_permissions(fs::Permissions::from_mode(0o600)).map_err(|e| e.to_string())?;
    }
    for evento in eventos {
        // Redactar antes de truncar: un corte no debe dejar media clave.
        let mut seguro = serde_json::to_value(evento).map_err(|e| e.to_string())?;
        crate::secretos::redactar_json(&mut seguro);
        let mut evento: PasoActividad = serde_json::from_value(seguro).map_err(|e| e.to_string())?;
        evento.ts.get_or_insert_with(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64);
        if evento.cuerpo_tipo.as_deref() != Some("diff") {
            if let Some(cuerpo) = &mut evento.cuerpo { *cuerpo = truncar(cuerpo); }
        }
        serde_json::to_writer(&mut archivo, &evento).map_err(|e| e.to_string())?;
        archivo.write_all(b"\n").map_err(|e| e.to_string())?;
        archivo.flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn leer(data: &Path, mision: &str, desde: usize) -> Result<ActividadCorrida, String> {
    leer_con_alcance(data, mision, desde, &[])
}

pub fn leer_con_alcance(data: &Path, mision: &str, desde: usize, patrones: &[String]) -> Result<ActividadCorrida, String> {
    let ruta = data.join("objetivos-actividad").join(format!("{}.jsonl", nombre_seguro(mision)?));
    let archivo = match fs::File::open(ruta) { Ok(f) => f, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ActividadCorrida { pasos: vec![], total: 0, alcance: AlcanceActividad::default() }), Err(e) => return Err(format!("No se pudo leer actividad: {e}")) };
    let mut lector = BufReader::new(archivo);
    let mut linea = String::new();
    let mut pasos = Vec::new();
    let mut total = 0;
    let mut alcance = AlcanceActividad { definido: !patrones.is_empty(), fuera: vec![] };
    let mut ultimos = std::collections::HashMap::new();
    loop {
        linea.clear();
        if lector.read_line(&mut linea).map_err(|e| format!("No se pudo leer actividad: {e}"))? == 0 { break; }
        let Ok(paso) = serde_json::from_str::<PasoActividad>(&linea) else { continue };
        if alcance.definido && paso.tipo == "archivo" {
            if let Some(ruta) = &paso.ruta { ultimos.insert(ruta.clone(), paso.cuerpo.as_deref().is_some_and(|c| !c.is_empty())); }
        }
        if total >= desde { pasos.push(paso); }
        total += 1;
    }
    if alcance.definido {
        alcance.fuera = ultimos.into_iter().filter_map(|(ruta, con_cuerpo)| {
            (con_cuerpo && !crate::scope_audit::ruta_autorizada(&ruta, patrones)).then_some(ruta)
        }).collect();
        alcance.fuera.sort();
    }
    Ok(ActividadCorrida { pasos, total, alcance })
}

fn truncar(s: &str) -> String { let mut fin = s.len().min(LIMITE); while !s.is_char_boundary(fin) { fin -= 1; } s[..fin].to_owned() }
fn nombre_seguro(s: &str) -> Result<&str, String> { if !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') { Ok(s) } else { Err("Identificador de misión inválido".into()) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jsonl_se_escribe_y_se_lee_desde_indice_y_trunca() {
        let dir = std::env::temp_dir().join(format!("actividad-{}", uuid::Uuid::new_v4()));
        let paso = |id: &str, cuerpo: &str| PasoActividad { id:id.into(), tipo:"texto".into(), titulo:"Texto".into(), subtitulo:None, ruta:None, duracion_ms:None, fallo:false, en_curso:false, cuerpo_tipo:Some("texto".into()), cuerpo:Some(cuerpo.into()), comando:None, codigo_salida:None, rol:None, agente:None, ts:None, truncado:false };
        agregar_eventos(&dir, "m1", &[paso("1", "uno"), paso("2", &"x".repeat(5000))]).unwrap();
        let r = leer(&dir, "m1", 1).unwrap();
        assert_eq!(r.total, 2); assert_eq!(r.pasos[0].id, "2"); assert_eq!(r.pasos[0].cuerpo.as_ref().unwrap().len(), LIMITE); assert!(!r.alcance.definido);
        assert!(r.pasos[0].ts.is_some());
        let ruta = dir.join("objetivos-actividad/m1.jsonl");
        fs::OpenOptions::new().append(true).open(&ruta).unwrap().write_all(b"\nbasura\n{\"id\":").unwrap();
        let r = leer(&dir, "m1", 2).unwrap();
        assert_eq!(r.total, 2);
        assert!(r.pasos.is_empty());
        assert!(leer(&dir, "m1", usize::MAX).unwrap().pasos.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn jsonl_antiguo_se_deserializa_y_ts_existente_se_respeta() {
        let viejo = r#"{"id":"old","tipo":"texto","titulo":"Texto","subtitulo":null,"ruta":null,"duracion_ms":null,"fallo":false,"en_curso":false,"cuerpo_tipo":null,"cuerpo":null,"comando":null,"codigo_salida":null}"#;
        let p: PasoActividad = serde_json::from_str(viejo).unwrap();
        assert_eq!(p.rol, None); assert!(!p.truncado); assert_eq!(p.ts, None);
        let dir = std::env::temp_dir().join(format!("actividad-{}", uuid::Uuid::new_v4()));
        let mut p = p; p.ts = Some(1234);
        agregar_eventos(&dir, "m1", &[p]).unwrap();
        assert_eq!(leer(&dir, "m1", 0).unwrap().pasos[0].ts, Some(1234));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn alcance_usa_todo_el_jsonl_estado_final_y_patrones() {
        let dir = std::env::temp_dir().join(format!("actividad-{}", uuid::Uuid::new_v4()));
        let archivo = |id: &str, ruta: &str, cuerpo: &str| PasoActividad { id:id.into(), tipo:"archivo".into(), titulo:"Archivo".into(), subtitulo:None, ruta:Some(ruta.into()), duracion_ms:None, fallo:false, en_curso:false, cuerpo_tipo:Some("diff".into()), cuerpo:Some(cuerpo.into()), comando:None, codigo_salida:None, rol:None, agente:None, ts:None, truncado:false };
        agregar_eventos(&dir, "m1", &[archivo("1", "src/permitido.rs", "diff"), archivo("2", "src/fuera.rs", "diff"), archivo("3", "src/revertido.rs", "diff"), archivo("4", "src/revertido.rs", "")]).unwrap();
        let patrones = vec!["src/**".into()];
        let r = leer_con_alcance(&dir, "m1", 3, &patrones).unwrap();
        assert_eq!(r.pasos.len(), 1);
        assert!(r.alcance.definido);
        assert!(r.alcance.fuera.is_empty());
        let patrones = vec!["src/permitido.rs".into()];
        let r = leer_con_alcance(&dir, "m1", 0, &patrones).unwrap();
        assert_eq!(r.alcance.fuera, vec!["src/fuera.rs"]);
        let r = leer_con_alcance(&dir, "m1", 0, &[]).unwrap();
        assert!(!r.alcance.definido);
        assert!(r.alcance.fuera.is_empty());
        let _ = fs::remove_dir_all(dir);
    }
}
