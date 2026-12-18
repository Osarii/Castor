use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::{fs, io::Write, path::Path};
mod lectura;
mod vivo;
pub(crate) use vivo::leer as paso_vivo;
pub(crate) use vivo::EtapaActividad;
pub use vivo::PasoVivo;

pub(super) const LIMITE: usize = 4096;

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
    #[serde(default)]
    pub huella_sistema: ResumenHuella,
    #[serde(default)]
    pub paso_vivo: Option<PasoVivo>,
    #[serde(default)]
    pub ultimo_evento_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub uso_en_curso: BTreeMap<String, UsoEnCurso>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsoEnCurso {
    pub llamadas: u64,
    pub tokens: crate::provider_usage::UsoProveedor,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenHuella {
    pub escrituras_bloqueadas: usize,
    pub no_disponible: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct AlcanceActividad {
    #[serde(default)]
    pub definido: bool,
    #[serde(default)]
    pub fuera: Vec<String>,
}

pub fn agregar_eventos(data: &Path, mision: &str, eventos: &[PasoActividad]) -> Result<(), String> {
    agregar_eventos_con_uso(data, mision, eventos, None)
}

pub(crate) fn agregar_eventos_con_uso(
    data: &Path, mision: &str, eventos: &[PasoActividad], uso: Option<&crate::provider_usage::UsoProveedor>,
) -> Result<(), String> {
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
        let mut linea = if let Some(uso) = uso {
            let mut valor = serde_json::to_value(&evento).map_err(|e| e.to_string())?;
            valor["uso"] = serde_json::to_value(uso).map_err(|e| e.to_string())?;
            serde_json::to_vec(&valor)
        } else { serde_json::to_vec(&evento) }.map_err(|e| e.to_string())?;
        linea.push(b'\n');
        archivo.write_all(&linea).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn leer(data: &Path, mision: &str, desde: usize) -> Result<ActividadCorrida, String> {
    leer_con_alcance(data, mision, desde, &[])
}

pub fn leer_con_alcance(data: &Path, mision: &str, desde: usize, patrones: &[String]) -> Result<ActividadCorrida, String> {
    leer_modo(data, mision, desde, patrones, false)
}

pub fn leer_resumen(data: &Path, mision: &str) -> Result<ActividadCorrida, String> {
    leer_modo(data, mision, 0, &[], true)
}

fn leer_modo(data: &Path, mision: &str, desde: usize, patrones: &[String], resumen: bool) -> Result<ActividadCorrida, String> {
    let ruta = data.join("objetivos-actividad").join(format!("{}.jsonl", nombre_seguro(mision)?));
    let mut actividad = lectura::leer(&ruta, desde, patrones, resumen).map_err(|e| format!("No se pudo leer actividad: {e}"))?;
    actividad.paso_vivo = vivo::leer(data, mision);
    Ok(actividad)
}

fn truncar(s: &str) -> String { let mut fin = s.len().min(LIMITE); while !s.is_char_boundary(fin) { fin -= 1; } s[..fin].to_owned() }
pub(crate) fn nombre_seguro(s: &str) -> Result<&str, String> { if !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') { Ok(s) } else { Err("Identificador de misión inválido".into()) } }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resumen_incremental_conserva_inicio_uso_y_fallo_sin_enviar_diffs() {
        let dir = std::env::temp_dir().join(format!("actividad-resumen-{}", uuid::Uuid::new_v4()));
        let carpeta = dir.join("objetivos-actividad");
        fs::create_dir_all(&carpeta).unwrap();
        let ruta = carpeta.join("m1.jsonl");
        let entrada = |id, tipo, cuerpo: Option<&str>| serde_json::json!({
            "id": id, "tipo": tipo, "titulo": "codex · implementer", "cuerpo": cuerpo,
            "fallo": false, "en_curso": tipo != "fin", "agente": "codex", "ts": 100
        });
        let inicio = entrada("1", "invocacion_inicio", None);
        let diff = "x".repeat(32_768);
        let cambio = entrada("2", "archivo", Some(&diff));
        let mut fin = entrada("3", "fin", Some("Falló la ejecución"));
        fin["codigo_salida"] = 1.into();
        fin["uso"] = serde_json::json!({"entrada": 42, "salida": 7});
        fs::write(&ruta, format!("{inicio}\n{cambio}\n{fin}")).unwrap();
        let parcial = leer_resumen(&dir, "m1").unwrap();
        assert_eq!(parcial.total, 2);
        assert_eq!(parcial.uso_en_curso["codex"].llamadas, 1);
        assert_eq!(parcial.uso_en_curso["codex"].tokens.entrada, None);
        assert!(parcial.pasos.iter().all(|paso| paso.cuerpo.is_none()));
        assert_eq!(leer(&dir, "m1", 1).unwrap().pasos[0].cuerpo.as_deref(), Some(diff.as_str()));

        fs::OpenOptions::new().append(true).open(&ruta).unwrap().write_all(b"\n").unwrap();
        let completo = leer_resumen(&dir, "m1").unwrap();
        assert_eq!(completo.total, 3);
        assert_eq!(completo.pasos[0].ts, Some(100));
        assert!(completo.pasos.last().unwrap().fallo);
        assert_eq!(completo.uso_en_curso["codex"].tokens.entrada, Some(42));
        assert_eq!(completo.uso_en_curso["codex"].llamadas, 1);
        assert_eq!(leer_resumen(&dir, "m1").unwrap(), completo);
        let reemplazo = carpeta.join("reemplazo.jsonl");
        fs::write(&reemplazo, format!("{inicio}\n{inicio}\n{inicio}\n")).unwrap();
        fs::rename(reemplazo, ruta).unwrap();
        let nuevo = leer_resumen(&dir, "m1").unwrap();
        assert_eq!(nuevo.total, 3);
        assert_eq!(nuevo.uso_en_curso["codex"].llamadas, 3);
        assert_eq!(nuevo.uso_en_curso["codex"].tokens.entrada, None);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resumen_conserva_transiciones_antiguas_y_reemplaza_el_rol_al_terminar() {
        let dir = std::env::temp_dir().join(format!("actividad-roles-{}", uuid::Uuid::new_v4()));
        let carpeta = dir.join("objetivos-actividad");
        fs::create_dir_all(&carpeta).unwrap();
        let ruta = carpeta.join("m1.jsonl");
        let paso = |id, tipo, titulo, en_curso| serde_json::json!({
            "id": id, "tipo": tipo, "titulo": titulo, "fallo": false, "en_curso": en_curso
        });
        let mut archivo = fs::File::create(&ruta).unwrap();
        writeln!(archivo, "{}", paso("1", "salida", "agy · implementer", false)).unwrap();
        writeln!(archivo, "{}", paso("2", "texto", "Otro paso", false)).unwrap();
        assert_eq!(leer_resumen(&dir, "m1").unwrap().pasos[0].id, "1");
        writeln!(archivo, "{}", paso("3", "fin", "antigravity · implementador", false)).unwrap();
        let resumen = leer_resumen(&dir, "m1").unwrap();
        assert_eq!(resumen.total, 3);
        assert_eq!(resumen.pasos.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["3"]);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "Medición local de ambas respuestas IPC con una traza larga"]
    fn medir_resumen_frente_a_traza_completa() {
        let dir = std::env::temp_dir().join(format!("actividad-medicion-{}", uuid::Uuid::new_v4()));
        let carpeta = dir.join("objetivos-actividad");
        fs::create_dir_all(&carpeta).unwrap();
        let evento = serde_json::json!({
            "id": "1", "tipo": "archivo", "titulo": "codex · implementer", "ts": 100,
            "agente": "codex", "fallo": false, "en_curso": true, "cuerpo_tipo": "diff",
            "cuerpo": "x".repeat(32_768)
        });
        fs::write(carpeta.join("m1.jsonl"), format!("{evento}\n").repeat(1024)).unwrap();
        assert_eq!(leer_resumen(&dir, "m1").unwrap().total, 1024);
        for resumen in [false, true] {
            let mut muestras = Vec::new();
            let mut bytes = 0;
            for _ in 0..11 {
                let inicio = std::time::Instant::now();
                let respuesta = leer_modo(&dir, "m1", 0, &[], resumen).unwrap();
                let serializado = serde_json::to_vec(&respuesta).unwrap();
                let _: ActividadCorrida = serde_json::from_slice(&serializado).unwrap();
                bytes = serializado.len();
                muestras.push(inicio.elapsed());
            }
            muestras.sort();
            eprintln!("resumen={resumen} · mediana {:.2} ms · {bytes} bytes", muestras[5].as_secs_f64() * 1000.0);
        }
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn cache_avanza_solo_con_lineas_completas_y_relee_si_el_archivo_se_reemplaza() {
        let dir = std::env::temp_dir().join(format!("actividad-cache-{}", uuid::Uuid::new_v4()));
        let carpeta = dir.join("objetivos-actividad");
        fs::create_dir_all(&carpeta).unwrap();
        let original = carpeta.join("m1.jsonl");
        let paso = |id: &str| serde_json::json!({
            "id": id, "tipo": "archivo", "titulo": "Cambio", "ruta": "fuera.rs",
            "cuerpo": "diff", "fallo": false, "en_curso": false
        }).to_string();
        fs::write(&original, format!("{}\n{}", paso("1"), paso("2"))).unwrap();
        let patrones = vec!["src/**".into()];
        let a = leer_con_alcance(&dir, "m1", 0, &patrones).unwrap();
        assert_eq!(a.total, 1);
        assert_eq!(a.alcance.fuera, ["fuera.rs"]);
        assert!(leer(&dir, "m1", 1).unwrap().pasos.is_empty());
        fs::OpenOptions::new().append(true).open(&original).unwrap().write_all(b"\n").unwrap();
        let b = leer(&dir, "m1", 1).unwrap();
        assert_eq!(b.total, 2);
        assert_eq!(b.pasos[0].id, "2");

        let reemplazo = carpeta.join("nuevo.jsonl");
        fs::write(&reemplazo, format!("{}\n{}\n", paso("3"), paso("4"))).unwrap();
        fs::rename(reemplazo, &original).unwrap();
        assert_eq!(leer(&dir, "m1", 0).unwrap().pasos[0].id, "3");
        fs::write(&original, format!("{}\n", paso("5"))).unwrap();
        assert_eq!(leer(&dir, "m1", 0).unwrap().pasos[0].id, "5");
        fs::remove_file(original).unwrap();
        assert_eq!(leer(&dir, "m1", 0).unwrap().total, 0);
        fs::remove_dir_all(dir).unwrap();
    }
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
