//! Resumen determinista de proyectos y fases para «Hoy simple».
//!
//! Arma en Rust la causa concreta de la última fase relevante de cada objetivo,
//! su categoría visual, si necesita atención del operador y su única acción
//! recomendada, reutilizando los datos persistidos (`Objetivo`, `EvidenciaCorrida`,
//! `ActividadCorrida` y `CierreProyecto`). No llama a ningún modelo.

mod razon;
#[cfg(test)]
mod tests;

use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actividad_corrida::ActividadCorrida;
use crate::cierre_proyecto::{CierreProyecto, EstadoCierre};
use crate::evidence::EvidenciaCorrida;
use crate::objetivos::{EstadoObjetivo, EstadoTarea, Objetivo, Tarea};
use crate::objetivos_store::JsonObjetivosStore;

pub use razon::{
    contar_pruebas_fallidas, formatear_espera_cuota, razon_concreta_fase, RAZON_SIN_DATO,
};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum CategoriaProyectoHoy {
    EnCurso,
    Fallo,
    Pausado,
    Terminado,
    SinFases,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AccionProyectoHoy {
    #[serde(rename = "Ir a la fase")]
    IrALaFase,
    #[serde(rename = "Reanudar")]
    Reanudar,
    #[serde(rename = "Volver a auditar")]
    VolverAAuditar,
    #[serde(rename = "Abrir")]
    Abrir,
    #[serde(rename = "Ver recorrido")]
    VerRecorrido,
}

impl AccionProyectoHoy {
    pub fn etiqueta(self) -> &'static str {
        match self {
            Self::IrALaFase => "Ir a la fase",
            Self::Reanudar => "Reanudar",
            Self::VolverAAuditar => "Volver a auditar",
            Self::Abrir => "Abrir",
            Self::VerRecorrido => "Ver recorrido",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenObjetivoHoy {
    pub objetivo_id: String,
    pub proyecto_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fase_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fase_indice: Option<usize>,
    pub total_fases: usize,
    pub categoria: CategoriaProyectoHoy,
    pub etiqueta_estado: String,
    pub razon: String,
    pub accion: AccionProyectoHoy,
    pub necesita_de_vos: bool,
    pub terminado: bool,
}

/// Calcula el resumen de todos los objetivos guardados en `data` (solo lectura).
pub fn resumen_objetivos_hoy(data: &Path) -> Result<Vec<ResumenObjetivoHoy>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let mut salida = Vec::with_capacity(objetivos.len());
    for objetivo in &objetivos {
        let cierre = crate::cierre_proyecto::leer(data, &objetivo.id).ok().flatten();
        let fase_elegida = seleccionar_fase_relevante(objetivo);
        // Una fase verificada sin fallo no usa su evidencia ni su registro, que pueden pesar varios MB.
        let mision_id = fase_elegida.filter(|(_, f)| f.estado != EstadoTarea::Verificada).and_then(|(_, f)| {
            f.mision
                .as_deref()
                .or_else(|| f.historial_misiones.last().map(String::as_str))
        });
        let evidencia = mision_id
            .and_then(|m| crate::objetivo_resultado::leer_evidencia(data, m).ok().flatten());
        let actividad = mision_id.and_then(|m| crate::actividad_corrida::leer(data, m, 0).ok());

        salida.push(resumir_objetivo(
            objetivo,
            cierre.as_ref(),
            evidencia.as_ref(),
            actividad.as_ref(),
        ));
    }
    Ok(salida)
}

/// Construye el resumen para un proyecto sin objetivos/fases registradas.
pub fn resumen_sin_fases(proyecto_id: &str) -> ResumenObjetivoHoy {
    ResumenObjetivoHoy {
        objetivo_id: String::new(),
        proyecto_id: proyecto_id.to_owned(),
        fase_id: None,
        fase_indice: None,
        total_fases: 0,
        categoria: CategoriaProyectoHoy::SinFases,
        etiqueta_estado: "Sin fases".into(),
        razon: "Sin fases registradas".into(),
        accion: AccionProyectoHoy::Abrir,
        necesita_de_vos: false,
        terminado: false,
    }
}

/// Construye el resumen determinista de un objetivo con su cierre, evidencia y actividad.
pub fn resumir_objetivo(
    objetivo: &Objetivo,
    cierre: Option<&CierreProyecto>,
    evidencia: Option<&EvidenciaCorrida>,
    actividad: Option<&ActividadCorrida>,
) -> ResumenObjetivoHoy {
    let proyecto_id = proyecto_id_de_objetivo(objetivo);
    let total_fases = objetivo.tareas.len();
    if total_fases == 0 {
        let mut vacio = resumen_sin_fases(&proyecto_id);
        vacio.objetivo_id = objetivo.id.clone();
        return vacio;
    }

    let elegida = seleccionar_fase_relevante(objetivo);
    let fase_indice = elegida.map(|(idx, _)| idx);
    let fase = elegida.map(|(_, t)| t);
    let fase_id = fase.map(|t| t.entrada.id.clone());

    if let Some((idx, activa)) = elegida.filter(|(_, t)| t.estado == EstadoTarea::EnCurso) {
        let nombre = titulo_corto_fase(activa, idx);
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::EnCurso,
            etiqueta_estado: "En marcha".into(),
            razon: format!("Fase {} de {total_fases} en curso · {nombre}", idx + 1),
            accion: AccionProyectoHoy::IrALaFase,
            necesita_de_vos: false,
            terminado: false,
        };
    }

    if !objetivo.cancelado {
        if let Some((_, aud)) = elegida.filter(|(_, t)| t.estado == EstadoTarea::AuditoriaIncompleta)
        {
            let razon = razon_concreta_fase(aud, evidencia, actividad, None);
            return ResumenObjetivoHoy {
                objetivo_id: objetivo.id.clone(),
                proyecto_id,
                fase_id,
                fase_indice,
                total_fases,
                categoria: CategoriaProyectoHoy::Fallo,
                etiqueta_estado: "Auditoría incompleta".into(),
                razon,
                accion: AccionProyectoHoy::VolverAAuditar,
                necesita_de_vos: true,
                terminado: false,
            };
        }
    }

    if let Some(c) = cierre.filter(|c| c.estado == EstadoCierre::Fallido) {
        let texto_err = c
            .error
            .as_deref()
            .or(c.error_recorrido.as_deref())
            .unwrap_or("");
        let razon = razon::razon_desde_texto_libre(texto_err, None, None)
            .unwrap_or_else(|| "El cierre del proyecto terminó con error".into());
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::Fallo,
            etiqueta_estado: "Falló".into(),
            razon,
            accion: AccionProyectoHoy::IrALaFase,
            necesita_de_vos: true,
            terminado: false,
        };
    }

    if !objetivo.cancelado {
        if let Some((_, mala)) = elegida.filter(|(_, t)| es_fase_con_fallo(t)) {
            let razon = razon_concreta_fase(mala, evidencia, actividad, None);
            return ResumenObjetivoHoy {
                objetivo_id: objetivo.id.clone(),
                proyecto_id,
                fase_id,
                fase_indice,
                total_fases,
                categoria: CategoriaProyectoHoy::Fallo,
                etiqueta_estado: "Falló".into(),
                razon,
                accion: AccionProyectoHoy::IrALaFase,
                necesita_de_vos: true,
                terminado: false,
            };
        }
    }

    if !objetivo.cancelado && !objetivo.vencido {
        if let Some(espera) = fase
            .filter(|t| t.estado == EstadoTarea::Pendiente)
            .and_then(|t| t.espera_cuota.as_ref())
            .or_else(|| {
                cierre
                    .filter(|c| c.estado == EstadoCierre::EsperaCuota)
                    .and_then(|c| c.espera.as_ref())
            })
        {
            return ResumenObjetivoHoy {
                objetivo_id: objetivo.id.clone(),
                proyecto_id,
                fase_id,
                fase_indice,
                total_fases,
                categoria: CategoriaProyectoHoy::Pausado,
                etiqueta_estado: "Pausado".into(),
                razon: formatear_espera_cuota(espera),
                accion: AccionProyectoHoy::IrALaFase,
                necesita_de_vos: false,
                terminado: false,
            };
        }
    }

    if !objetivo.cancelado && !objetivo.vencido {
        if let Some((idx, t)) =
            elegida.filter(|(_, t)| t.estado == EstadoTarea::EsperandoAprobacion)
        {
            let razon = razon::razon_concreta_si_hay_fallo(t, evidencia, actividad)
                .unwrap_or_else(|| format!("Esperando tu aprobación en la fase {}", idx + 1));
            return ResumenObjetivoHoy {
                objetivo_id: objetivo.id.clone(),
                proyecto_id,
                fase_id,
                fase_indice,
                total_fases,
                categoria: CategoriaProyectoHoy::Pausado,
                etiqueta_estado: "Pausado".into(),
                razon,
                accion: AccionProyectoHoy::IrALaFase,
                necesita_de_vos: true,
                terminado: false,
            };
        }
    }

    if objetivo.pausado
        && !objetivo.cancelado
        && !objetivo.vencido
        && objetivo.estado() != EstadoObjetivo::Verificado
    {
        let razon = objetivo
            .avisos
            .first()
            .and_then(|a| razon::razon_desde_texto_libre(a, None, None))
            .unwrap_or_else(|| {
                let n = fase_indice.map(|i| i + 1).unwrap_or(1);
                format!("Pausado en la fase {n} de {total_fases}")
            });
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::Pausado,
            etiqueta_estado: "Pausado".into(),
            razon,
            accion: AccionProyectoHoy::Reanudar,
            necesita_de_vos: true,
            terminado: false,
        };
    }

    if cierre.is_some_and(|c| c.estado == EstadoCierre::Terminado) {
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::Terminado,
            etiqueta_estado: "Terminado".into(),
            razon: plural_fases(total_fases, "integrada", "integradas"),
            accion: AccionProyectoHoy::VerRecorrido,
            necesita_de_vos: false,
            terminado: true,
        };
    }

    let verificadas = objetivo
        .tareas
        .iter()
        .filter(|t| t.estado == EstadoTarea::Verificada)
        .count();
    if objetivo.estado() == EstadoObjetivo::Verificado || verificadas == total_fases {
        let razon = if cierre.is_some() {
            "Preparando el cierre del proyecto".into()
        } else {
            plural_fases(verificadas, "verificada", "verificadas")
        };
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::Terminado,
            etiqueta_estado: "Terminado".into(),
            razon,
            accion: AccionProyectoHoy::IrALaFase,
            necesita_de_vos: false,
            terminado: true,
        };
    }

    if objetivo.cancelado || objetivo.vencido {
        return ResumenObjetivoHoy {
            objetivo_id: objetivo.id.clone(),
            proyecto_id,
            fase_id,
            fase_indice,
            total_fases,
            categoria: CategoriaProyectoHoy::SinFases,
            etiqueta_estado: if objetivo.cancelado {
                "Cancelado".into()
            } else {
                "Vencido".into()
            },
            razon: if objetivo.cancelado {
                "El plan fue cancelado".into()
            } else {
                "El plazo del objetivo venció".into()
            },
            accion: AccionProyectoHoy::Abrir,
            necesita_de_vos: false,
            terminado: false,
        };
    }

    let razon = if verificadas > 0 {
        format!("{verificadas} de {total_fases} fases listas")
    } else {
        plural_fases(total_fases, "pendiente", "pendientes")
    };
    ResumenObjetivoHoy {
        objetivo_id: objetivo.id.clone(),
        proyecto_id,
        fase_id,
        fase_indice,
        total_fases,
        categoria: CategoriaProyectoHoy::SinFases,
        etiqueta_estado: "Pendiente".into(),
        razon,
        accion: AccionProyectoHoy::IrALaFase,
        necesita_de_vos: false,
        terminado: false,
    }
}

