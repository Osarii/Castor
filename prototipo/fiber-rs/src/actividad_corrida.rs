use serde::{Deserialize, Serialize};
use std::{fs::{self, OpenOptions}, io::Write, path::Path};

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
pub struct ActividadCorrida { pub pasos: Vec<PasoActividad>, pub total: usize }

pub fn agregar_eventos(data: &Path, mision: &str, eventos: &[PasoActividad]) -> Result<(), String> {
    static ESCRITURA: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ESCRITURA.lock().map_err(|e| e.to_string())?;
    if eventos.is_empty() { return Ok(()); }
    let dir = data.join("objetivos-actividad");
    fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear el registro de actividad: {e}"))?;
    let ruta = dir.join(format!("{}.jsonl", nombre_seguro(mision)?));
    let mut archivo = OpenOptions::new().create(true).append(true).open(ruta)
        .map_err(|e| format!("No se pudo abrir el registro de actividad: {e}"))?;
    for evento in eventos {
        let mut evento = evento.clone();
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
    let ruta = data.join("objetivos-actividad").join(format!("{}.jsonl", nombre_seguro(mision)?));
    let contenido = match fs::read_to_string(ruta) { Ok(s) => s, Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(ActividadCorrida { pasos: vec![], total: 0 }), Err(e) => return Err(format!("No se pudo leer actividad: {e}")) };
    let pasos = contenido.lines().filter_map(|l| serde_json::from_str::<PasoActividad>(l).ok()).collect::<Vec<_>>();
    let total = pasos.len();
    Ok(ActividadCorrida { pasos: pasos.into_iter().skip(desde).collect(), total })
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
        assert_eq!(r.total, 2); assert_eq!(r.pasos[0].id, "2"); assert_eq!(r.pasos[0].cuerpo.as_ref().unwrap().len(), LIMITE);
        assert!(r.pasos[0].ts.is_some());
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
}
