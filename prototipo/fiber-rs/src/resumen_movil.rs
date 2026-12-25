//! Resumen de proyectos para el teléfono: solo textos legibles y las acciones que el motor admite.
//!
//! Nunca incluye manifiestos, rutas del equipo, instrucciones, registros ni diferencias de código. Los archivos se nombran solo con su ruta relativa.

use std::path::Path;

use serde::Serialize;

use crate::ahora_fase::{lenguaje_llano, ruta_publicable, texto_publicable};
use crate::avance_fase::{avance_fase_tarea, EstadoPasoPlan};
use crate::cuota_espera::{formatear_hora_local, nombre_proveedor};
use crate::objetivos::{EstadoObjetivo, EstadoTarea, Objetivo, Tarea};
use crate::objetivos_store::JsonObjetivosStore;

mod fase;
pub use fase::{captura, detalle_fase, ArchivoMovil, CapturaMovil, CapturaRegistrada, DetalleFaseMovil, RevisionMovil};

const MAX_TITULO: usize = 160;
const MAX_DETALLE: usize = 600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoFaseMovil { Verificada, EnCurso, Atencion, Pendiente, Descartada }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoProyectoMovil { Trabajando, Atencion, Pausado, EnEspera, Terminado, Cancelado }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccionMovil { Continuar, VolverAAuditar, Pausar, CancelarFase }

impl AccionMovil {
    pub fn desde(nombre: &str) -> Option<Self> {
        match nombre {
            "continuar" => Some(Self::Continuar),
            "volver_a_auditar" => Some(Self::VolverAAuditar),
            "pausar" => Some(Self::Pausar),
            "cancelar_fase" => Some(Self::CancelarFase),
            _ => None,
        }
    }
}

/// Acción que el motor acepta ahora mismo. `fase` falta cuando actúa sobre el proyecto entero.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AccionPosible {
    pub accion: AccionMovil,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fase: Option<String>,
    pub usa_cuota: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FaseMovil {
    pub id: String,
    pub titulo: String,
    pub estado: EstadoFaseMovil,
}

