//! Portada de «Hoy» en el escritorio: qué proyecto protagoniza la pantalla y qué se puede hacer con él.
//!
//! Usa el mismo resumen que el teléfono para que ambos cuenten lo mismo. Es de solo lectura.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::cierre_proyecto::EstadoCierre;
use crate::objetivos::{EstadoTarea, Objetivo};
use crate::objetivos_store::JsonObjetivosStore;
use crate::resumen_movil::{detallar, resumir, AvisoMovil, DetalleMovil, EstadoProyectoMovil, ProyectoMovil};

/// Objetivo visible en Hoy. Uno sin actividad reciente se queda en la lista y no ocupa la portada en rojo.
#[derive(Clone, Debug, Deserialize)]
pub struct CandidatoHoy {
    pub objetivo: String,
    #[serde(default)]
    pub antiguo: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPortada { Trabajando, TeNecesita, Reposo }

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PortadaHoy {
    pub estado: EstadoPortada,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub foco: Option<DetalleMovil>,
    /// En el orden en que se pidieron. Los cancelados y los que ya no existen no aparecen.
    pub proyectos: Vec<ProyectoMovil>,
    pub listos: usize,
    /// Explica el reposo sin afirmar que todo terminó cuando hay algo esperando.
    pub reposo: String,
}

pub fn portada(data: &Path, candidatos: &[CandidatoHoy], trabajando: &dyn Fn(&str) -> bool) -> Result<PortadaHoy, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let mut vistos: Vec<(&Objetivo, bool, ProyectoMovil)> = candidatos.iter()
        .filter_map(|c| objetivos.iter().find(|o| o.id == c.objetivo).map(|o| (o, c.antiguo)))
        .map(|(o, antiguo)| {
            let mut p = resumir(data, o, trabajando(&o.id));
            completar(data, o, &mut p);
            (o, antiguo, p)
        })
        .collect();
    vistos.retain(|(_, _, p)| p.estado != EstadoProyectoMovil::Cancelado);
    // Primero lo que espera una decisión: es lo único que no avanza solo.
    let elegido = vistos.iter().find(|(_, antiguo, p)| p.estado == EstadoProyectoMovil::Atencion && !antiguo)
        .or_else(|| vistos.iter().find(|(_, _, p)| p.estado == EstadoProyectoMovil::Trabajando));
    let foco = elegido.map(|(o, _, p)| {
        let mut d = detallar(data, o, trabajando(&o.id));
        d.proyecto = p.clone();
        d
    });
    let estado = match foco.as_ref().map(|f| f.proyecto.estado) {
        Some(EstadoProyectoMovil::Atencion) => EstadoPortada::TeNecesita,
        Some(_) => EstadoPortada::Trabajando,
        None => EstadoPortada::Reposo,
    };
    let proyectos: Vec<ProyectoMovil> = vistos.into_iter().map(|(_, _, p)| p).collect();
    Ok(PortadaHoy {
        estado,
        foco,
        listos: proyectos.iter().filter(|p| p.estado == EstadoProyectoMovil::Terminado).count(),
        reposo: reposo(&proyectos),
        proyectos,
    })
}

/// Lo que solo se resuelve en el escritorio: el cierre que falló y el plan cuyo plazo venció.
fn completar(data: &Path, o: &Objetivo, p: &mut ProyectoMovil) {
    if o.vencido && !o.cancelado && p.aviso.is_none() && p.estado == EstadoProyectoMovil::Atencion {
        p.estado = EstadoProyectoMovil::EnEspera;
        p.ahora = Some("El plazo del plan venció".into());
        return;
    }
    if p.estado != EstadoProyectoMovil::Terminado { return; }
    let Some(cierre) = crate::cierre_proyecto::leer(data, &o.id).ok().flatten() else { return };
    if cierre.estado != EstadoCierre::Fallido { return; }
    p.estado = EstadoProyectoMovil::Atencion;
    p.aviso = Some(AvisoMovil {
        fase: o.tareas.iter().rev().find(|t| t.estado == EstadoTarea::Verificada).map(|t| t.entrada.id.clone()).unwrap_or_default(),
        titulo: "El cierre no terminó".into(),
        detalle: crate::hoy_resumen::resumir_objetivo(o, Some(&cierre), None, None).razon,
        revisor: None,
    });
}

fn reposo(proyectos: &[ProyectoMovil]) -> String {
    let cuantos = |e| proyectos.iter().filter(|p| p.estado == e).count();
    if let Some(espera) = proyectos.iter().filter_map(|p| p.ahora.as_deref()).find(|a| a.starts_with("Esperando cuota")) {
        return format!("{espera}. Quimera sigue por su cuenta cuando se pueda.");
    }
    match (cuantos(EstadoProyectoMovil::Atencion), cuantos(EstadoProyectoMovil::Pausado)) {
        (0, 0) => "Ningún agente tiene trabajo. Contá un problema y Quimera arma el plan.".into(),
        (0, 1) => "Hay un proyecto en pausa. Lo podés retomar cuando querás.".into(),
        (0, n) => format!("Hay {n} proyectos en pausa. Los podés retomar cuando querás."),
        (1, _) => "Queda un proyecto detenido hace días. Está en la lista, por si lo querés retomar.".into(),
        (n, _) => format!("Quedan {n} proyectos detenidos hace días. Están en la lista, por si los querés retomar."),
    }
}

#[cfg(test)]
#[path = "portada_hoy/tests.rs"]
mod tests;
