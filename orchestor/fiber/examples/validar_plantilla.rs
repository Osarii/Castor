#![allow(dead_code)]

use flate2::read::DeflateDecoder;
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

pub const LIMITE_MAX_BYTES_ZIP: usize = 1024 * 1024; // 1 MB
pub const LIMITE_MAX_ARCHIVOS: usize = 64;
pub const LIMITE_MAX_BYTES_DESCOMPRIMIDOS: usize = 1024 * 1024; // 1 MB
pub const LIMITE_REPO_MAX_BYTES: usize = 16 * 1024 * 1024;
pub const LIMITE_REPO_MAX_ARCHIVOS: usize = 800;
pub const LIMITE_MAX_LONGITUD_CAMPO: usize = 80; // 80 caracteres
pub const LIMITE_MAX_ITEMS_LISTA: usize = 20; // 20 items
pub const LIMITE_MAX_LONGITUD_NOMBRE: usize = 32;

#[derive(Debug, Clone, Default)]
pub struct ResultadoValidacion {
    pub ruta_origen: String,
    pub bytes_zip: usize,
    pub total_archivos: usize,
    pub bytes_descomprimidos: usize,
    pub nombre_plantilla: String,
    pub version: u64,
    pub salida: String,
    pub permite_externos: Vec<String>,
    pub licencia_reconocida: Option<String>,
    pub tiene_atribucion: bool,
    pub campos_declarados: Vec<String>,
    pub campos_usados: Vec<String>,
    pub campos_no_usados: Vec<String>,
    pub marcadores_no_declarados: Vec<String>,
    pub recursos_externos_no_autorizados: Vec<String>,
    pub errores: Vec<String>,
    pub advertencias: Vec<String>,
}

impl ResultadoValidacion {
    pub fn es_valido(&self) -> bool {
        self.errores.is_empty()
    }

    pub fn imprimir_informe(&self) {
        println!("{}", "=".repeat(80));
        println!("INFORME DE VALIDACIÓN DE PLANTILLA: {}", self.ruta_origen);
        println!("{}", "=".repeat(80));

        println!(
            "• Tamaño del archivo ZIP: {} bytes (Límite: {} bytes)",
            self.bytes_zip, LIMITE_MAX_BYTES_ZIP
        );
        println!(
            "• Total de archivos en el paquete: {} (Límite: {} archivos)",
            self.total_archivos, LIMITE_MAX_ARCHIVOS
        );
        println!(
            "• Bytes totales descomprimidos: {} bytes (Límite: {} bytes)",
            self.bytes_descomprimidos, LIMITE_MAX_BYTES_DESCOMPRIMIDOS
        );

        if !self.nombre_plantilla.is_empty() {
            println!(
                "• Manifiesto: nombre=\"{}\", versión={}",
                self.nombre_plantilla, self.version
            );
        }
        if !self.salida.is_empty() {
            println!("• Archivo de salida principal: \"{}\"", self.salida);
        }

        if let Some(ref lic) = self.licencia_reconocida {
            let atrib = if self.tiene_atribucion {
                "con atribución explícita"
            } else {
                "SIN atribución explícita"
            };
            println!("• Licencia detectada: {} ({})", lic, atrib);
        } else {
            println!("• Licencia: NO RECONOCIDA O NO PERMITIDA");
        }

        if !self.campos_declarados.is_empty() {
            println!(
                "• Campos declarados ({}/{}): {}",
                self.campos_usados.len(),
                self.campos_declarados.len(),
                self.campos_declarados.join(", ")
            );
        }

        if !self.permite_externos.is_empty() {
            println!(
                "• Orígenes externos permitidos: {}",
                self.permite_externos.join(", ")
            );
        }

        if !self.advertencias.is_empty() {
            println!("\nADVERTENCIAS:");
            for (idx, adv) in self.advertencias.iter().enumerate() {
                println!("  {}. [ADVERTENCIA] {}", idx + 1, adv);
            }
        }

        if self.es_valido() {
            println!("{}", "-".repeat(80));
            println!("RESULTADO: PLANTILLA VÁLIDA (0 errores)");
            println!("{}", "=".repeat(80));
        } else {
            println!("{}", "-".repeat(80));
            println!(
                "RESULTADO: PLANTILLA INVÁLIDA ({} errores detectados)",
                self.errores.len()
            );
            println!("{}", "-".repeat(80));
            for (idx, err) in self.errores.iter().enumerate() {
                println!("  {}. [ERROR] {}", idx + 1, err);
            }
            println!("{}", "=".repeat(80));
        }
    }
}

pub fn validar_archivo_zip(ruta: &Path) -> ResultadoValidacion {
    let mut res = ResultadoValidacion {
        ruta_origen: ruta.display().to_string(),
        ..Default::default()
    };

    let bytes = match std::fs::read(ruta) {
        Ok(b) => b,
        Err(e) => {
            res.errores.push(format!(
                "No se pudo leer el archivo ZIP '{}': {}",
                ruta.display(),
                e
            ));
            return res;
        }
    };

    validar_bytes_zip(&bytes, &ruta.display().to_string())
}

