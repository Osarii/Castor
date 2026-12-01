//! Reserva conservadora en centavos; el CLI limita una estimación, no la factura.
use super::*;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Presupuesto {
    pub diario_centavos: u32,
    pub invocacion_centavos: u32,
    pub estimacion_aceptada: bool,
}
impl Presupuesto {
    pub(super) fn validar(&self) -> Result<(), String> {
        if !self.estimacion_aceptada {
            return Err("Debes aceptar que el límite de Claude es estimado y puede superar el importe indicado".into());
        }
        if self.diario_centavos == 0 || self.diario_centavos > 100_000_000
            || self.invocacion_centavos == 0 || self.invocacion_centavos > self.diario_centavos {
            return Err("Presupuesto inválido: entre 0,01 y 1000000 USD al día y por invocación no más del diario".into());
        }
        Ok(())
    }
    pub(super) fn comprobar(&self, proveedor: &str, reservado: u32) -> Result<(), String> {
        // shortcut: límite estimado solo en Claude, ampliar cuando los otros CLIs ofrezcan un control verificable.
        if proveedor != "claude" {
            return Err(format!("CEREBRO_CUPOS_ESPERA: el presupuesto en USD solo admite Claude; {proveedor} no ofrece un límite compatible. Cambia las reglas de Cupos antes de continuar."));
        }
        if reservado >= self.diario_centavos {
            return Err("CEREBRO_CUPOS_ESPERA: presupuesto diario en USD reservado; vuelve después de las 00:00 UTC".into());
        }
        Ok(())
    }
    pub(super) fn reserva(&self, reservado: u32) -> u32 {
        self.invocacion_centavos.min(self.diario_centavos.saturating_sub(reservado))
    }
}

pub(super) fn aplicar(sol: &mut crate::isolation::SolicitudAislada, centavos: u32) {
    let mut i = 0;
    // Solo opciones anteriores a -p: el texto de la persona nunca es un argumento de control.
    while i < sol.args.len() && sol.args[i] != "-p" && sol.args[i] != "--print" {
        if sol.args[i] == "--max-budget-usd" {
            let fin = (i + 2).min(sol.args.len());
            sol.args.drain(i..fin);
        } else if sol.args[i].starts_with("--max-budget-usd=") {
            sol.args.remove(i);
        } else { i += 1; }
    }
    sol.args.splice(i..i, ["--max-budget-usd".into(), format!("{}.{:02}", centavos / 100, centavos % 100)]);
}

pub(super) fn agotado(s: &crate::isolation::SalidaAislada) -> bool {
    s.stdout.lines().rev().take(2048).any(|linea| {
        serde_json::from_str::<Value>(linea).is_ok_and(|v|
            v["type"] == "result" && v["subtype"] == "error_max_budget_usd")
    })
}
