//! Módulo Escucha: portal y bandeja de reportes del FDE.
//! Lógica de seguridad y servidor: generación y hash de claves de seguimiento,
//! validación y límites estrictos de adjuntos y decodificación de imágenes.

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uuid::Uuid;

pub const MAX_ADJUNTOS: usize = 3;
pub const MAX_BYTES_TOTAL: usize = 3 * 1024 * 1024; // 3 MiB
pub const MAX_DIMENSION: u32 = 4096;
pub const MAX_MEMORIA_IMAGEN: u64 = 64 * 1024 * 1024; // 64 MiB

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClaveSeguimiento {
    pub token: String,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdjuntoEntrada {
    pub id: String,
    pub nombre: String,
    pub mime: String,
    pub datos: String, // Base64
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AdjuntoValidado {
    pub id: String,
    pub nombre: String,
    pub mime: String,
    pub tamano: usize,
    pub ancho: Option<u32>,
    pub alto: Option<u32>,
}

/// Calcula el hash SHA-256 en formato hexadecimal de una cadena UTF-8.
pub fn calcular_hash(valor: &str) -> String {
    format!("{:x}", Sha256::digest(valor.as_bytes()))
}

/// Genera un token aleatorio criptográficamente seguro y su hash SHA-256.
#[tauri::command]
pub fn generar_clave_seguimiento() -> ClaveSeguimiento {
    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    let hash = calcular_hash(&token);
    ClaveSeguimiento { token, hash }
}

/// Devuelve el hash SHA-256 de una clave de seguimiento provista por el usuario.
#[tauri::command]
pub fn hashear_clave_seguimiento(token: String) -> Result<String, String> {
    // PostgreSQL btrim(text) elimina espacios ASCII, no todo el espacio Unicode.
    let t = token.trim_matches(' ');
    if t.is_empty() {
        return Err("La clave de seguimiento no puede estar vacía.".into());
    }
    if t.len() > 128 {
        return Err("La clave de seguimiento excede la longitud permitida.".into());
    }
    Ok(calcular_hash(t))
}

/// Inspecciona las dimensiones de una imagen PNG a partir de su cabecera IHDR.
fn dimensiones_png(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.len() < 33 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Cabecera PNG no reconocida.".into());
    }
    // El chunk IHDR comienza en offset 12 con tipo b"IHDR"
    if bytes[8..12] != 13u32.to_be_bytes() || &bytes[12..16] != b"IHDR" {
        return Err("Chunk IHDR no encontrado en la imagen PNG.".into());
    }
    let ancho = u32::from_be_bytes(bytes[16..20].try_into().map_err(|_| "Error al leer ancho PNG")?);
    let alto = u32::from_be_bytes(bytes[20..24].try_into().map_err(|_| "Error al leer alto PNG")?);
    let mut pos = 8usize;
    let mut datos = false;
    let mut fin = false;
    while pos < bytes.len() {
        let cabecera = bytes.get(pos..pos + 8).ok_or("Chunk PNG truncado.")?;
        let longitud = u32::from_be_bytes(cabecera[..4].try_into().unwrap()) as usize;
        let siguiente = pos.checked_add(12).and_then(|n| n.checked_add(longitud)).ok_or("Longitud PNG inválida.")?;
        if siguiente > bytes.len() { return Err("Chunk PNG truncado.".into()); }
        if &cabecera[4..] == b"IDAT" { datos = true; }
        if &cabecera[4..] == b"IEND" {
            fin = longitud == 0 && siguiente == bytes.len();
            break;
        }
        pos = siguiente;
    }
    if !datos || !fin { return Err("Imagen PNG incompleta.".into()); }
    Ok((ancho, alto))
}

/// Inspecciona las dimensiones de una imagen JPEG recorriendo sus segmentos hasta el marcador SOF.
fn dimensiones_jpeg(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.len() < 4 || !bytes.starts_with(&[0xff, 0xd8, 0xff]) || !bytes.ends_with(&[0xff, 0xd9]) {
        return Err("Cabecera JPEG no reconocida.".into());
    }
    let mut i = 2usize;
    while i < bytes.len() {
        if bytes[i] != 0xff {
            return Err("Estructura de marcadores JPEG inválida.".into());
        }
        while i < bytes.len() && bytes[i] == 0xff {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let marcador = bytes[i];
        i += 1;
        // Marcadores sin longitud (byte stuffing, TEM, RST0..RST7, SOI)
        if marcador == 0x00 || marcador == 0x01 || marcador == 0xd8 || (0xd0..=0xd7).contains(&marcador) {
            continue;
        }
        // EOI o inicio de datos de imagen (SOS): el SOF siempre debe aparecer antes.
        if marcador == 0xd9 || marcador == 0xda {
            break;
        }
        let cab_len = bytes.get(i..i + 2).ok_or("Segmento JPEG truncado.")?;
        let longitud = u16::from_be_bytes([cab_len[0], cab_len[1]]) as usize;
        if longitud < 2 || i.checked_add(longitud).is_none_or(|fin| fin > bytes.len()) {
            return Err("SOF JPEG truncado.".into());
        }
        if matches!(marcador, 0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf) {
            if longitud < 7 {
                return Err("SOF JPEG truncado.".into());
            }
            let segmento = &bytes[i..i + 7];
            let alto = u16::from_be_bytes([segmento[3], segmento[4]]) as u32;
            let ancho = u16::from_be_bytes([segmento[5], segmento[6]]) as u32;
            return Ok((ancho, alto));
        }
        i += longitud;
    }
    Err("No se pudieron determinar las dimensiones del archivo JPEG.".into())
}

/// Inspecciona las dimensiones de una imagen WebP (VP8, VP8L o VP8X).
fn dimensiones_webp(bytes: &[u8]) -> Result<(u32, u32), String> {
    if bytes.len() < 20 || !bytes.starts_with(b"RIFF") || bytes.get(8..12) != Some(b"WEBP") {
        return Err("Cabecera WebP no reconocida.".into());
    }
    let riff = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let chunk = u32::from_le_bytes(bytes[16..20].try_into().unwrap()) as usize;
    if riff.checked_add(8) != Some(bytes.len()) || chunk.checked_add(20).and_then(|n| n.checked_add(chunk % 2)).is_none_or(|n| n > bytes.len()) {
        return Err("Longitud WebP inválida.".into());
    }
    let chunk_type = &bytes[12..16];
    if chunk_type == b"VP8 " {
        if chunk < 10 || bytes.get(23..26) != Some(&[0x9d, 0x01, 0x2a]) {
            return Err("Cabecera VP8 lossy inválida.".into());
        }
        let ancho = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3fff) as u32;
        let alto = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3fff) as u32;
        return Ok((ancho, alto));
    }
    if chunk_type == b"VP8L" {
        if chunk < 5 || bytes[20] != 0x2f {
            return Err("Cabecera VP8L lossless inválida.".into());
        }
        let b1 = bytes[21] as u32;
        let b2 = bytes[22] as u32;
        let b3 = bytes[23] as u32;
        let b4 = bytes[24] as u32;
        let ancho = 1 + (((b2 & 0x3f) << 8) | b1);
        let alto = 1 + (((b4 & 0x0f) << 10) | (b3 << 2) | ((b2 & 0xc0) >> 6));
        return Ok((ancho, alto));
    }
    if chunk_type == b"VP8X" {
        if chunk < 10 {
            return Err("Cabecera VP8X extendida truncada.".into());
        }
        let ancho = 1 + (bytes[24] as u32 | ((bytes[25] as u32) << 8) | ((bytes[26] as u32) << 16));
        let alto = 1 + (bytes[27] as u32 | ((bytes[28] as u32) << 8) | ((bytes[29] as u32) << 16));
        return Ok((ancho, alto));
    }
    Err("Formato interno WebP no admitido.".into())
}

