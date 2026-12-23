#[cfg(any(target_os = "macos", target_os = "linux"))]
use crate::archivo_unix::Carpeta;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[cfg(not(any(target_os = "macos", target_os = "linux")))]
use std::{
    fs,
    io::{Read, Write},
};
use uuid::Uuid;

const MAX: usize = 256 * 1024;
pub(crate) const ESCRITURA_INCIERTA: &str = "No se pudo confirmar la escritura.";
pub const VIGENCIA: i64 = 7 * 24 * 60 * 60 * 1000;

pub trait Cambio {
    fn ejecutar(&self) -> Result<(), String>;
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Archivo {
    pub destino: PathBuf,
    pub contenido: String,
    pub anterior: Option<String>,
    pub huella_anterior: Option<String>,
    #[serde(default)]
    identidad_carpeta: Option<(u64, u64)>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Solicitud {
    pub id: String,
    pub automatizacion_id: String,
    pub corrida_id: String,
    pub ruta: String,
    pub fecha: i64,
    pub accion: Archivo,
    pub huella: String,
}

impl Solicitud {
    pub fn nueva(c: &crate::Corrida, ruta: String, fecha: i64, accion: Archivo) -> Self {
        let huella = huella(&serde_json::to_vec(&accion).unwrap());
        Self {
            id: Uuid::new_v4().to_string(),
            automatizacion_id: c.automatizacion_id.clone(),
            corrida_id: c.id.clone(),
            ruta,
            fecha,
            accion,
            huella,
        }
    }
    pub fn coincide(&self, valor: &str) -> bool {
        self.huella == valor && huella(&serde_json::to_vec(&self.accion).unwrap()) == valor
    }
}

pub(crate) fn contiene_texto_invisible(texto: &str) -> bool {
    texto.chars().any(|c| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}'))
}

pub fn validar_nombre_archivo(nombre: &str) -> Result<(), String> {
    let base = nombre
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    let reservado = matches!(
        base.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || (base.len() == 4
        && (base.starts_with("COM") || base.starts_with("LPT"))
        && base.as_bytes()[3].is_ascii_digit());
    if nombre.is_empty()
        || nombre.starts_with('.')
        || nombre.contains("..")
        || nombre.ends_with([' ', '.'])
        || nombre.contains(['/', '\\', ':', '<', '>', '|', '?', '*', '"'])
        || nombre.chars().any(char::is_control)
        || contiene_texto_invisible(nombre)
        || reservado
        || nombre.len() > 255
    {
        return Err("El nombre del archivo no es válido.".into());
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn comprobar_carpeta(carpeta: &Path) -> Result<(), String> {
    if !carpeta.is_absolute()
        || carpeta
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return Err("Elegí una carpeta fija existente.".into());
    }
    for padre in carpeta.ancestors() {
        if !fs::symlink_metadata(padre).is_ok_and(|m| m.is_dir() && !m.file_type().is_symlink()) {
            return Err("La carpeta cambió o contiene un enlace.".into());
        }
    }
    Ok(())
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn leer_actual(destino: &Path) -> Result<Option<String>, String> {
    match fs::symlink_metadata(destino) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Ok(m) if m.is_file() && !m.file_type().is_symlink() => {
            let mut contenido = String::new();
            fs::File::open(destino)
                .and_then(|f| f.take((MAX + 1) as u64).read_to_string(&mut contenido))
                .map_err(|_| "No se pudo leer el archivo actual.")?;
            if contenido.len() > MAX {
                return Err("El archivo supera los 256 KB.".into());
            }
            Ok(Some(contenido))
        }
        _ => Err("El destino no es un archivo normal.".into()),
    }
}

impl Archivo {
    pub fn preparar(
        carpeta: &Path,
        nombre: &str,
        contenido: String,
        reemplazar: bool,
    ) -> Result<Self, String> {
        validar_nombre_archivo(nombre)?;
        if contenido.len() > MAX {
            return Err("El contenido supera los 256 KB.".into());
        }
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        let (destino, anterior, identidad_carpeta) = {
            let dir = Carpeta::abrir(carpeta)?;
            let real =
                std::fs::canonicalize(carpeta).map_err(|_| "No se pudo consultar la carpeta.")?;
            let identidad = dir.identidad()?;
            if Carpeta::abrir(&real)?.identidad()? != identidad {
                return Err("La carpeta cambió.".into());
            }
            let anterior = dir.leer(nombre, MAX)?.map(|(contenido, _)| contenido);
            (real.join(nombre), anterior, Some(identidad))
        };
        #[cfg(not(any(target_os = "macos", target_os = "linux")))]
        let (destino, anterior, identidad_carpeta) = {
            comprobar_carpeta(carpeta)?;
            let destino = fs::canonicalize(carpeta)
                .map_err(|_| "No se pudo consultar la carpeta.")?
                .join(nombre);
            (destino.clone(), leer_actual(&destino)?, None)
        };
        if anterior.is_some() && !reemplazar {
            return Err("El archivo ya existe.".into());
        }
        let huella_anterior = anterior.as_ref().map(|s| huella(s.as_bytes()));
        Ok(Self {
            destino,
            contenido,
            anterior,
            huella_anterior,
            identidad_carpeta,
        })
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    fn verificar(&self) -> Result<(), String> {
        let carpeta = self.destino.parent().ok_or("Falta la carpeta.")?;
        comprobar_carpeta(carpeta)?;
        validar_nombre_archivo(
            self.destino
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(""),
        )?;
        if leer_actual(&self.destino)?
            .as_ref()
            .map(|s| huella(s.as_bytes()))
            != self.huella_anterior
        {
            return Err("El archivo cambió desde que pedimos tu aprobación.".into());
        }
        Ok(())
    }
}

impl Cambio for Archivo {
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    fn ejecutar(&self) -> Result<(), String> {
        let carpeta = self.destino.parent().ok_or("Falta la carpeta.")?;
        let nombre = self
            .destino
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        validar_nombre_archivo(nombre)?;
        let dir = Carpeta::abrir(carpeta)?;
        let verificar = || {
            let actual = Carpeta::abrir(carpeta)?;
            if Some(actual.identidad()?) != self.identidad_carpeta
                || dir.identidad()? != actual.identidad()?
            {
                return Err("La carpeta cambió desde que pedimos tu aprobación.".into());
            }
            let archivo = actual.leer(nombre, MAX)?;
            if archivo.as_ref().map(|(texto, _)| huella(texto.as_bytes())) != self.huella_anterior {
                return Err("El archivo cambió desde que pedimos tu aprobación.".into());
            }
            Ok(archivo.map(|(_, modo)| modo))
        };
        verificar()?;
        dir.escribir(nombre, &self.contenido, self.anterior.is_some(), verificar)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    fn ejecutar(&self) -> Result<(), String> {
        self.verificar()?;
        let carpeta = self.destino.parent().unwrap();
        let temporal = carpeta.join(format!(".{}.tmp", Uuid::new_v4()));
        let resultado = (|| {
            let mut opciones = fs::OpenOptions::new();
            opciones.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
            let mut archivo = opciones
                .open(&temporal)
                .map_err(|_| "No se pudo preparar el archivo.")?;
            archivo
                .write_all(self.contenido.as_bytes())
                .and_then(|_| archivo.sync_all())
                .map_err(|_| "No se pudo guardar el archivo.")?;
            self.verificar()?;
            if self.anterior.is_some() {
                fs::rename(&temporal, &self.destino)
            } else {
                fs::hard_link(&temporal, &self.destino)
            }
            .map_err(|_| "No se pudo escribir el archivo.")?;
            Ok(())
        })();
        let _ = fs::remove_file(temporal);
        resultado
    }
}

pub fn huella(bytes: &[u8]) -> String {
    // SHA-256 (FIPS 180-4), sin dependencias adicionales.
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h = [
        0x6a09e667u32,
        0xbb67ae85,
        0x3c6ef372,
        0xa54ff53a,
        0x510e527f,
        0x9b05688c,
        0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut datos = bytes.to_vec();
    datos.push(128);
    while datos.len() % 64 != 56 {
        datos.push(0);
    }
    datos.extend_from_slice(&(bytes.len() as u64 * 8).to_be_bytes());
    for bloque in datos.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, b) in bloque.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes(b.try_into().unwrap());
        }
        for i in 16..64 {
            let a = w[i - 15];
            let b = w[i - 2];
            w[i] = w[i - 16]
                .wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ (a >> 3))
                .wrapping_add(w[i - 7])
                .wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ (b >> 10));
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut j] = h;
        for i in 0..64 {
            let t = j
                .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let u = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
                .wrapping_add((a & b) ^ (a & c) ^ (b & c));
            j = g;
            g = f;
            f = e;
            e = d.wrapping_add(t);
            d = c;
            c = b;
            b = a;
            a = t.wrapping_add(u);
        }
        for (x, y) in h.iter_mut().zip([a, b, c, d, e, f, g, j]) {
            *x = x.wrapping_add(y);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}
