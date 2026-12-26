//! Teléfonos vinculados. El token solo se entrega una vez y en disco queda su huella.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Tiempo para escanear el código mostrado en la Mac.
pub const VIGENCIA_CODIGO: Duration = Duration::from_secs(3 * 60);
/// Tiempo para aprobar en la Mac un teléfono que ya escaneó.
const VIGENCIA_SOLICITUD: Duration = Duration::from_secs(5 * 60);
const MAX_NOMBRE: usize = 60;
const MAX_TELEFONOS: usize = 10;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Telefono {
    pub id: String,
    pub nombre: String,
    huella: String,
    pub vinculado_en: u64,
    pub visto_en: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origen: Option<String>,
}

struct Solicitud { telefono: Telefono, vence: Instant }

/// Lo que ve la Mac. No incluye tokens ni huellas.
#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct TelefonoVisible {
    pub id: String,
    pub nombre: String,
    pub vinculado_en: u64,
    pub visto_en: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origen: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct SolicitudVisible { pub id: String, pub nombre: String, pub comprobacion: String }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Acceso { Permitido, Pendiente, Denegado }

pub struct Dispositivos {
    ruta: PathBuf,
    telefonos: Vec<Telefono>,
    codigo: Option<(String, Instant)>,
    solicitud: Option<Solicitud>,
}

pub struct Vinculacion { pub token: String, pub comprobacion: String }

fn ahora() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }
fn huella(texto: &str) -> String { Sha256::digest(texto.as_bytes()).iter().map(|b| format!("{b:02x}")).collect() }
/// 244 bits aleatorios del sistema.
fn secreto() -> String { format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple()) }

/// Cuatro cifras que muestran el teléfono y la Mac para confirmar que se trata del mismo aparato.
fn comprobacion(huella: &str) -> String {
    format!("{:04}", u32::from_str_radix(&huella[..6], 16).unwrap_or_default() % 10_000)
}

fn nombre_limpio(nombre: &str) -> String {
    let n: String = nombre.chars().filter(|c| !c.is_control()).take(MAX_NOMBRE).collect();
    if n.trim().is_empty() { "iPhone".into() } else { n.trim().into() }
}