/// Valida rigurosamente una lista de adjuntos según los límites del sistema.
#[tauri::command]
pub fn validar_adjuntos_escucha(
    adjuntos: Vec<AdjuntoEntrada>,
) -> Result<Vec<AdjuntoValidado>, String> {
    if adjuntos.len() > MAX_ADJUNTOS {
        return Err("Se admite un máximo de tres adjuntos por reporte.".into());
    }

    let mut resultado = Vec::new();
    let mut total_bytes = 0usize;
    let mut ids_vistos = std::collections::HashSet::new();

    for f in adjuntos {
        let id = f.id.trim();
        if Uuid::parse_str(id).is_err() || !ids_vistos.insert(id.to_string()) {
            return Err(format!("Identificador de adjunto inválido o duplicado: {id}"));
        }

        let nombre = f.nombre.trim();
        if nombre.is_empty() || nombre.chars().count() > 160 {
            return Err("El nombre del archivo debe tener entre 1 y 160 caracteres.".into());
        }
        if nombre.contains('/') || nombre.contains('\\') {
            return Err("El nombre de archivo no debe contener separadores de directorio.".into());
        }

        let mime = f.mime.trim();
        if !matches!(mime, "image/png" | "image/jpeg" | "image/webp" | "text/plain") {
            return Err("Solo se admiten imágenes PNG, JPEG, WebP y registros de texto UTF-8.".into());
        }

        let bytes = STANDARD
            .decode(f.datos.trim())
            .map_err(|_| format!("Contenido en Base64 inválido en el archivo {nombre}."))?;

        if bytes.is_empty() {
            return Err(format!("El archivo {nombre} está vacío."));
        }

        total_bytes = total_bytes.checked_add(bytes.len()).ok_or("Tamaño de adjuntos inválido.")?;
        if total_bytes > MAX_BYTES_TOTAL {
            return Err("El tamaño sumado de los adjuntos excede el límite de 3 MiB.".into());
        }

        let mut ancho = None;
        let mut alto = None;

        match mime {
            "image/png" => {
                let (w, h) = dimensiones_png(&bytes)?;
                ancho = Some(w);
                alto = Some(h);
            }
            "image/jpeg" => {
                if !bytes.ends_with(&[0xff, 0xd9]) {
                    return Err(format!("El archivo {nombre} no es un JPEG completo."));
                }
                let (w, h) = dimensiones_jpeg(&bytes)?;
                ancho = Some(w);
                alto = Some(h);
            }
            "image/webp" => {
                let (w, h) = dimensiones_webp(&bytes)?;
                ancho = Some(w);
                alto = Some(h);
            }
            "text/plain" => {
                let s = std::str::from_utf8(&bytes)
                    .map_err(|_| format!("El archivo {nombre} no es texto UTF-8 válido."))?;
                if s.contains('\0') {
                    return Err(format!("El archivo {nombre} contiene caracteres nulos no admitidos."));
                }
            }
            _ => unreachable!(),
        }

        if let (Some(w), Some(h)) = (ancho, alto) {
            if w == 0 || h == 0 || w > MAX_DIMENSION || h > MAX_DIMENSION {
                return Err(format!(
                    "Las dimensiones de {nombre} ({w} × {h}) exceden el límite máximo de {MAX_DIMENSION} × {MAX_DIMENSION} píxeles."
                ));
            }
            let memoria_estimada = (w as u64) * (h as u64) * 4;
            if memoria_estimada > MAX_MEMORIA_IMAGEN {
                return Err(format!(
                    "La imagen {nombre} requiere demasiada memoria para decodificación ({memoria_estimada} bytes)."
                ));
            }
        }

        resultado.push(AdjuntoValidado {
            id: id.to_string(),
            nombre: nombre.to_string(),
            mime: mime.to_string(),
            tamano: bytes.len(),
            ancho,
            alto,
        });
    }

    Ok(resultado)
}