pub fn validar_bytes_zip(bytes: &[u8], etiqueta_ruta: &str) -> ResultadoValidacion {
    let mut res = ResultadoValidacion {
        ruta_origen: etiqueta_ruta.to_string(),
        bytes_zip: bytes.len(),
        ..Default::default()
    };

    if bytes.len() > LIMITE_REPO_MAX_BYTES {
        res.errores.push(format!(
            "Límite de tamaño excedido: el archivo ZIP pesa {} bytes (máximo permitido: {} bytes)",
            bytes.len(),
            LIMITE_REPO_MAX_BYTES
        ));
    }

    if bytes.len() < 22 {
        res.errores
            .push("El archivo no tiene el tamaño mínimo de un paquete ZIP válido".to_string());
        return res;
    }

    let archivos = match desempaquetar_zip(bytes, &mut res) {
        Ok(a) => a,
        Err(errs) => {
            res.errores.extend(errs);
            return res;
        }
    };

    res.total_archivos = archivos.len();
    res.bytes_descomprimidos = archivos.values().map(|v| v.len()).sum();

    let repo = archivos
        .get("plantilla.json")
        .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
        .is_some_and(|manifest| manifest.get("modo").and_then(Value::as_str) == Some("repo"));
    let (limite_zip, limite_archivos, limite_descomprimidos) = if repo {
        (
            LIMITE_REPO_MAX_BYTES,
            LIMITE_REPO_MAX_ARCHIVOS,
            LIMITE_REPO_MAX_BYTES,
        )
    } else {
        (
            LIMITE_MAX_BYTES_ZIP,
            LIMITE_MAX_ARCHIVOS,
            LIMITE_MAX_BYTES_DESCOMPRIMIDOS,
        )
    };

    if bytes.len() > limite_zip {
        res.errores.push(format!(
            "Límite de tamaño excedido: el archivo ZIP pesa {} bytes (máximo permitido: {} bytes)",
            bytes.len(),
            limite_zip
        ));
    }

    if res.total_archivos > limite_archivos {
        res.errores.push(format!(
            "Límite de cantidad de archivos excedido: el paquete contiene {} entradas (máximo: {})",
            res.total_archivos, limite_archivos
        ));
    }

    if res.bytes_descomprimidos > limite_descomprimidos {
        res.errores.push(format!(
            "Límite de tamaño descomprimido excedido: total de {} bytes (máximo: {} bytes)",
            res.bytes_descomprimidos, limite_descomprimidos
        ));
    }

    // 1. Validar presencia de archivos obligatorios
    if !archivos.contains_key("plantilla.json") {
        res.errores.push(
            "Falta el archivo obligatorio 'plantilla.json' en la raíz del paquete".to_string(),
        );
    }
    if !archivos.contains_key("LICENSE-ATRIBUCION.md") {
        res.errores.push(
            "Falta el archivo obligatorio 'LICENSE-ATRIBUCION.md' en la raíz del paquete"
                .to_string(),
        );
    }

    // 2. Validar LICENSE-ATRIBUCION.md
    if let Some(lic_bytes) = archivos.get("LICENSE-ATRIBUCION.md") {
        validar_licencia(lic_bytes, &mut res);
    }

    // 3. Validar plantilla.json
    let mut campos_simples_permitidos = HashSet::new();
    let mut listas_permitidas = BTreeMap::new(); // nombre_lista -> HashSet<subcampo>

    if let Some(manifest_bytes) = archivos.get("plantilla.json") {
        validar_manifiesto(
            manifest_bytes,
            &archivos,
            &mut res,
            &mut campos_simples_permitidos,
            &mut listas_permitidas,
        );
    }

    // 4. Validar seguridad en código y recursos externos
    let campos_en = archivos
        .get("plantilla.json")
        .and_then(|bytes| serde_json::from_slice::<Value>(bytes).ok())
        .and_then(|m| {
            (m.get("modo").and_then(Value::as_str) == Some("repo"))
                .then(|| m.get("campos_en").and_then(Value::as_array).cloned())
                .flatten()
        })
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect::<HashSet<_>>();
    let analizados = if campos_en.is_empty() {
        archivos.clone()
    } else {
        archivos
            .iter()
            .filter(|(n, _)| campos_en.contains(*n) || n.starts_with("LICENSE"))
            .map(|(n, v)| (n.clone(), v.clone()))
            .collect()
    };
    validar_seguridad_archivos(&analizados, !campos_en.is_empty(), &mut res);

    // 5. Validar marcadores y correspondencia
    validar_marcadores_y_correspondencia(
        &analizados,
        &campos_simples_permitidos,
        &listas_permitidas,
        &mut res,
    );

    res
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        let mut x = (crc ^ byte as u32) & 0xff;
        for _ in 0..8 {
            x = if x & 1 != 0 {
                0xedb8_8320 ^ (x >> 1)
            } else {
                x >> 1
            };
        }
        crc = (crc >> 8) ^ x;
    }
    !crc
}

fn u16_le(bytes: &[u8], at: usize) -> Result<usize, String> {
    let slice: [u8; 2] = bytes
        .get(at..at + 2)
        .ok_or_else(|| "Formato ZIP truncado al leer entero u16".to_string())?
        .try_into()
        .map_err(|_| "Error al decodificar entero u16".to_string())?;
    Ok(u16::from_le_bytes(slice) as usize)
}

fn u32_le(bytes: &[u8], at: usize) -> Result<usize, String> {
    let slice: [u8; 4] = bytes
        .get(at..at + 4)
        .ok_or_else(|| "Formato ZIP truncado al leer entero u32".to_string())?
        .try_into()
        .map_err(|_| "Error al decodificar entero u32".to_string())?;
    Ok(u32::from_le_bytes(slice) as usize)
}