impl Dispositivos {
    pub fn abrir(ruta: &Path) -> Result<Self, String> {
        let telefonos = match std::fs::read(ruta) {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| "El registro de teléfonos está dañado.".to_owned())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => vec![],
            Err(e) => return Err(format!("No se pudo leer el registro de teléfonos: {e}")),
        };
        Ok(Self { ruta: ruta.into(), telefonos, codigo: None, solicitud: None })
    }

    /// Reemplaza el código anterior. Sirve una sola vez.
    pub fn crear_codigo(&mut self) -> String {
        // Unos 90 bits: suficiente para un código de un solo uso que vence en minutos y cabe en el QR.
        let codigo = uuid::Uuid::new_v4().simple().to_string()[..24].to_owned();
        self.codigo = Some((huella(&codigo), Instant::now() + VIGENCIA_CODIGO));
        codigo
    }

    pub fn olvidar_codigo(&mut self) { self.codigo = None; }

    pub fn canjear(&mut self, codigo: &str, nombre: &str) -> Option<Vinculacion> {
        self.caducar();
        if self.codigo.as_ref()?.0 != huella(codigo) { return None; }
        self.codigo = None;
        let token = secreto();
        let h = huella(&token);
        let comprobacion = comprobacion(&h);
        let telefono = Telefono { id: uuid::Uuid::new_v4().to_string(), nombre: nombre_limpio(nombre), huella: h, vinculado_en: ahora(), visto_en: ahora(), origen: None };
        self.solicitud = Some(Solicitud { telefono, vence: Instant::now() + VIGENCIA_SOLICITUD });
        Some(Vinculacion { token, comprobacion })
    }

    /// Vincula un teléfono directamente (por ejemplo, con la misma cuenta de GitHub) sin pasar por aprobación.
    pub fn vincular_directo(&mut self, nombre: &str, origen: &str) -> Result<(String, String), String> {
        self.caducar();
        if self.telefonos.len() >= MAX_TELEFONOS { return Err("Quitá un teléfono antes de vincular otro.".into()); }
        let token = secreto();
        let limpio = nombre_limpio(nombre);
        let ahora_s = ahora();
        let telefono = Telefono {
            id: uuid::Uuid::new_v4().to_string(),
            nombre: limpio.clone(),
            huella: huella(&token),
            vinculado_en: ahora_s,
            visto_en: ahora_s,
            origen: Some(origen.into()),
        };
        let nuevos: Vec<_> = self.telefonos.iter().cloned().chain(std::iter::once(telefono)).collect();
        self.guardar(&nuevos)?;
        self.telefonos = nuevos;
        Ok((token, limpio))
    }

    pub fn aprobar(&mut self, id: &str) -> Result<(), String> {
        self.caducar();
        if self.solicitud.as_ref().is_none_or(|s| s.telefono.id != id) {
            return Err("La solicitud venció. Generá otro código.".into());
        }
        if self.telefonos.len() >= MAX_TELEFONOS { return Err("Quitá un teléfono antes de vincular otro.".into()); }
        let nuevos: Vec<_> = self.telefonos.iter().cloned().chain(self.solicitud.as_ref().map(|s| s.telefono.clone())).collect();
        self.guardar(&nuevos)?;
        self.telefonos = nuevos;
        self.solicitud = None;
        Ok(())
    }

    pub fn rechazar(&mut self, id: &str) {
        if self.solicitud.as_ref().is_some_and(|s| s.telefono.id == id) { self.solicitud = None; }
    }

    pub fn quitar(&mut self, id: &str) -> Result<(), String> {
        let nuevos: Vec<_> = self.telefonos.iter().filter(|t| t.id != id).cloned().collect();
        self.guardar(&nuevos)?;
        self.telefonos = nuevos;
        Ok(())
    }

    /// El propio teléfono se desvincula.
    pub fn quitar_por_token(&mut self, token: &str) -> Result<(), String> {
        let h = huella(token);
        let Some(id) = self.telefonos.iter().find(|t| t.huella == h).map(|t| t.id.clone()) else { return Ok(()) };
        self.quitar(&id)
    }

    pub fn acceso(&mut self, token: &str) -> Acceso {
        self.caducar();
        let h = huella(token);
        if let Some(t) = self.telefonos.iter_mut().find(|t| t.huella == h) {
            t.visto_en = ahora();
            return Acceso::Permitido;
        }
        if self.solicitud.as_ref().is_some_and(|s| s.telefono.huella == h) { Acceso::Pendiente } else { Acceso::Denegado }
    }

    /// La puerta solo se abre si hay alguien que la pueda usar.
    pub fn necesita_puerta(&mut self) -> bool {
        self.caducar();
        !self.telefonos.is_empty() || self.codigo.is_some() || self.solicitud.is_some()
    }

    pub fn codigo_vigente(&mut self) -> Option<u64> {
        self.caducar();
        self.codigo.as_ref().map(|(_, v)| v.saturating_duration_since(Instant::now()).as_secs())
    }

    pub fn telefonos(&self) -> Vec<TelefonoVisible> {
        self.telefonos.iter().map(|t| TelefonoVisible {
            id: t.id.clone(), nombre: t.nombre.clone(), vinculado_en: t.vinculado_en, visto_en: t.visto_en, origen: t.origen.clone(),
        }).collect()
    }

    pub fn solicitud(&mut self) -> Option<SolicitudVisible> {
        self.caducar();
        self.solicitud.as_ref().map(|s| SolicitudVisible {
            id: s.telefono.id.clone(), nombre: s.telefono.nombre.clone(), comprobacion: comprobacion(&s.telefono.huella),
        })
    }

    fn caducar(&mut self) {
        let t = Instant::now();
        if self.codigo.as_ref().is_some_and(|(_, v)| *v <= t) { self.codigo = None; }
        if self.solicitud.as_ref().is_some_and(|s| s.vence <= t) { self.solicitud = None; }
    }

    fn guardar(&self, telefonos: &[Telefono]) -> Result<(), String> {
        let fallo = |e: std::io::Error| format!("No se pudo guardar el registro de teléfonos: {e}");
        if let Some(d) = self.ruta.parent() { std::fs::create_dir_all(d).map_err(fallo)?; }
        let temporal = self.ruta.with_extension("tmp");
        let mut opciones = std::fs::OpenOptions::new();
        opciones.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
        let mut archivo = opciones.open(&temporal).map_err(fallo)?;
        std::io::Write::write_all(&mut archivo, &serde_json::to_vec(telefonos).map_err(|e| e.to_string())?).map_err(fallo)?;
        archivo.sync_all().map_err(fallo)?;
        std::fs::rename(temporal, &self.ruta).map_err(fallo)
    }

    #[cfg(test)]
    fn vencer(&mut self) {
        let t = Instant::now();
        if let Some(c) = &mut self.codigo { c.1 = t; }
        if let Some(s) = &mut self.solicitud { s.vence = t; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nuevo() -> (tempfile::TempDir, Dispositivos) {
        let d = tempfile::tempdir().unwrap();
        let r = Dispositivos::abrir(&d.path().join("movil/telefonos.json")).unwrap();
        (d, r)
    }

    #[test]
    fn el_codigo_sirve_una_vez_y_el_token_espera_aprobacion() {
        let (d, mut r) = nuevo();
        assert!(!r.necesita_puerta());
        let codigo = r.crear_codigo();
        assert!(r.canjear("otro", "x").is_none());
        let v = r.canjear(&codigo, "  iPhone de Jared\u{7}  ").unwrap();
        assert!(r.canjear(&codigo, "copia").is_none());
        assert_eq!(r.acceso(&v.token), Acceso::Pendiente);
        let s = r.solicitud().unwrap();
        assert_eq!((s.nombre.as_str(), &s.comprobacion), ("iPhone de Jared", &v.comprobacion));
        assert!(r.aprobar("otro").is_err());
        r.aprobar(&s.id).unwrap();
        assert_eq!(r.acceso(&v.token), Acceso::Permitido);

        let ruta = d.path().join("movil/telefonos.json");
        assert!(!std::fs::read_to_string(&ruta).unwrap().contains(&v.token));
        #[cfg(unix)]
        assert_eq!(std::os::unix::fs::PermissionsExt::mode(&std::fs::metadata(&ruta).unwrap().permissions()) & 0o777, 0o600);
        let mut otra = Dispositivos::abrir(&ruta).unwrap();
        assert_eq!(otra.acceso(&v.token), Acceso::Permitido);
        otra.quitar(&s.id).unwrap();
        assert_eq!(otra.acceso(&v.token), Acceso::Denegado);
        assert!(!Dispositivos::abrir(&ruta).unwrap().necesita_puerta());
    }

    #[test]
    fn codigo_y_solicitud_vencen_y_rechazar_anula_el_token() {
        let (_d, mut r) = nuevo();
        let codigo = r.crear_codigo();
        r.vencer();
        assert!(r.canjear(&codigo, "x").is_none());
        let codigo = r.crear_codigo();
        let v = r.canjear(&codigo, "x").unwrap();
        let id = r.solicitud().unwrap().id;
        r.rechazar(&id);
        assert_eq!(r.acceso(&v.token), Acceso::Denegado);
        let codigo = r.crear_codigo();
        let v = r.canjear(&codigo, "x").unwrap();
        let id = r.solicitud().unwrap().id;
        r.vencer();
        assert!(r.aprobar(&id).is_err());
        assert_eq!(r.acceso(&v.token), Acceso::Denegado);
        assert!(!r.necesita_puerta());
    }

    #[test]
    fn un_registro_danado_no_se_reemplaza_en_silencio() {
        let d = tempfile::tempdir().unwrap();
        let ruta = d.path().join("t.json");
        std::fs::write(&ruta, "{").unwrap();
        assert!(Dispositivos::abrir(&ruta).is_err());
        assert_eq!(std::fs::read_to_string(ruta).unwrap(), "{");
    }
}
