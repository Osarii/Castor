//! Evidencia deducida localmente; nunca consulta modelos ni lee archivos del agente.
use super::{almacen, notas::Nota};
use crate::{contratos::Tarea, mission::VeredictoAuditoria, mission_orchestration::{RespuestaAuditor, ResultadoPruebasAisladas}};
use sha2::{Digest, Sha256};
use std::time::{SystemTime, UNIX_EPOCH};

const VIGENCIA: u64 = 30 * 24 * 60 * 60;
pub(super) fn ahora() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() }

fn guardar(t: Option<&Tarea>, archivos: &[String], etapa: &str, salida: &str) -> Result<(), String> {
    let (Some(t), Some(data)) = (t, super::datos()) else { return Ok(()) };
    if !data.exists() { return Ok(()) }
    let ruta = almacen::ruta(&data, &t.repo)?;
    if !almacen::leer(&data, &ruta)?.activo { return Ok(()) }
    let seguro = crate::secretos::redactar(&crate::proveedor_real::diagnostico_sin_secretos(salida, usize::MAX));
    let resumen = if seguro.len() > 1100 {
        let mut inicio = 350;
        while !seguro.is_char_boundary(inicio) { inicio -= 1; }
        let mut fin = seguro.len() - 700;
        while !seguro.is_char_boundary(fin) { fin += 1; }
        format!("{}\n[… salida resumida …]\n{}", &seguro[..inicio], &seguro[fin..])
    } else { seguro };
    let texto = format!("Falló {etapa}. Evidencia observada (causa raíz sin confirmar):\n{resumen}");
    let mut rutas: Vec<_> = archivos.iter().filter(|a| a.len() <= 512 && crate::scope_audit::ruta_relativa_valida(a)).cloned().collect();
    rutas.sort(); rutas.dedup();
    // shortcut: hasta 16 rutas y 700 bytes, ampliar el formato si se necesitan fallos masivos.
    let mut bytes = 0;
    rutas.retain(|a| { bytes += a.len(); bytes <= 700 });
    rutas.truncate(16);
    let mut n = Nota { id: String::new(), tipo: "leccion".into(), texto, archivos: rutas,
        tarea: t.tarea_id.chars().take(128).collect(), caduca: Some(ahora() + VIGENCIA) };
    n.redactar();
    while n.texto.len() > 1600 || serde_json::to_vec(&n).map_err(|e| e.to_string())?.len() > 2850 {
        if n.texto.pop().is_none() { return Err("Los metadatos de la lección superan el límite".into()); }
    }
    n.id = format!("{:x}", Sha256::digest(serde_json::to_vec(&(&n.texto, &n.archivos)).map_err(|e| e.to_string())?));
    n.validar()?;
    almacen::cambiar(&data, &ruta, |d| {
        if !d.activo { return Ok(()) }
        d.notas.retain(|a| a.id != n.id);
        if d.notas.iter().filter(|a| a.caduca.is_some()).count() >= 64 {
            if let Some(i) = d.notas.iter().position(|a| a.caduca.is_some()) { d.notas.remove(i); }
        }
        d.notas.push(n);
        Ok(())
    })?;
    Ok(())
}

pub(crate) fn pruebas(t: Option<&Tarea>, archivos: &[String], r: &Result<ResultadoPruebasAisladas, String>) -> Result<(), String> {
    if r.as_ref().err().is_some_and(|e| es_interrupcion(e)) { return Ok(()); }
    let salida = match r { Ok(p) if !p.ok => &p.output, Err(e) => e, _ => return Ok(()) };
    guardar(t, archivos, "la comprobación de pruebas", salida).or_else(fallo)
}

fn fallo(e: String) -> Result<(), String> {
    crate::contratos::exigir_bien(&[crate::contratos::revisar("cerebro.lecciones", &format!("CEREBRO_LECCION: {e}"))])
}

pub(crate) fn implementacion(t: Option<&Tarea>, archivos: &[String], error: Option<&str>) -> Result<(), String> {
    let Some(error) = error else { return Ok(()) };
    if es_interrupcion(error) { return Ok(()) }
    guardar(t, archivos, "la implementación", error).or_else(fallo)
}

pub(crate) fn auditoria(t: Option<&Tarea>, archivos: &[String], r: &Result<RespuestaAuditor, String>) -> Result<(), String> {
    if r.as_ref().err().is_some_and(|e| es_interrupcion(e)) { return Ok(()); }
    if t.is_none() || super::datos().is_none() { return Ok(()) }
    let salida = match r {
        Ok(a) if a.verdict != VeredictoAuditoria::Pass => {
            a.findings.iter().take(8).map(|h| format!("{}: {}", h.file, h.message)).collect::<Vec<_>>().join("\n")
        }
        Err(e) => e.clone(),
        _ => return Ok(()),
    };
    let salida = if salida.is_empty() { "El auditor rechazó el candidato sin explicar el motivo." } else { &salida };
    guardar(t, archivos, "la auditoría", salida).or_else(fallo)
}

fn es_interrupcion(error: &str) -> bool {
    super::preguntas::es_error(error) || error.starts_with("CEREBRO_CUPOS_ESPERA:")
        || error.starts_with("RUN_CANCELLED:")
}