fn desempaquetar_zip(
    bytes: &[u8],
    res: &mut ResultadoValidacion,
) -> Result<BTreeMap<String, Vec<u8>>, Vec<String>> {
    let mut errs = Vec::new();
    let eocd = match (0..=bytes.len() - 22)
        .rev()
        .find(|&i| bytes.get(i..i + 4) == Some(b"PK\x05\x06"))
    {
        Some(pos) => pos,
        None => {
            errs.push("Estructura ZIP inválida: no se encontró la firma de fin de directorio central (EOCD)".to_string());
            return Err(errs);
        }
    };

    let entries = match u16_le(bytes, eocd + 10) {
        Ok(v) => v,
        Err(e) => {
            errs.push(e);
            return Err(errs);
        }
    };
    if entries > LIMITE_REPO_MAX_ARCHIVOS {
        errs.push(format!(
            "Límite de cantidad de archivos excedido: el paquete contiene {} entradas (máximo: {})",
            entries, LIMITE_REPO_MAX_ARCHIVOS
        ));
        return Err(errs);
    }
    let cd_size = match u32_le(bytes, eocd + 12) {
        Ok(v) => v,
        Err(e) => {
            errs.push(e);
            return Err(errs);
        }
    };
    let cd_offset = match u32_le(bytes, eocd + 16) {
        Ok(v) => v,
        Err(e) => {
            errs.push(e);
            return Err(errs);
        }
    };

    if cd_offset
        .checked_add(cd_size)
        .filter(|&end| end <= eocd)
        .is_none()
    {
        errs.push("Estructura ZIP corrupta: los límites del directorio central no concuerdan con el archivo".to_string());
        return Err(errs);
    }

    let mut pos = cd_offset;
    let mut archivos = BTreeMap::new();
    let mut total_uncompressed = 0usize;

    for _ in 0..entries {
        if bytes.get(pos..pos + 4) != Some(b"PK\x01\x02") {
            errs.push(
                "Estructura ZIP corrupta: encabezado del directorio central inválido".to_string(),
            );
            return Err(errs);
        }

        let flags = u16_le(bytes, pos + 8).map_err(|e| vec![e])?;
        let method = u16_le(bytes, pos + 10).map_err(|e| vec![e])?;
        let expected_crc = u32_le(bytes, pos + 16).map_err(|e| vec![e])? as u32;
        let compressed_size = u32_le(bytes, pos + 20).map_err(|e| vec![e])?;
        let uncompressed_size = u32_le(bytes, pos + 24).map_err(|e| vec![e])?;
        if uncompressed_size > LIMITE_REPO_MAX_BYTES
            || total_uncompressed
                .checked_add(uncompressed_size)
                .filter(|&v| v <= LIMITE_REPO_MAX_BYTES)
                .is_none()
        {
            errs.push(format!(
                "Límite de tamaño descomprimido excedido: total de {} bytes supera el límite de {} bytes",
                total_uncompressed.saturating_add(uncompressed_size),
                LIMITE_REPO_MAX_BYTES
            ));
            return Err(errs);
        }
        let name_len = u16_le(bytes, pos + 28).map_err(|e| vec![e])?;
        let extra_len = u16_le(bytes, pos + 30).map_err(|e| vec![e])?;
        let comment_len = u16_le(bytes, pos + 32).map_err(|e| vec![e])?;
        let external_attrs = u32_le(bytes, pos + 38).map_err(|e| vec![e])?;
        let local_offset = u32_le(bytes, pos + 42).map_err(|e| vec![e])?;

        let next_pos = match pos
            .checked_add(46 + name_len + extra_len + comment_len)
            .filter(|&v| v <= eocd)
        {
            Some(v) => v,
            None => {
                errs.push("Estructura ZIP corrupta al calcular longitud de entrada".to_string());
                return Err(errs);
            }
        };

        if flags & 1 != 0 || flags & 0x40 != 0 {
            errs.push("Seguridad: el archivo ZIP contiene entradas cifradas con contraseña, lo cual está prohibido".to_string());
            return Err(errs);
        }

        if (external_attrs >> 16) & 0o170000 == 0o120000 {
            errs.push("Seguridad: se detectó un enlace simbólico (symlink) dentro del ZIP, lo cual está prohibido".to_string());
            return Err(errs);
        }

        let raw_name = match bytes.get(pos + 46..pos + 46 + name_len) {
            Some(n) => n,
            None => {
                errs.push("Estructura ZIP corrupta al leer nombre de archivo".to_string());
                return Err(errs);
            }
        };

        let name = match std::str::from_utf8(raw_name) {
            Ok(s) => s,
            Err(_) => {
                errs.push("Nombre de archivo en ZIP no es UTF-8 válido".to_string());
                return Err(errs);
            }
        };

        // Verificación de rutas seguras
        if name.is_empty() {
            errs.push("Entrada ZIP con nombre de archivo vacío".to_string());
            return Err(errs);
        }
        if name.contains('\0') {
            errs.push(format!(
                "Seguridad: el nombre '{}' contiene bytes nulos",
                name
            ));
            return Err(errs);
        }
        if name.starts_with('/') || name.starts_with('\\') {
            errs.push(format!(
                "Seguridad (Ruta absoluta): el archivo '{}' inicia con barra de directorio",
                name
            ));
            return Err(errs);
        }
        if name.contains(':') {
            errs.push(format!(
                "Seguridad (Ruta insegura): el archivo '{}' contiene caracteres ':'",
                name
            ));
            return Err(errs);
        }
        if name.split(['/', '\\']).any(|seg| seg == "..") {
            errs.push(format!(
                "Seguridad (Zip-Slip): el archivo '{}' contiene referencias a directorio padre '..'",
                name
            ));
            return Err(errs);
        }

        // Si es una entrada de directorio (termina con / o \), la omitimos del mapa de contenido
        if name.ends_with('/') || name.ends_with('\\') {
            pos = next_pos;
            continue;
        }

        // Descompresión y lectura
        if bytes.get(local_offset..local_offset + 4) != Some(b"PK\x03\x04") {
            errs.push(format!(
                "Estructura ZIP corrupta: encabezado local no encontrado para '{}'",
                name
            ));
            return Err(errs);
        }

        let local_name_len = u16_le(bytes, local_offset + 26).map_err(|e| vec![e])?;
        let local_extra_len = u16_le(bytes, local_offset + 28).map_err(|e| vec![e])?;
        let data_start = match local_offset
            .checked_add(30 + local_name_len + local_extra_len)
            .filter(|&v| v <= bytes.len())
        {
            Some(v) => v,
            None => {
                errs.push(format!("Encabezado local corrupto en '{}'", name));
                return Err(errs);
            }
        };

        let data_slice = match data_start
            .checked_add(compressed_size)
            .filter(|&v| v <= bytes.len())
            .and_then(|end| bytes.get(data_start..end))
        {
            Some(s) => s,
            None => {
                errs.push(format!(
                    "Datos comprimidos fuera de límites para archivo '{}'",
                    name
                ));
                return Err(errs);
            }
        };

        let contenido = if method == 0 {
            if compressed_size != uncompressed_size {
                errs.push(format!(
                    "Discrepancia de tamaño de datos no comprimidos en '{}'",
                    name
                ));
                return Err(errs);
            }
            data_slice.to_vec()
        } else if method == 8 {
            let max_permitido =
                (LIMITE_REPO_MAX_BYTES + 1).saturating_sub(total_uncompressed) as u64;
            let mut out = Vec::new();
            if let Err(e) = DeflateDecoder::new(data_slice)
                .take(max_permitido)
                .read_to_end(&mut out)
            {
                errs.push(format!(
                    "Fallo al descomprimir entrada '{}' con DEFLATE: {}",
                    name, e
                ));
                return Err(errs);
            }
            out
        } else {
            errs.push(format!(
                "Método de compresión {} no soportado en entrada '{}'. Solo se soportan Store (0) y Deflate (8)",
                method, name
            ));
            return Err(errs);
        };

        if contenido.len() != uncompressed_size {
            errs.push(format!(
                "El tamaño descomprimido de '{}' ({}) no concuerda con el encabezado ({})",
                name,
                contenido.len(),
                uncompressed_size
            ));
            return Err(errs);
        }

        if crc32(&contenido) != expected_crc {
            errs.push(format!(
                "Fallo de integridad CRC32 en archivo '{}'. Los datos están dañados",
                name
            ));
            return Err(errs);
        }

        total_uncompressed += contenido.len();
        if total_uncompressed > LIMITE_REPO_MAX_BYTES {
            res.errores.push(format!(
                "Límite de tamaño descomprimido excedido acumulado (> {} bytes)",
                LIMITE_REPO_MAX_BYTES
            ));
        }

        let nombre_normalizado = name.replace('\\', "/");
        if archivos.contains_key(&nombre_normalizado) {
            errs.push(format!(
                "El paquete ZIP contiene entradas duplicadas para '{}'",
                nombre_normalizado
            ));
            return Err(errs);
        }

        archivos.insert(nombre_normalizado, contenido);
        pos = next_pos;
    }

    if errs.is_empty() {
        Ok(archivos)
    } else {
        Err(errs)
    }
}