/// Prepara y valida una propuesta formal de misión para el orquestador Fiber.
#[tauri::command]
pub fn preparar_propuesta_mision(
    reporte_id: String,
    titulo: String,
    objetivo: String,
    criterios: String,
) -> Result<Value, String> {
    let rep_id = reporte_id.trim();
    if Uuid::parse_str(rep_id).is_err() {
        return Err("Identificador de reporte inválido.".into());
    }

    let tit = titulo.trim();
    if tit.is_empty() || tit.chars().count() > 160 {
        return Err("El título de la propuesta debe tener entre 1 y 160 caracteres.".into());
    }

    let obj = objetivo.trim();
    if obj.is_empty() || obj.chars().count() > 5000 {
        return Err("El objetivo debe tener entre 1 y 5000 caracteres.".into());
    }

    let crit = criterios.trim();
    if crit.is_empty() || crit.chars().count() > 3000 {
        return Err("Los criterios de aceptación deben tener entre 1 y 3000 caracteres.".into());
    }

    Ok(json!({
        "schema": "castor.crm.mission.v1",
        "report_id": rep_id,
        "title": tit,
        "objective": obj,
        "criteria": crit,
        "requires_review": true,
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn clave_seguimiento_genera_token_y_hash_consistentes() {
        let clave = generar_clave_seguimiento();
        assert_eq!(clave.token.len(), 64);
        assert_eq!(clave.hash.len(), 64);
        let hash_calculado = hashear_clave_seguimiento(clave.token.clone()).unwrap();
        assert_eq!(clave.hash, hash_calculado);
    }

    #[test]
    fn hashear_clave_rechaza_vacio() {
        assert!(hashear_clave_seguimiento("".into()).is_err());
        assert!(hashear_clave_seguimiento("   ".into()).is_err());
    }

    #[test]
    fn adjuntos_texto_validos() {
        let entrada = vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(),
            nombre: "registro.log".into(),
            mime: "text/plain".into(),
            datos: STANDARD.encode("Registro de prueba sin errores.\nLínea 2."),
        }];
        let validados = validar_adjuntos_escucha(entrada).unwrap();
        assert_eq!(validados.len(), 1);
        assert_eq!(validados[0].nombre, "registro.log");
        assert_eq!(validados[0].ancho, None);
    }

    #[test]
    fn adjuntos_png_validos_y_limite_dimensiones() {
        let mut png_1x1 = STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/lXcAAAAASUVORK5CYII=").unwrap();
        let entrada_ok = vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(),
            nombre: "captura.png".into(),
            mime: "image/png".into(),
            datos: STANDARD.encode(&png_1x1),
        }];
        let res_ok = validar_adjuntos_escucha(entrada_ok).unwrap();
        assert_eq!(res_ok[0].ancho, Some(1));
        assert_eq!(res_ok[0].alto, Some(1));

        // PNG con dimensión excedida (5000 x 1)
        png_1x1[16..20].copy_from_slice(&5000u32.to_be_bytes());
        let entrada_grande = vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(),
            nombre: "captura_grande.png".into(),
            mime: "image/png".into(),
            datos: STANDARD.encode(&png_1x1),
        }];
        assert!(validar_adjuntos_escucha(entrada_grande).is_err());
    }

    #[test]
    fn rechaza_mas_de_tres_adjuntos() {
        let mut adjuntos = Vec::new();
        for i in 0..4 {
            adjuntos.push(AdjuntoEntrada {
                id: Uuid::new_v4().to_string(),
                nombre: format!("log_{i}.txt"),
                mime: "text/plain".into(),
                datos: STANDARD.encode("texto"),
            });
        }
        assert!(validar_adjuntos_escucha(adjuntos).is_err());
    }

    #[test]
    fn rechaza_nombres_con_rutas() {
        let entrada = vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(),
            nombre: "../malicioso.txt".into(),
            mime: "text/plain".into(),
            datos: STANDARD.encode("peligro"),
        }];
        assert!(validar_adjuntos_escucha(entrada).is_err());
    }

    #[test]
    fn propuesta_mision_construye_esquema_exacto() {
        let rep_id = Uuid::new_v4().to_string();
        let p = preparar_propuesta_mision(
            rep_id.clone(),
            "Error en pantalla".into(),
            "Corregir cierre inesperado al abrir configuración.".into(),
            "La pantalla abre sin errores y pasa las pruebas.".into(),
        )
        .unwrap();

        assert_eq!(p["schema"], "castor.crm.mission.v1");
        assert_eq!(p["report_id"], rep_id);
        assert_eq!(p["title"], "Error en pantalla");
        assert_eq!(p["requires_review"], true);
    }

    #[test]
    fn hash_postgres_y_vectores_conocidos() {
        assert_eq!(calcular_hash("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(hashear_clave_seguimiento(" abc ".into()).unwrap(), calcular_hash("abc"));
        assert_eq!(hashear_clave_seguimiento("\tabc\t".into()).unwrap(), calcular_hash("\tabc\t"));
        let a = generar_clave_seguimiento();
        let b = generar_clave_seguimiento();
        assert_ne!(a.token, b.token);
        assert!(a.token.bytes().all(|c| c.is_ascii_hexdigit()));
    }

    #[test]
    fn rechaza_adjuntos_hostiles() {
        let png = STANDARD.decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+/lXcAAAAASUVORK5CYII=").unwrap();
        for (mime, datos) in [
            ("image/png", png[..24].to_vec()),
            ("image/jpeg", png.clone()),
            ("image/webp", b"RIFFxxxxWEBPVP8 ".to_vec()),
            ("text/plain", b"hola\0mundo".to_vec()),
        ] {
            assert!(validar_adjuntos_escucha(vec![AdjuntoEntrada {
                id: Uuid::new_v4().to_string(), nombre: "archivo".into(), mime: mime.into(), datos: STANDARD.encode(datos),
            }]).is_err());
        }
    }

    #[test]
    fn webp_real_y_cabecera_falsa() {
        let webp = STANDARD.decode("UklGRiQAAABXRUJQVlA4IBgAAAAwAQCdASoBAAEAAUAmJaQAA3AA/v02aAA=").unwrap();
        let entrada = |datos: Vec<u8>| vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(), nombre: "pixel.webp".into(), mime: "image/webp".into(), datos: STANDARD.encode(datos),
        }];
        assert_eq!(validar_adjuntos_escucha(entrada(webp.clone())).unwrap()[0].ancho, Some(1));
        let mut falso = webp;
        falso[4..8].copy_from_slice(&0u32.to_le_bytes());
        assert!(validar_adjuntos_escucha(entrada(falso)).is_err());
    }

    #[test]
    fn jpeg_real_y_truncado() {
        let jpeg = STANDARD.decode(concat!(
            "/9j/4AAQSkZJRgABAQAAAQABAAD/2wBDAAgGBgcGBQgHBwcJCQgKDBQNDAsLDBkSEw8UHRofHh0aHBwgJC4nICIsIxwcKDcpLDAxNDQ0Hyc5PTgyPC4zNDL/",
            "2wBDAQkJCQwLDBgNDRgyIRwhMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjIyMjL/wAARCAABAAEDASIAAhEBAxEB/",
            "8QAHwAAAQUBAQEBAQEAAAAAAAAAAAECAwQFBgcICQoL/8QAtRAAAgEDAwIEAwUFBAQAAAF9AQIDAAQRBRIhMUEGE1FhByJxFDKBkaEII0KxwRVS0fAkM2JyggkKFhcYGRolJicoKSo0NTY3ODk6Q0RFRkdISUpTVFVWV1hZWmNkZWZnaGlqc3R1dnd4eXqDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uHi4+Tl5ufo6erx8vP09fb3+Pn6/",
            "8QAHwEAAwEBAQEBAQEBAQAAAAAAAAECAwQFBgcICQoL/8QAtREAAgECBAQDBAcFBAQAAQJ3AAECAxEEBSExBhJBUQdhcRMiMoEIFEKRobHBCSMzUvAVYnLRChYkNOEl8RcYGRomJygpKjU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6goOEhYaHiImKkpOUlZaXmJmaoqOkpaanqKmqsrO0tba3uLm6wsPExcbHyMnK0tPU1dbX2Nna4uPk5ebn6Onq8vP09fb3+Pn6/",
            "9oADAMBAAIRAxEAPwD5/ooooA//2Q=="
        )).unwrap();
        let entrada = |datos: Vec<u8>| vec![AdjuntoEntrada {
            id: Uuid::new_v4().to_string(), nombre: "pixel.jpg".into(), mime: "image/jpeg".into(), datos: STANDARD.encode(datos),
        }];
        assert_eq!(validar_adjuntos_escucha(entrada(jpeg.clone())).unwrap()[0].alto, Some(1));
        assert!(validar_adjuntos_escucha(entrada(jpeg[..24].to_vec())).is_err());
    }

    #[test]
    fn jpeg_ignora_sof_falso_dentro_de_exif() {
        let mut jpeg = vec![0xff, 0xd8];
        // Segmento APP1 (EXIF) con una miniatura/SOF falso (9999x9999) embebido
        let exif_payload = [
            b'E', b'x', b'i', b'f', 0x00, 0x00,
            0xff, 0xc0, 0x00, 0x0b, 0x08, 0x27, 0x0f, 0x27, 0x0f, 0x01,
        ];
        let exif_len = (exif_payload.len() + 2) as u16;
        jpeg.extend_from_slice(&[0xff, 0xe1]);
        jpeg.extend_from_slice(&exif_len.to_be_bytes());
        jpeg.extend_from_slice(&exif_payload);
        // SOF0 real: 320x240 (alto=240=0x00f0, ancho=320=0x0140)
        jpeg.extend_from_slice(&[0xff, 0xc0, 0x00, 0x0b, 0x08, 0x00, 0xf0, 0x01, 0x40, 0x01, 0x01, 0x11, 0x00]);
        // EOI
        jpeg.extend_from_slice(&[0xff, 0xd9]);

        assert_eq!(dimensiones_jpeg(&jpeg).unwrap(), (320, 240));
    }
}
