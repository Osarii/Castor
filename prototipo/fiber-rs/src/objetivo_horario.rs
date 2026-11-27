//! Reglas de programación horaria para objetivos persistentes en Quimera.
//!
//! Administra ventanas horarias en UTC (días de la semana ISO 1..=7, minutos del día
//! 0..=1440, e intervalos que cruzan la medianoche UTC), comprobación de inicio
//! (`puede_iniciar`), cálculo de la próxima ventana disponible (`proxima_ventana`)
//! y control de vencimiento absoluto opcional.

use serde::{Deserialize, Serialize};

/// Ventana UTC permitida para despachar o iniciar misiones de un objetivo.
///
/// Los días corresponden a la convención ISO 8601:
/// - 1 = Lunes
/// - 2 = Martes
/// - 3 = Miércoles
/// - 4 = Jueves
/// - 5 = Viernes
/// - 6 = Sábado
/// - 7 = Domingo
///
/// Si `dias` está vacío, la ventana aplica a todos los días de la semana (1..=7).
/// Una ventana que cruza la medianoche (`inicio > fin`) pertenece al día en que inicia.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct VentanaUtc {
    #[serde(default)]
    pub dias: Vec<u8>,
    /// Minuto de inicio desde las 00:00 UTC (0..=1439).
    pub inicio: u16,
    /// Minuto de fin desde las 00:00 UTC (0..=1440).
    pub fin: u16,
}

impl VentanaUtc {
    /// Crea una nueva ventana UTC.
    pub fn nueva(dias: Vec<u8>, inicio: u16, fin: u16) -> Self {
        Self { dias, inicio, fin }
    }

    /// Valida que la ventana cumpla las restricciones del contrato:
    /// - `inicio < 1440` (inicio válido dentro del día)
    /// - `fin <= 1440` (fin válido dentro del día o fin de medianoche)
    /// - `inicio != fin` (la ventana no puede tener duración nula)
    /// - Máximo 7 días y cada día debe estar en el rango ISO 1..=7 sin duplicados.
    pub fn validar(&self) -> bool {
        if self.inicio >= 1440 || self.fin > 1440 || self.inicio == self.fin {
            return false;
        }
        if self.dias.len() > 7 {
            return false;
        }
        let mut vistos = [false; 8];
        for &dia in &self.dias {
            if !(1..=7).contains(&dia) || vistos[dia as usize] {
                return false;
            }
            vistos[dia as usize] = true;
        }
        true
    }

    /// Indica si la ventana cruza la medianoche UTC (`inicio > fin`).
    pub fn cruza_medianoche(&self) -> bool {
        self.inicio > self.fin
    }

    /// Evalúa si la ventana está abierta en un instante UNIX UTC exacto (en segundos).
    pub fn abierta_en(&self, timestamp_secs: u64) -> bool {
        if !self.validar() {
            return false;
        }
        let dias_desde_epoch = timestamp_secs / 86400;
        // 1970-01-01 fue jueves (día 4 en convención ISO 1=Lunes..7=Domingo).
        let dia_iso = (((dias_desde_epoch + 3) % 7) + 1) as u8;
        let minuto = ((timestamp_secs % 86400) / 60) as u16;

        let dia_habilitado = |d: u8| self.dias.is_empty() || self.dias.contains(&d);

        if self.inicio < self.fin {
            // Intervalo diurno normal: mismo día UTC.
            dia_habilitado(dia_iso) && minuto >= self.inicio && minuto < self.fin
        } else {
            // Intervalo que cruza la medianoche UTC.
            if minuto >= self.inicio {
                // Tramo posterior al inicio: pertenece al día actual.
                dia_habilitado(dia_iso)
            } else if minuto < self.fin {
                // Tramo anterior al fin: pertenece a la ventana iniciada el día anterior.
                let dia_anterior = if dia_iso == 1 { 7 } else { dia_iso - 1 };
                dia_habilitado(dia_anterior)
            } else {
                false
            }
        }
    }
}

/// Evalúa si el timestamp actual se encuentra vencido respecto al límite opcional.
pub fn esta_vencido(ahora_utc_epoch_s: u64, vence_en: Option<u64>) -> bool {
    vence_en.is_some_and(|limite| ahora_utc_epoch_s >= limite)
}

/// Determina si un objetivo puede iniciar en `ahora_utc_epoch_s` considerando su lista de ventanas.
///
/// Si la lista de ventanas está vacía, no hay restricciones y siempre puede iniciar.
/// Si hay ventanas configuradas, al menos una debe ser válida y estar abierta en ese segundo.
pub fn puede_iniciar(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc]) -> bool {
    if ventanas.is_empty() {
        return true;
    }
    ventanas.iter().any(|v| v.abierta_en(ahora_utc_epoch_s))
}

/// Determina si un objetivo puede iniciar en `ahora_utc_epoch_s` considerando ventanas
/// y un vencimiento absoluto opcional en segundos UNIX UTC.
pub fn puede_iniciar_con_vencimiento(
    ahora_utc_epoch_s: u64,
    ventanas: &[VentanaUtc],
    vence_en: Option<u64>,
) -> bool {
    if esta_vencido(ahora_utc_epoch_s, vence_en) {
        return false;
    }
    puede_iniciar(ahora_utc_epoch_s, ventanas)
}

