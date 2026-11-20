use chrono::{DateTime, Datelike, Timelike, Utc};
use serde::{Deserialize, Serialize};

/// ISO weekdays 1 (Monday) to 7 (Sunday). A window crossing midnight belongs
/// to its starting day. An empty list means every day.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VentanaUtc {
    #[serde(default)]
    pub dias: Vec<u8>,
    pub inicio: u16,
    pub fin: u16,
}

impl VentanaUtc {
    pub fn validar(&self) -> bool {
        self.inicio < 1440
            && self.fin <= 1440
            && self.inicio != self.fin
            && self.dias.len() <= 7
            && self.dias.iter().all(|dia| (1..=7).contains(dia))
    }

    pub fn abierta(&self, hora: DateTime<Utc>) -> bool {
        let minuto = (hora.hour() * 60 + hora.minute()) as u16;
        let dia = hora.weekday().number_from_monday() as u8;
        let habilitado = |d| self.dias.is_empty() || self.dias.contains(&d);
        if self.inicio < self.fin {
            habilitado(dia) && (self.inicio..self.fin).contains(&minuto)
        } else if minuto >= self.inicio {
            habilitado(dia)
        } else {
            minuto < self.fin && habilitado(if dia == 1 { 7 } else { dia - 1 })
        }
    }
}
