//! Compatibilidad pública del almacén histórico de cuentas Codex.
pub use crate::cuentas_agente::{validar_id, AlmacenCuentas, MetadatosCuenta, PREDETERMINADA};
#[cfg(test)]
mod tests;