/// Pregunta del agente. `mision` identifica la corrida que la hizo: al responder tiene que seguir siendo la misma.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PreguntaMovil {
    pub mision: String,
    pub texto: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AvisoMovil {
    pub fase: String,
    pub titulo: String,
    pub detalle: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revisor: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pregunta: Option<PreguntaMovil>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct GrupoMovil {
    pub id: String,
    pub titulo: String,
    pub ronda: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProyectoMovil {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grupo: Option<GrupoMovil>,
    pub id: String,
    pub titulo: String,
    pub estado: EstadoProyectoMovil,
    pub creado_en: String,
    pub fases: Vec<FaseMovil>,
    /// Posición de la fase que importa ahora: la que pide atención, la que trabaja o la siguiente.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fase_actual: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ahora: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agente: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aviso: Option<AvisoMovil>,
    pub acciones: Vec<AccionPosible>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PasoMovil {
    pub texto: String,
    pub estado: EstadoPasoPlan,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct EventoMovil {
    pub texto: String,
    pub cantidad: usize,
    pub fallo: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub momento_ms: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DetalleMovil {
    #[serde(flatten)]
    pub proyecto: ProyectoMovil,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inicio_ms: Option<u64>,
    pub pasos: Vec<PasoMovil>,
    pub eventos: Vec<EventoMovil>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pruebas_pasadas: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub archivos_cambiados: Option<usize>,
}

/// Lista los proyectos vigentes. Es de solo lectura.
pub fn listar(data: &Path, trabajando: &dyn Fn(&str) -> bool) -> Result<Vec<ProyectoMovil>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let grupos = agrupar(&objetivos);
    let activas: std::collections::HashSet<_> = objetivos.iter()
        .filter(|o| !o.cancelado).filter_map(carpeta).collect();
    Ok(objetivos.iter().zip(grupos)
        .filter(|(o, _)| !o.cancelado || !carpeta(o).is_some_and(|ruta| activas.contains(ruta)))
        .map(|(o, grupo)| {
        let mut proyecto = resumir(data, o, trabajando(&o.id));
        proyecto.grupo = grupo;
        proyecto
    }).collect())
}

fn carpeta(o: &Objetivo) -> Option<&str> {
    let mut rutas = o.tareas.iter().flat_map(|t| &t.entrada.variantes).map(|v| {
        v.manifiesto["project"]["repo"].as_str()
            .map(|ruta| ruta.trim().trim_end_matches(['/', char::from(92)]))
            .filter(|ruta| !ruta.is_empty())
    });
    let primera = rutas.next()??;
    rutas.all(|ruta| ruta == Some(primera)).then_some(primera)
}

fn agrupar(objetivos: &[Objetivo]) -> Vec<Option<GrupoMovil>> {
    let mut carpetas = std::collections::HashMap::new();
    for (i, o) in objetivos.iter().enumerate() {
        if let Some(ruta) = carpeta(o) {
            carpetas.entry(ruta).or_insert_with(Vec::new).push(i);
        }
    }
    let mut grupos = vec![None; objetivos.len()];
    for indices in carpetas.values_mut() {
        if indices.iter().any(|&i| !objetivos[i].cancelado) {
            indices.retain(|&i| !objetivos[i].cancelado);
        }
        if indices.len() < 2 { continue }
        indices.sort_by_key(|&i| &objetivos[i].creado_en);
        let primero = &objetivos[indices[0]];
        for (n, &i) in indices.iter().enumerate() {
            grupos[i] = Some(GrupoMovil {
                id: primero.id.clone(),
                titulo: recortar(&primero.titulo, MAX_TITULO),
                ronda: n + 1,
            });
        }
    }
    grupos
}

/// Detalle de un proyecto con lo que ocurre en su fase actual. Es de solo lectura.
pub fn detalle(data: &Path, id: &str, trabajando: bool) -> Result<Option<DetalleMovil>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    Ok(objetivos.iter().position(|o| o.id == id).map(|i| {
        let mut resultado = detallar(data, &objetivos[i], trabajando);
        resultado.proyecto.grupo = agrupar(&objetivos).swap_remove(i);
        resultado
    }))
}

pub(crate) fn detallar(data: &Path, o: &Objetivo, trabajando: bool) -> DetalleMovil {
    let mut salida = detalle_breve(data, o, resumir(data, o, trabajando));
    let Some(indice) = salida.proyecto.fase_actual else { return salida };
    let tarea = &o.tareas[indice];
    let vista = avance_fase_tarea(data, o, tarea, indice);
    salida.pasos = vista.avance.pasos.iter()
        .filter(|p| texto_publicable(&p.texto))
        .map(|p| PasoMovil { texto: recortar(&p.texto, MAX_TITULO), estado: p.estado.clone() })
        .collect();
    salida.eventos = vista.ahora.ultimos_eventos.iter()
        .map(|e| EventoMovil { texto: recortar(&e.texto, MAX_TITULO), cantidad: e.cantidad, fallo: e.fallo, momento_ms: e.ultimo_ts })
        .collect();
    salida.pruebas_pasadas = vista.avance.pruebas_pasadas;
    if let Some(mision) = tarea.mision.as_deref() {
        salida.inicio_ms = crate::actividad_corrida::leer_resumen(data, mision).ok()
            .and_then(|a| a.pasos.iter().filter_map(|p| p.ts).min());
    }
    salida
}

/// Detalle sin pasos ni eventos: calcularlos recorre todo el registro de la corrida.
pub(crate) fn detalle_breve(data: &Path, o: &Objetivo, proyecto: ProyectoMovil) -> DetalleMovil {
    let archivos_cambiados = proyecto.fase_actual
        .and_then(|i| o.tareas[i].mision.as_deref())
        .and_then(|m| crate::objetivo_resultado::leer_evidencia(data, m).ok().flatten())
        .map(|e| e.changed_files.len());
    DetalleMovil { proyecto, inicio_ms: None, pasos: vec![], eventos: vec![], pruebas_pasadas: None, archivos_cambiados }
}

fn revisando(data: &Path, t: &Tarea) -> bool {
    t.estado == EstadoTarea::AuditoriaIncompleta
        && t.mision.as_deref()
            .and_then(|m| crate::actividad_corrida::paso_vivo(data, m))
            .is_some_and(|p| p.tipo == "auditoria" || p.rol.as_deref() == Some("auditor"))
}

fn estado_fase(data: &Path, t: &Tarea) -> EstadoFaseMovil {
    match t.estado {
        EstadoTarea::Verificada => EstadoFaseMovil::Verificada,
        EstadoTarea::EnCurso => EstadoFaseMovil::EnCurso,
        EstadoTarea::Pendiente => EstadoFaseMovil::Pendiente,
        EstadoTarea::Descartada => EstadoFaseMovil::Descartada,
        EstadoTarea::AuditoriaIncompleta if revisando(data, t) => EstadoFaseMovil::EnCurso,
        _ => EstadoFaseMovil::Atencion,
    }
}

fn titulo_fase(t: &Tarea, indice: usize) -> String {
    t.entrada.variantes.get(t.variante)
        .and_then(|v| v.manifiesto["datos_proyecto"]["plan_fase"]["titulo"].as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| format!("Fase {}", indice + 1), |s| recortar(s, MAX_TITULO))
}

pub(crate) fn resumir(data: &Path, o: &Objetivo, trabajando: bool) -> ProyectoMovil {
    let vigente = !o.cancelado && !o.vencido;
    let fases: Vec<FaseMovil> = o.tareas.iter().enumerate()
        .map(|(i, t)| FaseMovil { id: t.entrada.id.clone(), titulo: titulo_fase(t, i), estado: estado_fase(data, t) })
        .collect();
    let posicion = |estado| fases.iter().position(|f| f.estado == estado);
    let en_curso = posicion(EstadoFaseMovil::EnCurso);
    let atencion = posicion(EstadoFaseMovil::Atencion).filter(|_| vigente);
    let estado = if o.cancelado { EstadoProyectoMovil::Cancelado }
        else if o.estado() == EstadoObjetivo::Verificado { EstadoProyectoMovil::Terminado }
        else if atencion.is_some() || o.vencido { EstadoProyectoMovil::Atencion }
        else if en_curso.is_some() || trabajando { EstadoProyectoMovil::Trabajando }
        else if o.pausado { EstadoProyectoMovil::Pausado }
        else { EstadoProyectoMovil::EnEspera };
    let fase_actual = atencion.or(en_curso)
        .or_else(|| posicion(EstadoFaseMovil::Pendiente))
        .or_else(|| fases.iter().rposition(|f| f.estado == EstadoFaseMovil::Verificada));
    let (ahora, agente) = match en_curso.filter(|_| vigente) {
        Some(i) => {
            let vista = avance_fase_tarea(data, o, &o.tareas[i], i);
            (Some(recortar(&vista.ahora.frase, MAX_TITULO)).filter(|s| !s.is_empty()), Some(nombre_proveedor(&vista.agente_constructor)))
        }
        None => (espera(o), None),
    };
    ProyectoMovil {
        grupo: None,
        id: o.id.clone(),
        titulo: recortar(&o.titulo, MAX_TITULO),
        estado,
        creado_en: o.creado_en.clone(),
        fase_actual,
        ahora,
        agente,
        aviso: aviso(o, atencion),
        acciones: acciones(o, &fases, trabajando),
        fases,
    }
}

fn espera(o: &Objetivo) -> Option<String> {
    if o.cancelado || o.vencido || o.pausado { return None; }
    let e = o.tareas.iter().find(|t| t.esperando_cuota())?.espera_cuota.as_ref()?;
    let agente = nombre_proveedor(&e.agente);
    Some(if e.hora_conocida { format!("Esperando cuota de {agente} hasta las {}", formatear_hora_local(e.hasta_unix)) }
        else { format!("Esperando cuota de {agente}") })
}

fn revisor(t: &Tarea) -> Option<String> {
    let v = t.entrada.variantes.get(t.variante)?;
    serde_json::from_value::<crate::mission::ManifiestoMision>(v.manifiesto.clone()).ok()
        .map(|m| nombre_proveedor(m.agente_auditor()))
}

fn aviso(o: &Objetivo, atencion: Option<usize>) -> Option<AvisoMovil> {
    let t = &o.tareas[atencion?];
    let (titulo, respaldo) = if crate::cerebro::preguntas::esperando(t) {
        ("Hay una pregunta por responder", "Quimera necesita una respuesta tuya para seguir. Se responde en la Mac.")
    } else { match t.estado {
        EstadoTarea::AuditoriaIncompleta =>
            ("La revisión quedó incompleta", "Los cambios están listos. Falta que el revisor termine de leerlos."),
        EstadoTarea::FallidaAuditoria =>
            ("La revisión pidió correcciones", "El revisor encontró algo que hay que corregir antes de seguir."),
        EstadoTarea::Fallida if t.agoto_por_pruebas() =>
            ("Las pruebas fallaron", "El agente agotó sus intentos sin que todas las pruebas pasaran."),
        EstadoTarea::Parcial => ("La fase quedó a medias", "Hay trabajo guardado. Al continuar se retoma desde ahí."),
        EstadoTarea::Bloqueada => ("La fase quedó bloqueada", "Quimera no puede seguir sin que revises la causa."),
        EstadoTarea::EsperandoAprobacion => ("La fase se detuvo", "Quimera necesita tu decisión para seguir."),
        _ => ("No se pudo completar la fase", "Podés continuar desde el último trabajo guardado."),
    } };
    Some(AvisoMovil {
        fase: t.entrada.id.clone(),
        titulo: titulo.into(),
        detalle: causa(&t.motivo).unwrap_or_else(|| recortar(&lenguaje_llano(sin_prefijo(&t.motivo), respaldo), MAX_DETALLE)),
        revisor: (t.estado == EstadoTarea::AuditoriaIncompleta).then(|| revisor(t)).flatten(),
        pregunta: pregunta(t),
    })
}

fn pregunta(t: &Tarea) -> Option<PreguntaMovil> {
    let (texto, mision) = crate::cerebro::preguntas::vigente(t)?;
    Some(PreguntaMovil { mision: mision.into(), texto: limpiar_lineas(texto) })
}

/// Quita secretos y rutas de la Mac sin juntar los renglones: una pregunta con opciones se lee por partes.
fn limpiar_lineas(texto: &str) -> String {
    let lineas: Vec<_> = texto.lines().map(|l| crate::pregunta_fase::limpiar_texto_seguro(l, usize::MAX)).collect();
    lineas.join("\n").trim().to_owned()
}

/// Datos con los que el motor registra la respuesta. La carpeta sale del plan guardado, nunca del teléfono.
/// `None` cuando la pregunta ya se respondió, cambió o el proyecto se cerró.
pub fn datos_respuesta(data: &Path, id: &str, fase: &str, mision: &str, respuesta: &str) -> Result<Option<serde_json::Value>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let Some(o) = objetivos.iter().find(|o| o.id == id && !o.cancelado && !o.vencido) else { return Ok(None) };
    let Some(t) = o.tareas.iter().find(|t| t.entrada.id == fase) else { return Ok(None) };
    if crate::cerebro::preguntas::vigente(t).is_none_or(|(_, vigente)| vigente != mision) { return Ok(None); }
    let repo = t.entrada.variantes.get(t.variante)
        .and_then(|v| v.manifiesto["project"]["repo"].as_str())
        .ok_or("El plan no indica la carpeta del proyecto")?;
    Ok(Some(serde_json::json!({ "repo": repo, "objetivo": id, "tarea": fase, "mision": mision, "respuesta": respuesta })))
}

fn sin_prefijo(motivo: &str) -> &str {
    motivo.strip_prefix("BLOQUEO:").or_else(|| motivo.strip_prefix("SILENCIO:")).unwrap_or(motivo).trim()
}

/// Causas frecuentes cuyo texto original no es apto para mostrarse.
fn causa(motivo: &str) -> Option<String> {
    let texto = if motivo.contains("AUDIT_DIFF_TRUNCADO") {
        "El cambio es muy grande y el revisor no pudo leerlo completo. Al volver a auditar se revisa por partes."
    } else if motivo.contains("ViolacionAlcance") || motivo.starts_with("Violación de alcance") {
        "El agente tocó archivos que no le correspondían y Quimera descartó ese intento."
    } else if motivo.starts_with("CEREBRO_CUPOS_ESPERA:") || motivo.contains("QUOTA_EXHAUSTED") {
        "El agente alcanzó el límite de uso de su cuenta."
    } else if motivo.contains("presupuesto de invocaciones agotado") || motivo.contains("BUDGET_EXHAUSTED") {
        "Se agotaron las llamadas previstas para esta fase. Continuar autoriza un intento más."
    } else if motivo.starts_with("SILENCIO:") {
        "El agente dejó de responder y Quimera lo detuvo."
    } else if motivo.starts_with("Corrida interrumpida") {
        "La corrida se interrumpió. El trabajo guardado sigue disponible."
    } else if motivo.starts_with("Misión cancelada por el operador") {
        "Cancelaste esta fase. Podés continuarla cuando querás."
    } else { return None };
    Some(texto.into())
}

fn acciones(o: &Objetivo, fases: &[FaseMovil], trabajando: bool) -> Vec<AccionPosible> {
    if o.cancelado || o.vencido || o.estado() == EstadoObjetivo::Verificado { return vec![]; }
    let mut salida = vec![];
    let mut agregar = |accion, fase: Option<&Tarea>, usa_cuota|
        salida.push(AccionPosible { accion, fase: fase.map(|t| t.entrada.id.clone()), usa_cuota });
    let mut decision = false;
    for (t, f) in o.tareas.iter().zip(fases) {
        if f.estado != EstadoFaseMovil::Atencion { continue; }
        decision = true;
        if t.estado == EstadoTarea::AuditoriaIncompleta { agregar(AccionMovil::VolverAAuditar, Some(t), true); }
        else if crate::fases_integracion::admite_reintento(o, t) { agregar(AccionMovil::Continuar, Some(t), true); }
    }
    let activa = o.tareas.iter().find(|t| t.estado == EstadoTarea::EnCurso);
    if o.pausado {
        if !decision && activa.is_none() { agregar(AccionMovil::Continuar, None, true); }
    } else if activa.is_some() || trabajando {
        agregar(AccionMovil::Pausar, None, false);
    }
    if let Some(t) = activa { agregar(AccionMovil::CancelarFase, Some(t), false); }
    salida
}

fn recortar(texto: &str, maximo: usize) -> String {
    let limpio = texto.split_whitespace().collect::<Vec<_>>().join(" ");
    if limpio.chars().count() <= maximo { return limpio; }
    let mut corto: String = limpio.chars().take(maximo - 1).collect();
    corto.truncate(corto.trim_end().len());
    corto + "…"
}

#[cfg(test)]
#[path = "resumen_movil/tests.rs"]
pub(crate) mod tests;
