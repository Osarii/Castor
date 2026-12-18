use std::{collections::BTreeMap, path::Path};

use crate::evidence::EvidenciaCorrida;
use crate::objetivos::{EstadoTarea, Objetivo, UsoIntento, UsoObservado};

const BLOQUEO_LEGADO: &str = "BLOQUEO: presupuesto de invocaciones agotado";
const AGOTADO: &str = "Se agotó el presupuesto de invocaciones del proyecto. Usa Reintentar fase para autorizar más invocaciones.";

impl UsoObservado {
    pub fn invocaciones(&self) -> u64 {
        self.invocaciones_por_proveedor.values().copied().fold(0, u64::saturating_add)
    }
}

impl Objetivo {
    pub fn invocaciones_usadas(&self) -> u64 {
        self.invocaciones_en_fases().saturating_add(self.invocaciones_cierre)
    }

    pub(crate) fn invocaciones_en_fases(&self) -> u64 {
        self.tareas.iter().flat_map(|t| &t.uso_intentos)
            .filter_map(|uso| uso.uso_observado.as_ref())
            .map(UsoObservado::invocaciones).fold(0, u64::saturating_add)
    }

    pub fn conciliar_uso_cierre(&mut self, invocaciones: u64) {
        self.invocaciones_reservadas = self.invocaciones_reservadas.saturating_sub(self.invocaciones_cierre)
            .saturating_add(invocaciones);
        self.invocaciones_cierre = invocaciones;
    }

    pub fn presupuesto_agotado(&self) -> bool {
        self.politica.max_invocaciones.is_some_and(|max| self.invocaciones_usadas() >= max)
    }

    pub fn fallo_por_presupuesto(&self) -> bool {
        self.tareas.iter().any(|t| t.estado == EstadoTarea::Fallida && t.motivo == AGOTADO)
    }

    pub(crate) fn fallar_por_presupuesto(&mut self, i: usize) {
        let t = &mut self.tareas[i];
        t.estado = EstadoTarea::Fallida;
        t.intento_aprobado = false;
        t.espera_cuota = None;
        t.motivo = AGOTADO.into();
    }

    pub(crate) fn liquidar_intento(&mut self, i: usize, ev: &EvidenciaCorrida, data: Option<&Path>) {
        self.liquidar_uso(i, &ev.run_id, Some(ev), data);
    }

    pub(crate) fn liquidar_uso(&mut self, i: usize, run: &str, ev: Option<&EvidenciaCorrida>, data: Option<&Path>) {
        if let Some(uso) = self.tareas[i].uso_intentos.iter_mut().find(|u| u.mision == run) {
            let observado = if ev.is_none_or(|ev| ev.receipts.is_empty() && (data.is_none() || ev.provider_invocations == 0)) {
                uso.uso_observado.clone().unwrap_or_else(|| uso_documentado(data, run, ev))
            } else {
                uso_documentado(data, run, ev)
            };
            self.invocaciones_reservadas = self.invocaciones_reservadas
                .saturating_sub(uso.reservadas).saturating_add(observado.invocaciones());
            guardar_uso(uso, observado);
        }
    }
}

fn guardar_uso(uso: &mut UsoIntento, observado: UsoObservado) {
    uso.reservadas = observado.invocaciones();
    uso.reservadas_por_proveedor = observado.invocaciones_por_proveedor.clone();
    uso.uso_observado = Some(observado);
}

pub(crate) fn uso_documentado(data: Option<&Path>, run: &str, evidencia: Option<&EvidenciaCorrida>) -> UsoObservado {
    if let Some(ev) = evidencia.filter(|ev| !ev.receipts.is_empty()) {
        return UsoObservado::desde_recibos(&ev.receipts);
    }
    let mut actividad_por_rol = BTreeMap::<_, (u64, u64, bool)>::new();
    if let Some(actividad) = data.and_then(|data| crate::actividad_corrida::leer(data, run, 0).ok()) {
        for paso in actividad.pasos {
            if let Some(agente) = paso.agente {
                let (inicios, fines, salida) = actividad_por_rol.entry((agente, paso.rol)).or_default();
                match paso.tipo.as_str() {
                    "invocacion_inicio" => *inicios += 1,
                    "fin" => *fines += 1,
                    "salida" => *salida = true,
                    _ => {}
                }
            }
        }
    }
    let mut invocaciones_por_proveedor = BTreeMap::new();
    for ((agente, _), (inicios, fines, salida)) in actividad_por_rol {
        let cantidad = inicios.max(fines).max(u64::from(salida));
        if cantidad > 0 { *invocaciones_por_proveedor.entry(agente).or_default() += cantidad; }
    }
    let mut observado = UsoObservado { invocaciones_por_proveedor, duracion_ms: None, rtk_tokens_ahorrados: None };
    let total = evidencia.map_or(0, |ev| u64::from(ev.provider_invocations));
    let sin_atribuir = total.saturating_sub(observado.invocaciones());
    if sin_atribuir > 0 {
        observado.invocaciones_por_proveedor.insert("sin_identificar".into(), sin_atribuir);
    }
    observado
}

pub(crate) fn recalcular(o: &mut Objetivo, data: &Path) {
    if let Ok(Some(cierre)) = crate::cierre_proyecto::leer(data, &o.id) {
        o.invocaciones_cierre = o.invocaciones_cierre.max(cierre.invocaciones());
    }
    let mut total = o.invocaciones_cierre;
    for tarea in &mut o.tareas {
        for uso in &mut tarea.uso_intentos {
            if tarea.estado != EstadoTarea::EnCurso || tarea.mision.as_deref() != Some(&uso.mision) {
                let observado = uso.uso_observado.take().unwrap_or_else(|| {
                    let ev = crate::objetivo_resultado::leer_evidencia(data, &uso.mision).ok().flatten();
                    uso_documentado(Some(data), &uso.mision, ev.as_ref())
                });
                guardar_uso(uso, observado);
            }
            total = total.saturating_add(uso.reservadas);
        }
    }
    o.invocaciones_reservadas = total;
    if o.cancelado || o.vencido { return; }
    let agotado = o.presupuesto_agotado();
    for i in 0..o.tareas.len() {
        if o.tareas[i].estado != EstadoTarea::EsperandoAprobacion || !o.tareas[i].motivo.starts_with(BLOQUEO_LEGADO) {
            continue;
        }
        if agotado {
            o.fallar_por_presupuesto(i);
        } else if o.permite_intento(i) {
            let t = &mut o.tareas[i];
            t.estado = EstadoTarea::Pendiente;
            t.intento_aprobado = true;
            t.motivo = if t.checkpoint.is_some() { "En cola para reanudar desde el punto de control" }
                else { "En cola para reanudar la fase" }.into();
        } else {
            continue;
        }
        o.pausado = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actividad_cuenta_invocaciones_interrumpidas_sin_duplicar_su_fin() {
        let dir = std::env::temp_dir().join(format!("uso-actividad-{}", uuid::Uuid::new_v4()));
        let pasos = ["invocacion_inicio", "fin", "invocacion_inicio", "salida"].map(|tipo| {
            serde_json::from_value(serde_json::json!({
                "id": tipo, "tipo": tipo, "titulo": tipo, "fallo": false, "en_curso": false,
                "agente": "codex"
            })).unwrap()
        });
        crate::actividad_corrida::agregar_eventos(&dir, "intento", &pasos).unwrap();
        let uso = uso_documentado(Some(&dir), "intento", None);
        assert_eq!(uso.invocaciones_por_proveedor, BTreeMap::from([("codex".into(), 2)]));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