fn es_fase_con_fallo(t: &Tarea) -> bool {
    matches!(
        t.estado,
        EstadoTarea::Fallida
            | EstadoTarea::FallidaAuditoria
            | EstadoTarea::Bloqueada
            | EstadoTarea::Parcial
    )
}

fn seleccionar_fase_relevante(objetivo: &Objetivo) -> Option<(usize, &Tarea)> {
    let buscar = |pred: fn(&Tarea) -> bool| {
        objetivo
            .tareas
            .iter()
            .position(pred)
            .map(|pos| (pos, &objetivo.tareas[pos]))
    };
    buscar(|t| t.estado == EstadoTarea::EnCurso)
        .or_else(|| buscar(|t| t.estado == EstadoTarea::AuditoriaIncompleta))
        .or_else(|| buscar(es_fase_con_fallo))
        .or_else(|| buscar(|t| t.estado == EstadoTarea::Pendiente && t.espera_cuota.is_some()))
        .or_else(|| buscar(|t| t.estado == EstadoTarea::EsperandoAprobacion))
        .or_else(|| buscar(|t| t.estado == EstadoTarea::Pendiente))
        .or_else(|| objetivo.tareas.iter().enumerate().next_back())
}

fn proyecto_id_de_objetivo(objetivo: &Objetivo) -> String {
    objetivo
        .tareas
        .iter()
        .find_map(|t| {
            t.entrada
                .variantes
                .get(t.variante)
                .or_else(|| t.entrada.variantes.first())
                .and_then(|v| v.manifiesto.pointer("/project/id"))
                .and_then(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default()
}

fn titulo_corto_fase(tarea: &Tarea, idx: usize) -> String {
    let del_plan = tarea
        .entrada
        .variantes
        .get(tarea.variante)
        .or_else(|| tarea.entrada.variantes.first())
        .and_then(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase/titulo"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let base = del_plan.unwrap_or(tarea.entrada.criterio.trim());
    if base.is_empty() {
        return format!("Fase {}", idx + 1);
    }
    let primera = base.lines().next().unwrap_or(base).trim();
    if primera.chars().count() > 64 {
        let mut s: String = primera.chars().take(63).collect();
        s.push('…');
        s
    } else {
        primera.to_owned()
    }
}

fn plural_fases(n: usize, singular: &str, plural: &str) -> String {
    if n == 1 {
        format!("1 fase {singular}")
    } else {
        format!("{n} fases {plural}")
    }
}