fn validar_licencia(bytes: &[u8], res: &mut ResultadoValidacion) {
    let texto = match std::str::from_utf8(bytes) {
        Ok(t) => t,
        Err(_) => {
            res.errores.push(
                "LICENSE-ATRIBUCION.md no contiene texto codificado en UTF-8 válido".to_string(),
            );
            return;
        }
    };

    let texto_recortado = texto.trim();
    if texto_recortado.is_empty() {
        res.errores
            .push("LICENSE-ATRIBUCION.md está vacío".to_string());
        return;
    }

    let texto_mayus = texto_recortado.to_ascii_uppercase();

    // Verificación de licencias prohibidas
    for prohibida in [
        "GPL",
        "AGPL",
        "LGPL",
        "CC-BY-NC",
        "PROPRIETARY",
        "NON-COMMERCIAL",
    ] {
        if texto_mayus.contains(prohibida) {
            res.errores.push(format!(
                "Licencia prohibida detectada en LICENSE-ATRIBUCION.md (mención a '{}'). Solo se admiten licencias permisivas (MIT, Apache-2.0, BSD, ISC)",
                prohibida
            ));
        }
    }

    // Detección de licencias permisivas aprobadas
    let mut lic_detectada = None;
    if texto_mayus.contains("MIT") {
        lic_detectada = Some("MIT".to_string());
    } else if texto_mayus.contains("APACHE-2.0")
        || texto_mayus.contains("APACHE 2.0")
        || texto_mayus.contains("APACHE LICENSE")
    {
        lic_detectada = Some("Apache-2.0".to_string());
    } else if texto_mayus.contains("BSD-2-CLAUSE")
        || texto_mayus.contains("BSD-3-CLAUSE")
        || texto_mayus.contains("BSD LICENSE")
        || texto_mayus.split_whitespace().any(|w| w == "BSD")
    {
        lic_detectada = Some("BSD".to_string());
    } else if texto_mayus.split_whitespace().any(|w| w == "ISC") {
        lic_detectada = Some("ISC".to_string());
    }

    if let Some(lic) = lic_detectada {
        res.licencia_reconocida = Some(lic);
    } else {
        res.errores.push(
            "Licencia no reconocida o no permitida en LICENSE-ATRIBUCION.md. Debe especificar explícitamente una licencia permisiva válida: MIT, Apache-2.0, BSD o ISC"
                .to_string(),
        );
    }

    // Detección de atribución
    let pistas_atribucion = [
        "copyright",
        "(c)",
        "©",
        "author",
        "autor",
        "creador",
        "atribución",
        "atribucion",
        "créditos",
        "creditos",
        "fuente",
        "origen",
        "repositorio",
        "github.com",
        "http://",
        "https://",
    ];

    let texto_minus = texto_recortado.to_ascii_lowercase();
    let tiene_atrib = pistas_atribucion
        .iter()
        .any(|&pista| texto_minus.contains(pista));
    res.tiene_atribucion = tiene_atrib;

    if !tiene_atrib {
        res.errores.push(
            "LICENSE-ATRIBUCION.md carece de información de atribución (debe citar al autor, copyright o URL del repositorio original)"
                .to_string(),
        );
    }
}