/// Calcula el timestamp UNIX UTC (en segundos) de la próxima apertura de ventana disponible.
///
/// - Si no hay ventanas configuradas, devuelve `Some(ahora_utc_epoch_s)` porque no hay restricción.
/// - Si actualmente ya está abierta alguna ventana, devuelve `Some(ahora_utc_epoch_s)`.
/// - Si todas las ventanas configuradas son inválidas, devuelve `None`.
/// - Si está cerrada, proyecta a lo largo del ciclo semanal (hasta 8 días hacia el futuro)
///   para encontrar el instante exacto en segundos donde iniciará la próxima ventana.
pub fn proxima_ventana(ahora_utc_epoch_s: u64, ventanas: &[VentanaUtc]) -> Option<u64> {
    if ventanas.is_empty() {
        return Some(ahora_utc_epoch_s);
    }
    if puede_iniciar(ahora_utc_epoch_s, ventanas) {
        return Some(ahora_utc_epoch_s);
    }

    let ventanas_validas: Vec<&VentanaUtc> = ventanas.iter().filter(|v| v.validar()).collect();
    if ventanas_validas.is_empty() {
        return None;
    }

    let dias_epoch_actual = ahora_utc_epoch_s / 86400;
    let mut proximo_inicio: Option<u64> = None;

    // Evaluamos los próximos 8 días para cubrir cualquier rotación semanal.
    for delta_dias in 0..=8 {
        let dia_epoch = dias_epoch_actual + delta_dias;
        let dia_iso = (((dia_epoch + 3) % 7) + 1) as u8;
        let base_dia_secs = dia_epoch * 86400;

        for v in &ventanas_validas {
            let habilitado = v.dias.is_empty() || v.dias.contains(&dia_iso);
            if habilitado {
                let inicio_secs = base_dia_secs + (v.inicio as u64) * 60;
                if inicio_secs >= ahora_utc_epoch_s {
                    proximo_inicio = match proximo_inicio {
                        Some(prev) => Some(prev.min(inicio_secs)),
                        None => Some(inicio_secs),
                    };
                }
            }
        }
    }

    proximo_inicio
}

