//! Resumen de cuotas por cuenta para «Hoy simple».
//!
//! Reutiliza las lecturas de `src-tauri/src/cuotas.rs` (y su caché por cuenta) para entregar
//! proveedor, cuenta, porcentaje disponible de la sesión, hora en que se reinicia y, cuando
//! existe, porcentaje disponible de la semana, más el tono de color (rojo < 15 %, ámbar < 40 %,
//! verde el resto).

use serde::{Deserialize, Serialize};

use super::codex::{LimitesCodex, Ventana};
use super::{Cuenta, Lectura};

const MINUTOS_SESION: u64 = 300;
const MINUTOS_SEMANA: u64 = 10_080;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TonoCuota {
    Rojo,
    Ambar,
    Verde,
    Neutro,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenCuotaCuenta {
    pub id: String,
    pub proveedor: String,
    pub proveedor_nombre: String,
    pub cuenta_id: String,
    pub cuenta_nombre: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sesion_disponible: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sesion_reinicio_unix: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sesion_reinicio_texto: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semana_disponible: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semana_reinicio_unix: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub semana_reinicio_texto: Option<String>,
    pub tono: TonoCuota,
    pub sin_dato: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

/// Calcula el tono visual de la cuota según porcentaje disponible:
/// rojo (< 15 %), ámbar (< 40 %), verde (>= 40 %), neutro (sin dato).
pub fn tono_cuota(disponible: Option<u8>) -> TonoCuota {
    match disponible {
        None => TonoCuota::Neutro,
        Some(p) if p < 15 => TonoCuota::Rojo,
        Some(p) if p < 40 => TonoCuota::Ambar,
        Some(_) => TonoCuota::Verde,
    }
}

pub fn nombre_proveedor_cuota(proveedor: &str) -> &'static str {
    match proveedor {
        "codex" => "Codex",
        "claude" => "Claude",
        "agy" => "Gravity",
        _ => "Agente",
    }
}

/// Construye el resumen de cuota de una cuenta a partir de su lectura actual y la hora actual (Unix s).
pub fn resumir_lectura(
    cuenta: &Cuenta,
    lectura: Option<&Lectura>,
    ahora_secs: u64,
) -> ResumenCuotaCuenta {
    let limites = lectura.and_then(|l| l.datos.as_ref());
    let sesion = limites.and_then(|d| buscar_ventana(d, MINUTOS_SESION, true));
    let semana = limites.and_then(|d| buscar_ventana(d, MINUTOS_SEMANA, false));

    let (sesion_disponible, sesion_reinicio_unix, sesion_reinicio_texto) =
        extraer_ventana_vigente(sesion, ahora_secs);
    let (semana_disponible, semana_reinicio_unix, semana_reinicio_texto) =
        extraer_ventana_vigente(semana, ahora_secs);

    let referencia = sesion_disponible.or(semana_disponible);
    let sin_dato = referencia.is_none();
    let motivo = if sin_dato {
        lectura
            .and_then(|l| l.motivo.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .or_else(|| {
                lectura
                    .and_then(|l| l.tiene_uso_local().then(|| "Solo uso local".to_owned()))
            })
    } else {
        None
    };

    ResumenCuotaCuenta {
        id: format!("{}:{}", cuenta.proveedor(), cuenta.id()),
        proveedor: cuenta.proveedor().to_owned(),
        proveedor_nombre: nombre_proveedor_cuota(cuenta.proveedor()).to_owned(),
        cuenta_id: cuenta.id().to_owned(),
        cuenta_nombre: cuenta.nombre().to_owned(),
        sesion_disponible,
        sesion_reinicio_unix,
        sesion_reinicio_texto,
        semana_disponible,
        semana_reinicio_unix,
        semana_reinicio_texto,
        tono: tono_cuota(referencia),
        sin_dato,
        motivo,
    }
}

fn buscar_ventana(
    limites: &LimitesCodex,
    minutos: u64,
    permitir_primaria_sin_duracion: bool,
) -> Option<&Ventana> {
    let candidatas = [limites.primary(), limites.secondary()];
    if let Some(exacta) = candidatas
        .into_iter()
        .flatten()
        .find(|v| v.window_duration_mins() == Some(minutos))
    {
        return Some(exacta);
    }
    if permitir_primaria_sin_duracion {
        return limites
            .primary()
            .filter(|v| v.window_duration_mins().is_none());
    }
    None
}

fn extraer_ventana_vigente(
    ventana: Option<&Ventana>,
    ahora_secs: u64,
) -> (Option<u8>, Option<u64>, Option<String>) {
    let Some(v) = ventana else {
        return (None, None, None);
    };
    let reinicio = v.resets_at().filter(|&ts| ts > 0);
    if let Some(ts) = reinicio {
        if ts <= ahora_secs {
            return (None, None, None);
        }
    }
    let disponible = v.used_percent().and_then(|usado| {
        if !usado.is_finite() || !(0.0..=100.0).contains(&usado) {
            return None;
        }
        let restante = (100.0 - usado).clamp(0.0, 100.0).round() as u8;
        Some(restante)
    });
    let texto_reinicio = reinicio.map(|ts| formatear_reinicio(ts, ahora_secs));
    (disponible, reinicio, texto_reinicio)
}

/// Formatea la hora de reinicio en español neutro: «Vuelve a las HH:MM» si es hoy,
/// «Vuelve mañana · HH:MM» si es mañana, o «Vuelve el <día> · HH:MM».
pub fn formatear_reinicio(reinicio_unix: u64, ahora_secs: u64) -> String {
    fiber_rs::cuota_espera::formatear_reinicio_local(reinicio_unix, ahora_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cuenta_prueba(proveedor: &str, id: &str, nombre: &str) -> Cuenta {
        Cuenta {
            proveedor: proveedor.into(),
            id: id.into(),
            nombre: nombre.into(),
        }
    }

    #[test]
    fn cuota_sin_dato_y_reinicio_vencido() {
        let c = cuenta_prueba("claude", "predeterminada", "Predeterminada");
        let r_none = resumir_lectura(&c, None, 1_765_900_000);
        assert!(r_none.sin_dato);
        assert_eq!(r_none.sesion_disponible, None);
        assert_eq!(r_none.semana_disponible, None);
        assert_eq!(r_none.tono, TonoCuota::Neutro);
        assert_eq!(r_none.proveedor_nombre, "Claude");

        // Ventana con reinicio en el pasado se descarta como sin dato
        let vencida = Lectura {
            proveedor: "codex".into(),
            cuenta: "predeterminada".into(),
            recibido_en: Some(1_765_890_000_000),
            motivo: None,
            datos: Some(LimitesCodex::con_ventanas(
                Some(Ventana::nueva(80.0, 300, Some(1_765_899_000))),
                None,
            )),
            uso_local: None,
        };
        let r_vencida = resumir_lectura(&c, Some(&vencida), 1_765_900_000);
        assert!(r_vencida.sin_dato);
        assert_eq!(r_vencida.sesion_disponible, None);
        assert_eq!(r_vencida.tono, TonoCuota::Neutro);
    }

    #[test]
    fn cuota_en_cero_por_ciento_es_roja_con_hora_de_reinicio() {
        let c = cuenta_prueba("codex", "predeterminada", "Predeterminada");
        let ahora = 1_765_900_000;
        let reinicio = ahora + 3_600;
        let lectura = Lectura {
            proveedor: "codex".into(),
            cuenta: "predeterminada".into(),
            recibido_en: Some(ahora * 1000),
            motivo: None,
            datos: Some(LimitesCodex::con_ventanas(
                Some(Ventana::nueva(100.0, 300, Some(reinicio))),
                None,
            )),
            uso_local: None,
        };
        let r = resumir_lectura(&c, Some(&lectura), ahora);
        assert!(!r.sin_dato);
        assert_eq!(r.sesion_disponible, Some(0));
        assert_eq!(r.semana_disponible, None);
        assert_eq!(r.tono, TonoCuota::Rojo);
        assert_eq!(r.sesion_reinicio_unix, Some(reinicio));
        assert!(r.sesion_reinicio_texto.as_deref().is_some_and(|t| t.starts_with("Vuelve ")));
    }

    #[test]
    fn cuota_con_sesion_y_semana_y_umbrales_de_color() {
        let c = cuenta_prueba("agy", "trabajo", "Trabajo");
        let ahora = 1_765_900_000;
        let lectura = Lectura {
            proveedor: "agy".into(),
            cuenta: "trabajo".into(),
            recibido_en: Some(ahora * 1000),
            motivo: None,
            datos: Some(LimitesCodex::con_ventanas(
                Some(Ventana::nueva(65.0, 300, Some(ahora + 1_800))),
                Some(Ventana::nueva(20.0, 10_080, Some(ahora + 200_000))),
            )),
            uso_local: None,
        };
        let r = resumir_lectura(&c, Some(&lectura), ahora);
        assert!(!r.sin_dato);
        assert_eq!(r.proveedor_nombre, "Gravity");
        assert_eq!(r.cuenta_nombre, "Trabajo");
        assert_eq!(r.sesion_disponible, Some(35));
        assert_eq!(r.semana_disponible, Some(80));
        assert_eq!(r.tono, TonoCuota::Ambar);
        assert!(r.sesion_reinicio_texto.is_some());
        assert!(r.semana_reinicio_texto.is_some());

        // Umbrales exactos: <15 rojo, 15..39 ámbar, >=40 verde
        assert_eq!(tono_cuota(Some(0)), TonoCuota::Rojo);
        assert_eq!(tono_cuota(Some(14)), TonoCuota::Rojo);
        assert_eq!(tono_cuota(Some(15)), TonoCuota::Ambar);
        assert_eq!(tono_cuota(Some(39)), TonoCuota::Ambar);
        assert_eq!(tono_cuota(Some(40)), TonoCuota::Verde);
        assert_eq!(tono_cuota(Some(100)), TonoCuota::Verde);
        assert_eq!(tono_cuota(None), TonoCuota::Neutro);
    }
}
