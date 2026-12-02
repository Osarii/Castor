//! Guardia de seguridad para la API loopback de Fiber (port de `server/security.mjs`).
//! Allowlist de Host y Origin, cookie `orch_cid`, token CSRF HMAC-SHA256 y código de operador.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

type HmacSha256 = Hmac<Sha256>;

pub const MAX_BODY_BYTES: usize = 16 * 1024;
pub const CSRF_HEADER: &str = "x-orchestor-csrf";
pub const COOKIE_NAME: &str = "orch_cid";
pub const LOCAL_OPERATOR_BYPASS_ENV: &str = "ORCHESTOR_LOCAL_NO_OPERATOR_CODE";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApiError {
    pub status: u16,
    pub code: &'static str,
    pub message: String,
}

impl ApiError {
    pub fn new(status: u16, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
        }
    }
}

pub fn es_loopback_addr(addr: &str) -> bool {
    matches!(addr, "127.0.0.1" | "::1" | "localhost")
}

/// Evalúa `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` exigiendo estrictamente dirección loopback.
pub fn evaluar_bypass_operador(valor: Option<&str>, bind_addr: &str) -> Result<bool, String> {
    match valor {
        None | Some("") => Ok(false),
        Some("1") => {
            if !es_loopback_addr(bind_addr) {
                return Err("ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK".into());
            }
            Ok(true)
        }
        Some(_) => Err("ORCHESTOR_LOCAL_NO_OPERATOR_CODE_INVALID".into()),
    }
}

/// Valida o genera un código de operador con formato `XXXX-XXXX` y al menos 4 caracteres distintos.
pub fn validar_codigo_operador(codigo: &str) -> Result<String, String> {
    let norm = codigo.trim().to_ascii_uppercase();
    let bytes = norm.as_bytes();
    let formato_ok = bytes.len() == 9
        && bytes[4] == b'-'
        && bytes[..4].iter().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
        && bytes[5..].iter().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
    let distintos: HashSet<char> = norm.chars().filter(|&c| c != '-').collect();
    if !formato_ok || distintos.len() < 4 {
        return Err("ORCHESTOR_OPERATOR_CODE_INVALID".into());
    }
    Ok(norm)
}

pub fn generar_codigo_operador() -> String {
    const ALFABETO: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut rnd = [0u8; 8];
    rand::thread_rng().fill_bytes(&mut rnd);
    let chars: String = rnd
        .iter()
        .map(|b| ALFABETO[(*b as usize) % ALFABETO.len()] as char)
        .collect();
    format!("{}-{}", &chars[..4], &chars[4..])
}