/// Calcula la próxima ventana disponible considerando además un vencimiento absoluto opcional.
///
/// Si la próxima ventana abriría en o después de `vence_en`, se considera inalcanzable
/// y devuelve `None`.
pub fn proxima_ventana_con_vencimiento(
    ahora_utc_epoch_s: u64,
    ventanas: &[VentanaUtc],
    vence_en: Option<u64>,
) -> Option<u64> {
    if esta_vencido(ahora_utc_epoch_s, vence_en) {
        return None;
    }
    let prox = proxima_ventana(ahora_utc_epoch_s, ventanas)?;
    if esta_vencido(prox, vence_en) {
        None
    } else {
        Some(prox)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validacion_de_ventanas() {
        // Ventana válida normal
        assert!(VentanaUtc::nueva(vec![1, 2, 3], 480, 1020).validar());
        // Ventana vacía de días (aplica todos los días)
        assert!(VentanaUtc::nueva(vec![], 0, 1440).validar());
        // Ventana válida que cruza medianoche
        assert!(VentanaUtc::nueva(vec![5], 1320, 120).validar());

        // Inicio fuera de rango
        assert!(!VentanaUtc::nueva(vec![1], 1440, 120).validar());
        // Fin fuera de rango
        assert!(!VentanaUtc::nueva(vec![1], 480, 1441).validar());
        // Duración nula
        assert!(!VentanaUtc::nueva(vec![1], 500, 500).validar());
        // Día ISO inválido (0 o 8)
        assert!(!VentanaUtc::nueva(vec![0], 480, 600).validar());
        assert!(!VentanaUtc::nueva(vec![8], 480, 600).validar());
        // Días duplicados
        assert!(!VentanaUtc::nueva(vec![1, 1], 480, 600).validar());
        // Más de 7 días
        assert!(!VentanaUtc::nueva(vec![1, 2, 3, 4, 5, 6, 7, 1], 480, 600).validar());
    }

    #[test]
    fn ventana_diurna_normal_comprobacion_minutos() {
        // Lunes (día 1) de 08:00 (480) a 17:00 (1020)
        let v = VentanaUtc::nueva(vec![1], 480, 1020);

        // 2026-11-23 es Lunes (dias_desde_epoch = 20781, día ISO = 1)
        // 2026-11-23T00:00:00Z = 1795392000 epoch
        let lunes_00_00 = 1795392000u64;

        // 07:59 (479 minutos) -> cerrada
        assert!(!v.abierta_en(lunes_00_00 + 479 * 60 + 59));
        // 08:00 (480 minutos) -> abierta
        assert!(v.abierta_en(lunes_00_00 + 480 * 60));
        // 12:30 (750 minutos) -> abierta
        assert!(v.abierta_en(lunes_00_00 + 750 * 60));
        // 16:59:59 (1019 minutos) -> abierta
        assert!(v.abierta_en(lunes_00_00 + 1019 * 60 + 59));
        // 17:00 (1020 minutos) -> cerrada
        assert!(!v.abierta_en(lunes_00_00 + 1020 * 60));

        // Martes a las 10:00 -> cerrada (no está en días permitidos)
        let martes_10_00 = lunes_00_00 + 86400 + 600 * 60;
        assert!(!v.abierta_en(martes_10_00));
    }

    #[test]
    fn ventana_que_cruza_medianoche() {
        // Lunes (1) de 22:00 (1320) a 02:00 (120) del martes
        let v = VentanaUtc::nueva(vec![1], 1320, 120);
        assert!(v.cruza_medianoche());

        let lunes_00_00 = 1795392000u64; // 2026-11-23 Lunes

        // Lunes 21:59:00 -> cerrada
        assert!(!v.abierta_en(lunes_00_00 + 1319 * 60));
        // Lunes 22:00:00 -> abierta
        assert!(v.abierta_en(lunes_00_00 + 1320 * 60));
        // Lunes 23:59:00 -> abierta
        assert!(v.abierta_en(lunes_00_00 + 1439 * 60));

        // Martes 00:01:00 -> abierta (pertenece a la ventana que inició el lunes)
        let martes_00_00 = lunes_00_00 + 86400;
        assert!(v.abierta_en(martes_00_00 + 60));
        // Martes 01:59:59 -> abierta
        assert!(v.abierta_en(martes_00_00 + 119 * 60 + 59));
        // Martes 02:00:00 -> cerrada
        assert!(!v.abierta_en(martes_00_00 + 120 * 60));

        // Martes 22:30:00 -> cerrada (martes no está en `dias`)
        assert!(!v.abierta_en(martes_00_00 + 1350 * 60));
    }

    #[test]
    fn ventana_cruce_medianoche_domingo_a_lunes() {
        // Domingo (7) de 23:00 (1380) a 03:00 (180) del lunes
        let v = VentanaUtc::nueva(vec![7], 1380, 180);

        // 2026-11-22 fue Domingo
        let domingo_00_00 = 1795392000u64 - 86400;
        let lunes_00_00 = 1795392000u64;

        // Domingo 23:30 -> abierta
        assert!(v.abierta_en(domingo_00_00 + 1410 * 60));
        // Lunes 01:30 -> abierta
        assert!(v.abierta_en(lunes_00_00 + 90 * 60));
        // Lunes 03:00 -> cerrada
        assert!(!v.abierta_en(lunes_00_00 + 180 * 60));
    }

    #[test]
    fn puede_iniciar_sin_ventanas_siempre_permite() {
        let ahora = 1795392000u64;
        assert!(puede_iniciar(ahora, &[]));
    }

    #[test]
    fn control_de_vencimiento_absoluto() {
        let ventanas = vec![VentanaUtc::nueva(vec![], 0, 1440)];
        let ahora = 1000u64;

        // Sin vencimiento -> puede iniciar
        assert!(puede_iniciar_con_vencimiento(ahora, &ventanas, None));
        // Vencimiento en el futuro -> puede iniciar
        assert!(puede_iniciar_con_vencimiento(ahora, &ventanas, Some(2000)));
        // Vencimiento en el presente exacto -> vencido
        assert!(!puede_iniciar_con_vencimiento(ahora, &ventanas, Some(1000)));
        // Vencimiento en el pasado -> vencido
        assert!(!puede_iniciar_con_vencimiento(ahora, &ventanas, Some(500)));
    }

    #[test]
    fn proxima_ventana_calculo_exacto() {
        let lunes_00_00 = 1795392000u64;
        // Ventana los martes (2) de 10:00 (600) a 14:00 (840)
        let v = VentanaUtc::nueva(vec![2], 600, 840);

        // Actualmente es lunes a las 05:00
        let lunes_05_00 = lunes_00_00 + 300 * 60;
        assert!(!puede_iniciar(lunes_05_00, std::slice::from_ref(&v)));

        let prox = proxima_ventana(lunes_05_00, std::slice::from_ref(&v))
            .expect("Debe hallar próxima ventana");
        let martes_10_00 = lunes_00_00 + 86400 + 600 * 60;
        assert_eq!(prox, martes_10_00);

        // Si ya está abierta el martes a las 11:00, devuelve el instante actual
        let martes_11_00 = martes_10_00 + 60 * 60;
        assert_eq!(
            proxima_ventana(martes_11_00, std::slice::from_ref(&v)),
            Some(martes_11_00)
        );

        // Con vencimiento antes de la apertura -> None
        assert_eq!(
            proxima_ventana_con_vencimiento(
                lunes_05_00,
                std::slice::from_ref(&v),
                Some(martes_10_00 - 1)
            ),
            None
        );
        // Con vencimiento después de la apertura -> Some(martes_10_00)
        assert_eq!(
            proxima_ventana_con_vencimiento(
                lunes_05_00,
                std::slice::from_ref(&v),
                Some(martes_10_00 + 100)
            ),
            Some(martes_10_00)
        );
    }
}
