//! Vigilancia por bytes con tiempo activo, compartida por los aislamientos.
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub const LIMITE_PREDETERMINADO_MS: u64 = 20 * 60 * 1000;

pub struct Vigilancia {
    limite: Duration,
    ultima: Instant,
    desde_ms: u64,
    bytes: usize,
}

impl Vigilancia {
    pub fn nueva(limite_ms: Option<u64>) -> Self {
        Self::con_relojes(limite_ms, Instant::now(), ahora_ms())
    }

    fn con_relojes(limite_ms: Option<u64>, ahora: Instant, pared_ms: u64) -> Self {
        Self { limite: Duration::from_millis(limite_ms.unwrap_or(LIMITE_PREDETERMINADO_MS)),
            ultima: ahora, desde_ms: pared_ms, bytes: 0 }
    }

    pub fn comprobar(&mut self, bytes: usize) -> Option<String> {
        self.evaluar(bytes, Instant::now(), ahora_ms())
    }

    fn evaluar(&mut self, bytes: usize, ahora: Instant, pared_ms: u64) -> Option<String> {
        let salida_nueva = bytes != self.bytes;
        if salida_nueva {
            self.bytes = bytes;
            self.ultima = ahora;
            self.desde_ms = pared_ms;
        }
        // En macOS Instant usa el reloj monotónico que se detiene durante la suspensión.
        let silencio = ahora.duration_since(self.ultima);
        let vencido = silencio >= self.limite;
        vencido.then(|| format!("SILENCIO: El agente dejó de responder hace {} min [desde_ms={}]; requiere Reanudar o Cancelar",
            silencio.as_secs() / 60, self.desde_ms))
    }
}

fn ahora_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limite_predeterminado_y_configurable_y_cualquier_byte_renueva() {
        assert_eq!(LIMITE_PREDETERMINADO_MS, 1_200_000);
        let t = Instant::now();
        let mut v = Vigilancia::con_relojes(None, t, 0);
        assert!(v.evaluar(0, t + Duration::from_secs(1199), 1_199_000).is_none());
        assert!(v.evaluar(0, t + Duration::from_secs(1200), 1_200_000).unwrap().starts_with("SILENCIO:"));
        let mut v = Vigilancia::con_relojes(Some(100), t, 0);
        for i in 1..10 {
            assert!(v.evaluar(i, t + Duration::from_millis(i as u64 * 80), i as u64 * 80).is_none());
        }
        assert!(v.evaluar(9, t + Duration::from_millis(820), 820).is_some());
    }

    #[test]
    fn suspension_larga_no_consume_silencio_ni_impone_plazo_al_despertar() {
        let t = Instant::now();
        let mut v = Vigilancia::con_relojes(None, t, 0);
        assert!(v.evaluar(4, t, 0).is_none());
        assert!(v.evaluar(4, t + Duration::from_secs(600), 600_000).is_none());
        // Tres horas suspendida: solo transcurrieron cinco segundos del reloj activo.
        assert!(v.evaluar(4, t + Duration::from_secs(605), 11_405_000).is_none());
        assert!(v.evaluar(4, t + Duration::from_secs(1199), 11_999_000).is_none());
        assert!(v.evaluar(4, t + Duration::from_secs(1200), 12_000_000).unwrap().contains("20 min"));
        // Cualquier salida reinicia los veinte minutos activos.
        assert!(v.evaluar(5, t + Duration::from_secs(1201), 12_001_000).is_none());
        assert!(v.evaluar(5, t + Duration::from_secs(2400), 13_200_000).is_none());
    }

    #[test]
    fn salida_en_el_primer_muestreo_tras_despertar_cuenta_como_respuesta() {
        let t = Instant::now();
        let mut v = Vigilancia::con_relojes(Some(200_000), t, 0);
        assert!(v.evaluar(1, t, 3_600_000).is_none());
        assert!(v.evaluar(1, t + Duration::from_secs(90), 3_690_000).is_none());
    }
}