pub fn parsear_cookies(cabecera: Option<&str>) -> HashMap<String, String> {
    let mut mapa = HashMap::new();
    if let Some(raw) = cabecera {
        for parte in raw.split(';') {
            if let Some((k, v)) = parte.split_once('=') {
                mapa.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    mapa
}

fn cid_valido(cid: &str) -> bool {
    cid.len() == 43
        && cid
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub struct Guard {
    allowed_origins: HashSet<String>,
    allowed_hosts: HashSet<String>,
    secret: [u8; 32],
    pairing_code: String,
    operator_bypass: bool,
    paired: HashSet<String>,
    attempts: HashMap<String, Vec<Instant>>,
    failures: Vec<Instant>,
}

impl Guard {
    pub fn nuevo(
        allowed_origins: Vec<String>,
        pairing_code: String,
        operator_bypass: bool,
    ) -> Result<Self, String> {
        let mut origins = HashSet::new();
        let mut hosts = HashSet::new();
        for o in allowed_origins {
            let sin_proto = o
                .strip_prefix("http://")
                .or_else(|| o.strip_prefix("https://"))
                .ok_or_else(|| format!("ORIGEN_INVALIDO: {o}"))?;
            let host = sin_proto.split('/').next().unwrap_or("");
            let hostname = host.split(':').next().unwrap_or("");
            if operator_bypass && !es_loopback_addr(hostname) {
                return Err("ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK".into());
            }
            hosts.insert(host.to_string());
            origins.insert(o);
        }
        let mut secret = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut secret);
        Ok(Self {
            allowed_origins: origins,
            allowed_hosts: hosts,
            secret,
            pairing_code,
            operator_bypass,
            paired: HashSet::new(),
            attempts: HashMap::new(),
            failures: Vec::new(),
        })
    }

    pub fn operator_auth(&self) -> &'static str {
        if self.operator_bypass {
            "DISABLED_LOCAL"
        } else {
            "PAIRING_CODE"
        }
    }

    pub fn csrf_for(&self, cid: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("HMAC acepta 32 bytes");
        mac.update(format!("orchestor.csrf/v1\n{cid}").as_bytes());
        URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
    }

    pub fn check_request(&self, host: Option<&str>, origin: Option<&str>) -> Result<(), ApiError> {
        let h = host.unwrap_or("");
        if !self.allowed_hosts.contains(h) {
            return Err(ApiError::new(421, "HOST_REJECTED", "Host no permitido."));
        }
        if let Some(o) = origin {
            if !self.allowed_origins.contains(o) {
                return Err(ApiError::new(403, "ORIGIN_REJECTED", "Origen no permitido."));
            }
        }
        Ok(())
    }

    pub fn client_from_cookie(&self, cookie_header: Option<&str>) -> Option<String> {
        let map = parsear_cookies(cookie_header);
        map.get(COOKIE_NAME)
            .filter(|c| self.cid_emitido(c))
            .cloned()
    }

    fn cid_emitido(&self, cid: &str) -> bool {
        if !cid_valido(cid) { return false; }
        let Ok(bytes) = URL_SAFE_NO_PAD.decode(cid) else { return false; };
        if bytes.len() != 32 { return false; }
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("Clave HMAC");
        mac.update(b"orchestor.cid/v1\n");
        mac.update(&bytes[..16]);
        mac.verify_truncated_left(&bytes[16..]).is_ok()
    }

    /// Emite (o conserva) `orch_cid` y devuelve `(cid, set_cookie_opt, csrf, paired)`.
    pub fn bootstrap(
        &self,
        cookie_header: Option<&str>,
    ) -> (String, Option<String>, String, bool) {
        if let Some(cid) = self.client_from_cookie(cookie_header) {
            let csrf = self.csrf_for(&cid);
            let paired = self.operator_bypass || self.paired.contains(&cid);
            return (cid, None, csrf, paired);
        }
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes[..16]);
        // La firma acredita emisión sin mantener una tabla ilimitada de clientes.
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("Clave HMAC");
        mac.update(b"orchestor.cid/v1\n");
        mac.update(&bytes[..16]);
        bytes[16..].copy_from_slice(&mac.finalize().into_bytes()[..16]);
        let cid = URL_SAFE_NO_PAD.encode(bytes);
        let set_cookie = format!("{COOKIE_NAME}={cid}; Path=/api; HttpOnly; SameSite=Strict");
        let csrf = self.csrf_for(&cid);
        let paired = self.operator_bypass;
        (cid, Some(set_cookie), csrf, paired)
    }

    pub fn require_mutation(
        &self,
        origin: Option<&str>,
        cookie_header: Option<&str>,
        csrf_header: Option<&str>,
        content_type: Option<&str>,
    ) -> Result<String, ApiError> {
        if !self.allowed_origins.contains(origin.unwrap_or("")) {
            return Err(ApiError::new(
                403,
                "ORIGIN_REQUIRED",
                "Las mutaciones exigen un origen permitido.",
            ));
        }
        let cid = self.client_from_cookie(cookie_header).ok_or_else(|| {
            ApiError::new(
                401,
                "CLIENT_REQUIRED",
                "Recarga la página para iniciar el cliente local.",
            )
        })?;
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("Clave HMAC");
        mac.update(format!("orchestor.csrf/v1\n{cid}").as_bytes());
        let firma = URL_SAFE_NO_PAD.decode(csrf_header.unwrap_or("")).unwrap_or_default();
        if mac.verify_slice(&firma).is_err() {
            return Err(ApiError::new(
                403,
                "CSRF_REJECTED",
                "Token CSRF inválido. Recarga la página.",
            ));
        }
        let ct = content_type.unwrap_or("").to_ascii_lowercase();
        if !ct.starts_with("application/json") {
            return Err(ApiError::new(
                415,
                "JSON_REQUIRED",
                "Se requiere application/json.",
            ));
        }
        Ok(cid)
    }

    pub fn require_operator(&self, cid: &str) -> Result<(), ApiError> {
        if self.operator_bypass || self.paired.contains(cid) {
            return Ok(());
        }
        Err(ApiError::new(
            403,
            "PAIRING_REQUIRED",
            "Esta acción exige el código de operador.",
        ))
    }

    pub fn pair(&mut self, cid: &str, code: &str) -> Result<(), ApiError> {
        if !self.cid_emitido(cid) {
            return Err(ApiError::new(401, "CLIENT_REQUIRED", "Cliente requerido."));
        }
        let ahora = Instant::now();
        self.attempts.retain(|_, ts| ts.iter().any(|t| ahora.duration_since(*t) < Duration::from_secs(60)));
        let ventana = Duration::from_secs(60);
        self.failures.retain(|t| ahora.duration_since(*t) < ventana);
        let intentos = self.attempts.entry(cid.to_string()).or_default();
        intentos.retain(|t| ahora.duration_since(*t) < ventana);

        if intentos.len() >= 5 || self.failures.len() >= 20 {
            return Err(ApiError::new(
                429,
                "PAIRING_RATE_LIMIT",
                "Demasiados intentos. Espera un minuto.",
            ));
        }
        intentos.push(ahora);

        let mut esperado = HmacSha256::new_from_slice(&self.secret).expect("Clave HMAC");
        esperado.update(self.pairing_code.as_bytes());
        let mut recibido = HmacSha256::new_from_slice(&self.secret).expect("Clave HMAC");
        recibido.update(code.trim().to_ascii_uppercase().as_bytes());
        if recibido.verify_slice(&esperado.finalize().into_bytes()).is_err() {
            self.failures.push(ahora);
            return Err(ApiError::new(
                403,
                "PAIRING_INVALID",
                "Código de operador incorrecto.",
            ));
        }
        self.paired.insert(cid.to_string());
        self.attempts.remove(cid);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cookie_debe_estar_firmada_por_este_servidor() {
        let g = Guard::nuevo(vec![], "ABCD-EFGH".into(), false).unwrap();
        assert!(g.client_from_cookie(Some(&format!("{COOKIE_NAME}={}", "a".repeat(43)))).is_none());
        let (cid, _, _, _) = g.bootstrap(None);
        assert!(g.client_from_cookie(Some(&format!("{COOKIE_NAME}={cid}"))).is_some());
        let otro = Guard::nuevo(vec![], "ABCD-EFGH".into(), false).unwrap();
        assert!(otro.client_from_cookie(Some(&format!("{COOKIE_NAME}={cid}"))).is_none());
    }

    #[test]
    fn bypass_solo_se_permite_en_loopback() {
        assert!(evaluar_bypass_operador(Some("1"), "127.0.0.1").unwrap());
        assert!(evaluar_bypass_operador(Some("1"), "0.0.0.0").is_err());
        assert!(evaluar_bypass_operador(Some("true"), "127.0.0.1").is_err());
    }

    #[test]
    fn bootstrap_csrf_y_pairing_funcionan_y_rechazan_sin_csrf() {
        let codigo = validar_codigo_operador("ABCD-EFGH").unwrap();
        let mut g = Guard::nuevo(vec!["http://127.0.0.1:4327".into()], codigo, false).unwrap();

        let (cid, set_cookie, csrf, paired) = g.bootstrap(None);
        let set_cookie = set_cookie.unwrap();
        assert!(set_cookie.contains("; HttpOnly"));
        assert!(set_cookie.contains("; SameSite=Strict"));
        assert!(!paired);

        let cookie = format!("{COOKIE_NAME}={cid}");
        assert_eq!(
            g.require_mutation(
                Some("http://127.0.0.1:4327"),
                Some(&cookie),
                None,
                Some("application/json"),
            )
            .unwrap_err()
            .status,
            403,
        );
        assert!(g
            .require_mutation(
                Some("http://127.0.0.1:4327"),
                Some(&cookie),
                Some("invalido"),
                Some("application/json"),
            )
            .is_err());

        let ok_cid = g
            .require_mutation(
                Some("http://127.0.0.1:4327"),
                Some(&cookie),
                Some(&csrf),
                Some("application/json"),
            )
            .unwrap();
        assert_eq!(ok_cid, cid);
        assert!(g.require_operator(&cid).is_err());

        g.pair(&cid, "ABCD-EFGH").unwrap();
        assert!(g.require_operator(&cid).is_ok());
    }

    #[test]
    fn rechaza_host_y_origen_no_permitidos() {
        let g = Guard::nuevo(vec!["http://127.0.0.1:4327".into()], "ABCD-EFGH".into(), false).unwrap();
        assert_eq!(g.check_request(Some("evil.example"), None).unwrap_err().status, 421);
        assert_eq!(
            g.check_request(Some("127.0.0.1:4327"), Some("https://evil.example"))
                .unwrap_err()
                .status,
            403
        );
    }

    #[test]
    fn rate_limit_pairing_bloquea_tras_cinco_intentos() {
        let mut g = Guard::nuevo(vec!["http://127.0.0.1:4327".into()], "ABCD-EFGH".into(), false).unwrap();
        let (cid, _, _, _) = g.bootstrap(None);
        for _ in 0..5 {
            assert_eq!(g.pair(&cid, "XXXX-YYYY").unwrap_err().status, 403);
        }
        assert_eq!(g.pair(&cid, "ABCD-EFGH").unwrap_err().status, 429);
    }
}