fn es_nombre_campo_valido(nombre: &str) -> bool {
    if nombre.is_empty() || nombre.len() > LIMITE_MAX_LONGITUD_NOMBRE {
        return false;
    }
    let mut chars = nombre.chars();
    match chars.next() {
        Some(c) if c.is_ascii_lowercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn validar_manifiesto(
    bytes: &[u8],
    archivos: &BTreeMap<String, Vec<u8>>,
    res: &mut ResultadoValidacion,
    campos_simples: &mut HashSet<String>,
    listas: &mut BTreeMap<String, HashSet<String>>,
) {
    let manifest: Value = match serde_json::from_slice(bytes) {
        Ok(v) => v,
        Err(e) => {
            res.errores
                .push(format!("plantilla.json no es un JSON válido: {}", e));
            return;
        }
    };

    let obj = match manifest.as_object() {
        Some(o) => o,
        None => {
            res.errores
                .push("plantilla.json debe ser un objeto JSON en su raíz".to_string());
            return;
        }
    };

    // Versión
    match obj.get("version").and_then(Value::as_u64) {
        Some(v) if v >= 1 => res.version = v,
        _ => res.errores.push(
            "La propiedad 'version' en plantilla.json es obligatoria y debe ser un entero positivo (>= 1)"
                .to_string(),
        ),
    }

    // Nombre
    match obj.get("nombre").and_then(Value::as_str) {
        Some(n) if !n.trim().is_empty() => res.nombre_plantilla = n.trim().to_string(),
        _ => res.errores.push(
            "La propiedad 'nombre' en plantilla.json es obligatoria y debe ser una cadena no vacía"
                .to_string(),
        ),
    }

    let repo = obj.get("modo").and_then(Value::as_str) == Some("repo");
    if obj.get("modo").is_some() && !repo {
        res.errores
            .push("La propiedad 'modo' solo admite 'repo'".to_string());
    }
    if repo {
        match obj.get("campos_en").and_then(Value::as_array) {
            Some(paths) if !paths.is_empty() => {
                for path in paths {
                    match path.as_str() {
                        Some(path) if archivos.contains_key(path) => {}
                        Some(path) => res.errores.push(format!(
                            "'campos_en' apunta a archivo inexistente o inseguro: '{}'",
                            path
                        )),
                        None => res
                            .errores
                            .push("Las entradas de 'campos_en' deben ser cadenas".to_string()),
                    }
                }
            }
            _ => res
                .errores
                .push("En modo repo 'campos_en' es obligatorio y no puede estar vacío".to_string()),
        }
    }
    // Salida
    let salida = match obj.get("salida").and_then(Value::as_str) {
        Some(s) if !s.trim().is_empty() => s.trim().to_string(),
        _ if repo => String::new(),
        _ => "index.html".to_string(),
    };
    res.salida = salida.clone();

    if salida.starts_with('/') || salida.starts_with('\\') || salida.contains("..") {
        res.errores.push(format!(
            "La propiedad 'salida' ('{}') contiene una ruta insegura",
            salida
        ));
    } else if !repo && !archivos.contains_key(&salida) {
        res.errores.push(format!(
            "El archivo de salida principal '{}' declarado en plantilla.json no existe dentro del paquete ZIP",
            salida
        ));
    }

    // Permite externos
    if let Some(permite) = obj.get("permite_externos") {
        if let Some(arr) = permite.as_array() {
            for item in arr {
                if let Some(s) = item.as_str() {
                    res.permite_externos.push(s.to_string());
                } else {
                    res.errores.push(
                        "Las entradas de 'permite_externos' en plantilla.json deben ser cadenas de texto"
                            .to_string(),
                    );
                }
            }
        } else if let Some(b) = permite.as_bool() {
            if b {
                res.permite_externos.push("*".to_string());
            }
        } else {
            res.errores.push(
                "La propiedad 'permite_externos' debe ser una lista de URLs o un booleano"
                    .to_string(),
            );
        }
    }

    // Campos
    let campos_obj = match obj.get("campos").and_then(Value::as_object) {
        Some(c) if !c.is_empty() => c,
        _ => {
            res.errores.push(
                "La propiedad 'campos' en plantilla.json es obligatoria y debe ser un objeto con al menos un campo definido"
                    .to_string(),
            );
            return;
        }
    };

    for (campo_nombre, campo_val) in campos_obj {
        if !es_nombre_campo_valido(campo_nombre) {
            res.errores.push(format!(
                "El nombre de campo '{}' es inválido: debe estar en minúsculas snake_case y tener máximo {} caracteres",
                campo_nombre, LIMITE_MAX_LONGITUD_NOMBRE
            ));
            continue;
        }

        let campo_info = match campo_val.as_object() {
            Some(i) => i,
            None => {
                res.errores.push(format!(
                    "La definición del campo '{}' debe ser un objeto JSON",
                    campo_nombre
                ));
                continue;
            }
        };

        let es_lista = campo_info.get("tipo").and_then(Value::as_str) == Some("lista")
            || campo_info.get("tipo").and_then(Value::as_str) == Some("array")
            || campo_info.contains_key("max_items")
            || campo_info.contains_key("campos_item");

        if es_lista {
            let max_items = match campo_info.get("max_items").and_then(Value::as_u64) {
                Some(m) if (1..=LIMITE_MAX_ITEMS_LISTA as u64).contains(&m) => m as usize,
                Some(m) => {
                    res.errores.push(format!(
                        "La lista '{}' supera el límite máximo de items permitido (max_items={}, máximo permitido: {})",
                        campo_nombre, m, LIMITE_MAX_ITEMS_LISTA
                    ));
                    LIMITE_MAX_ITEMS_LISTA
                }
                None => {
                    res.errores.push(format!(
                        "El campo de lista '{}' debe declarar 'max_items' entre 1 y {}",
                        campo_nombre, LIMITE_MAX_ITEMS_LISTA
                    ));
                    LIMITE_MAX_ITEMS_LISTA
                }
            };
            let _ = max_items;

            let mut subcampos = HashSet::new();
            if let Some(sub_obj) = campo_info.get("campos_item").and_then(Value::as_object) {
                for (sub_nom, sub_val) in sub_obj {
                    if !es_nombre_campo_valido(sub_nom) {
                        res.errores.push(format!(
                            "El subcampo '{}' en la lista '{}' es inválido",
                            sub_nom, campo_nombre
                        ));
                        continue;
                    }
                    if let Some(sub_info) = sub_val.as_object() {
                        let sub_max = sub_info.get("max").and_then(Value::as_u64).unwrap_or(80);
                        if sub_max > LIMITE_MAX_LONGITUD_CAMPO as u64 {
                            res.errores.push(format!(
                                "El subcampo '{}.{}' excede el límite de longitud (max={}, máximo: {})",
                                campo_nombre, sub_nom, sub_max, LIMITE_MAX_LONGITUD_CAMPO
                            ));
                        }
                    }
                    subcampos.insert(sub_nom.clone());
                }
            }

            listas.insert(campo_nombre.clone(), subcampos);
            res.campos_declarados.push(campo_nombre.clone());
        } else {
            // Campo simple
            let max = match campo_info.get("max").and_then(Value::as_u64) {
                Some(m) if (1..=LIMITE_MAX_LONGITUD_CAMPO as u64).contains(&m) => m as usize,
                Some(m) => {
                    res.errores.push(format!(
                        "El campo simple '{}' supera el límite máximo de caracteres permitido (max={}, máximo permitido: {})",
                        campo_nombre, m, LIMITE_MAX_LONGITUD_CAMPO
                    ));
                    LIMITE_MAX_LONGITUD_CAMPO
                }
                None => {
                    res.errores.push(format!(
                        "El campo '{}' debe declarar una propiedad 'max' numérica entre 1 y {}",
                        campo_nombre, LIMITE_MAX_LONGITUD_CAMPO
                    ));
                    LIMITE_MAX_LONGITUD_CAMPO
                }
            };
            let _ = max;

            campos_simples.insert(campo_nombre.clone());
            res.campos_declarados.push(campo_nombre.clone());
        }
    }
}

fn validar_seguridad_archivos(
    archivos: &BTreeMap<String, Vec<u8>>,
    modo_repo: bool,
    res: &mut ResultadoValidacion,
) {
    let permite_externos = res.permite_externos.clone();
    let re_url = Regex::new(r#"https?://[a-zA-Z0-9_\-\.:/]+"#).unwrap();

    for (nombre_archivo, contenido) in archivos {
        let texto = match std::str::from_utf8(contenido) {
            Ok(t) => t,
            Err(_) => continue, // Ignorar archivos binarios (imágenes, fuentes, etc.)
        };

        // 1. Prohibir marcadores en archivos JS/TS ejecutables
        let es_js = nombre_archivo.ends_with(".js")
            || nombre_archivo.ends_with(".mjs")
            || nombre_archivo.ends_with(".cjs")
            || nombre_archivo.ends_with(".ts");

        // En modo repo los marcadores en código solo existen en archivos de `campos_en` (escape por contexto en Fiber).
        if es_js && !modo_repo && texto.contains("{{") {
            res.errores.push(format!(
                "Seguridad: se detectó marcador '{{{{' dentro del archivo de código ejecutable '{}'. Los marcadores están estrictamente prohibidos dentro de JavaScript; utilice un archivo config.json o atributos HTML en su lugar",
                nombre_archivo
            ));
        }

        // 2. Si es HTML, revisar etiquetas <script> y candado HTML
        let es_html = nombre_archivo.ends_with(".html") || nombre_archivo.ends_with(".htm");
        if es_html {
            validar_html_seguridad(nombre_archivo, texto, res);
        }

        // 3. Revisar URLs externas (excepto en LICENSE-ATRIBUCION.md donde se esperan enlaces de atribución)
        if nombre_archivo != "LICENSE-ATRIBUCION.md" {
            for m in re_url.find_iter(texto) {
                let url = m.as_str();
                let autorizado = permite_externos.iter().any(|permitido| {
                    if permitido == "*" {
                        true
                    } else if permitido.starts_with("http://") || permitido.starts_with("https://")
                    {
                        url.starts_with(permitido)
                    } else {
                        // Coincidencia de dominio
                        url.contains(permitido)
                    }
                });

                if !autorizado {
                    let detalle = format!("URL '{}' en '{}'", url, nombre_archivo);
                    if !res.recursos_externos_no_autorizados.contains(&detalle) {
                        res.recursos_externos_no_autorizados.push(detalle);
                        res.errores.push(format!(
                            "Recurso externo no autorizado detectado: '{}' en '{}'. Debe declararse en 'permite_externos' de plantilla.json o eliminarse",
                            url, nombre_archivo
                        ));
                    }
                }
            }
        }
    }
}

fn validar_html_seguridad(nombre_archivo: &str, html: &str, res: &mut ResultadoValidacion) {
    let lower = html.to_ascii_lowercase();

    // Detección de marcadores en bloques <script>
    let mut pos = 0;
    while let Some(start_script) = lower[pos..].find("<script") {
        let abs_start = pos + start_script;
        let tag_end = match lower[abs_start..].find('>') {
            Some(i) => abs_start + i + 1,
            None => break,
        };
        let tag_header = &lower[abs_start..tag_end];
        let script_end = match lower[tag_end..].find("</script>") {
            Some(i) => tag_end + i,
            None => html.len(),
        };
        let script_body = &html[tag_end..script_end];

        let es_json = tag_header.contains("type=\"application/json\"")
            || tag_header.contains("type='application/json'");

        if !es_json && script_body.contains("{{") {
            res.errores.push(format!(
                "Seguridad: se detectó marcador '{{{{' dentro de una etiqueta <script> ejecutable en '{}'. Los marcadores deben residir en config.json o en atributos HTML",
                nombre_archivo
            ));
        }

        pos = script_end;
    }

    // Candado HTML: etiquetas prohibidas
    for prohibida in ["<iframe", "<object", "<embed"] {
        if lower.contains(prohibida) {
            res.errores.push(format!(
                "Seguridad (Candado HTML): etiqueta prohibida '{}' detectada en '{}'",
                prohibida, nombre_archivo
            ));
        }
    }

    // Candado HTML: manejadores inline on*
    let re_on_handler = Regex::new(r#"\son[a-z]{3,}\s*="#).unwrap();
    if let Some(m) = re_on_handler.find(&lower) {
        res.errores.push(format!(
            "Seguridad (Candado HTML): manejador de eventos JavaScript inline '{}' detectado en '{}'",
            m.as_str().trim(),
            nombre_archivo
        ));
    }

    // Candado HTML: javascript:
    if lower.contains("javascript:") {
        res.errores.push(format!(
            "Seguridad (Candado HTML): pseudo-protocolo 'javascript:' detectado en '{}'",
            nombre_archivo
        ));
    }
}

fn validar_marcadores_y_correspondencia(
    archivos: &BTreeMap<String, Vec<u8>>,
    campos_simples: &HashSet<String>,
    listas: &BTreeMap<String, HashSet<String>>,
    res: &mut ResultadoValidacion,
) {
    let mut campos_utilizados = HashSet::new();

    for (nombre_archivo, contenido) in archivos {
        // Excluir metadatos del análisis de marcadores
        if nombre_archivo == "plantilla.json" || nombre_archivo == "LICENSE-ATRIBUCION.md" {
            continue;
        }

        let texto = match std::str::from_utf8(contenido) {
            Ok(t) => t,
            Err(_) => continue, // Binarios ignorados
        };

        if !texto.contains("{{") && !texto.contains("}}") {
            continue;
        }

        let mut pila_listas: Vec<String> = Vec::new();
        let mut rest = texto;

        while let Some(start) = rest.find("{{") {
            if rest[start..].starts_with("{{@abre}}") {
                rest = &rest[start + "{{@abre}}".len()..];
                continue;
            }
            if rest[start..].starts_with("{{@sep}}") {
                rest = &rest[start + "{{@sep}}".len()..];
                continue;
            }
            if rest[start..].starts_with("{{@cierra}}") {
                rest = &rest[start + "{{@cierra}}".len()..];
                continue;
            }
            // Verificar si había un '}}' huérfano antes de este '{{'
            if rest[..start].contains("}}") {
                res.errores.push(format!(
                    "Marcador mal formado: delimitador de cierre '}}}}' huérfano en '{}'",
                    nombre_archivo
                ));
            }

            let tail = &rest[start + 2..];
            let end = match tail.find("}}") {
                Some(e) => e,
                None => {
                    res.errores.push(format!(
                        "Marcador mal formado: delimitador de apertura '{{{{' sin cierre '}}}}' en '{}'",
                        nombre_archivo
                    ));
                    break;
                }
            };

            let tag = tail[..end].trim();

            if tag.is_empty() {
                res.errores.push(format!(
                    "Marcador vacío '{{{{}}}}' no permitido en '{}'",
                    nombre_archivo
                ));
            } else if let Some(nombre_lista) = tag.strip_prefix('#') {
                // Apertura de lista: {{#nombre_lista}}
                let nombre_lista = nombre_lista.trim();
                if !es_nombre_campo_valido(nombre_lista) {
                    res.errores.push(format!(
                        "Nombre de lista inválido en '{{{{#{}}}}}' en '{}'",
                        nombre_lista, nombre_archivo
                    ));
                } else if !listas.contains_key(nombre_lista) {
                    res.errores.push(format!(
                        "Marcador de lista '{{{{#{}}}}}' en '{}' no está declarado como lista en plantilla.json",
                        nombre_lista, nombre_archivo
                    ));
                    res.marcadores_no_declarados
                        .push(format!("#{}", nombre_lista));
                } else {
                    campos_utilizados.insert(nombre_lista.to_string());
                    pila_listas.push(nombre_lista.to_string());
                }
            } else if let Some(nombre_lista) = tag.strip_prefix('/') {
                // Cierre de lista: {{/nombre_lista}}
                let nombre_lista = nombre_lista.trim();
                match pila_listas.pop() {
                    Some(abierta) if abierta == nombre_lista => {
                        // Cierre correcto
                    }
                    Some(abierta) => {
                        res.errores.push(format!(
                            "Desbalance de lista en '{}': se esperaba cerrar '{{{{/{}}}}}' pero se encontró '{{{{/{}}}}}'",
                            abierta, nombre_lista, nombre_archivo
                        ));
                    }
                    None => {
                        res.errores.push(format!(
                            "Cierre de lista inesperado '{{{{/{}}}}}' sin bloque abierto en '{}'",
                            nombre_lista, nombre_archivo
                        ));
                    }
                }
            } else {
                // Marcador simple: {{campo}} o {{subcampo}}
                let nombre_campo = tag;
                if nombre_campo == "." {
                    // Marcador de elemento primitivo dentro de lista
                    if pila_listas.is_empty() {
                        res.errores.push(format!(
                            "Marcador '{{{{.}}}}' fuera de un bloque de lista en '{}'",
                            nombre_archivo
                        ));
                    }
                } else if !es_nombre_campo_valido(nombre_campo) {
                    res.errores.push(format!(
                        "Nombre de marcador inválido '{{{{{}}}}}' en '{}'",
                        nombre_campo, nombre_archivo
                    ));
                } else {
                    // Verificar si pertenece a la lista actual o es un campo simple
                    let en_subcampos = pila_listas
                        .last()
                        .and_then(|l| listas.get(l))
                        .is_some_and(|subs| subs.is_empty() || subs.contains(nombre_campo));

                    let en_campos_simples = campos_simples.contains(nombre_campo);

                    if en_subcampos {
                        // Marcador válido dentro de la lista
                    } else if en_campos_simples {
                        campos_utilizados.insert(nombre_campo.to_string());
                    } else {
                        res.errores.push(format!(
                            "Marcador '{{{{{}}}}}' en '{}' no está declarado en plantilla.json",
                            nombre_campo, nombre_archivo
                        ));
                        res.marcadores_no_declarados.push(nombre_campo.to_string());
                    }
                }
            }

            rest = &tail[end + 2..];
        }

        // Revisar si quedaron '}}' restantes después del último '{{'
        if rest.contains("}}") {
            res.errores.push(format!(
                "Marcador mal formado: delimitador de cierre '}}}}' huérfano al final de '{}'",
                nombre_archivo
            ));
        }

        // Verificar que todas las listas abiertas hayan sido cerradas
        while let Some(sin_cerrar) = pila_listas.pop() {
            res.errores.push(format!(
                "Bloque de lista '{{{{#{}}}}}' sin cerrar en '{}'",
                sin_cerrar, nombre_archivo
            ));
        }
    }

    res.campos_usados = campos_utilizados.iter().cloned().collect();
    res.campos_usados.sort();

    // Comprobar que cada campo declarado en plantilla.json fue utilizado
    for campo_declarado in &res.campos_declarados {
        if !campos_utilizados.contains(campo_declarado) {
            res.campos_no_usados.push(campo_declarado.clone());
            res.errores.push(format!(
                "El campo '{}' declarado en plantilla.json no fue utilizado en ningún archivo de la plantilla",
                campo_declarado
            ));
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || args[1] == "--help" || args[1] == "-h" {
        println!("Herramienta de validación técnica de plantillas Weir / Fiber");
        println!("Uso: cargo run -p fiber --example validar_plantilla -- <ruta-al-zip>");
        println!("\nComprueba:");
        println!("  1. Rutas seguras y protección anti-zip slip.");
        println!("  2. Límites de capacidad (máximo 64 archivos, 1 MB descomprimido).");
        println!("  3. Presencia y reconocimiento de licencia (MIT, Apache-2.0, BSD, ISC).");
        println!("  4. Ausencia de recursos externos http(s) fuera de 'permite_externos'.");
        println!("  5. Ausencia de marcadores dentro de código ejecutable (.js o <script>).");
        println!("  6. Marcadores bien formados y correspondencia biyectiva con plantilla.json.");
        std::process::exit(1);
    }

    let ruta = PathBuf::from(&args[1]);
    let resultado = validar_archivo_zip(&ruta);
    resultado.imprimir_informe();

    if resultado.es_valido() {
        std::process::exit(0);
    } else {
        std::process::exit(1);
    }
}
