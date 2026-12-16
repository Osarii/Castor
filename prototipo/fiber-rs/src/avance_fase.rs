//! Avance vivo de una fase contra los `pasos` de su plan y los supuestos del agente.
//!
//! El agente constructor puede reportar su progreso en `.quimera/avance.json` dentro de la
//! carpeta de trabajo de la corrida (carpeta reservada y excluida de los commits y la auditoría).
//! Si el archivo no existe o está roto, todo sigue funcionando igual sin error.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::actividad_corrida::{ActividadCorrida, PasoActividad};
use crate::evidence::EvidenciaCorrida;
use crate::mission::ManifiestoMision;
use crate::objetivos::{EstadoTarea, Objetivo, Tarea};
use crate::objetivos_store::JsonObjetivosStore;
use crate::planificacion_fases::FasePrevista;

/// Ruta relativa dentro de la carpeta de trabajo de la corrida (fuera de lo que se integra).
pub const ARCHIVO_AVANCE: &str = ".quimera/avance.json";

const MAX_BYTES_AVANCE: u64 = 32 * 1024;
const MAX_SUPUESTOS: usize = 20;
const MAX_CHARS_SUPUESTO: usize = 240;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPasoPlan {
    Hecho,
    EnCurso,
    Pendiente,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasoPlanAvance {
    pub indice: usize,
    pub texto: String,
    pub estado: EstadoPasoPlan,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evidencia: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ReporteAvance {
    #[serde(default)]
    pub paso_actual: Option<usize>,
    #[serde(default, alias = "pasos_terminados")]
    pub terminados: Vec<usize>,
    #[serde(default)]
    pub supuestos: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct EvidenciaAvance {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pruebas_pasadas: Option<usize>,
    #[serde(default)]
    pub tiene_captura: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct AvanceFase {
    pub tiene_reporte: bool,
    pub paso_actual: Option<usize>,
    pub pasos_hechos: usize,
    pub total_pasos: usize,
    pub pasos: Vec<PasoPlanAvance>,
    pub supuestos: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pruebas_pasadas: Option<usize>,
    #[serde(default)]
    pub tiene_captura: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AvanceFaseActiva {
    pub objetivo_id: String,
    pub objetivo_titulo: String,
    pub proyecto_id: String,
    pub tarea_id: String,
    pub fase_indice: usize,
    pub total_fases: usize,
    pub fase_titulo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mision_id: Option<String>,
    pub agente_constructor: String,
    pub agente_revisor: String,
    pub avance: AvanceFase,
    #[serde(default)]
    pub ahora: crate::ahora_fase::ResumenAhora,
}

/// Instrucción breve y compatible para el prompt del agente constructor.
/// Si el plan no tiene `pasos`, devuelve cadena vacía para no alterar corridas sin plan.
pub fn instruccion_prompt(plan: Option<&FasePrevista>) -> String {
    let Some(fase) = plan.filter(|f| !f.pasos.is_empty()) else {
        return String::new();
    };
    let ultimo = fase.pasos.len().saturating_sub(1);
    format!(
        "\nMientras construyes, puedes reportar tu avance en `{ARCHIVO_AVANCE}` (fuera de lo que se integra) con JSON breve: {{\"paso_actual\":0,\"terminados\":[],\"supuestos\":[]}}, usando índices de 0 a {ultimo} según `pasos` del plan y una frase corta por cada supuesto que tomes si el plan no lo especifica. Si no lo escribes, la fase sigue con normalidad."
    )
}

/// Lee `.quimera/avance.json` de manera tolerante: ausente, roto o inseguro = `None`, nunca error.
pub fn leer_reporte(carpeta_trabajo: &Path) -> Option<ReporteAvance> {
    let ruta = crate::scope_audit::ruta_segura(carpeta_trabajo, ARCHIVO_AVANCE).ok()?;
    let meta = fs::symlink_metadata(&ruta).ok()?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > MAX_BYTES_AVANCE {
        return None;
    }
    let contenido = fs::read_to_string(&ruta).ok()?;
    parsear_reporte(&contenido)
}

/// Parsea el contenido JSON del reporte de avance con tolerancia por campo.
pub fn parsear_reporte(contenido: &str) -> Option<ReporteAvance> {
    let valor: Value = serde_json::from_str(contenido.trim()).ok()?;
    let objeto = valor.as_object()?;
    let paso_actual = objeto
        .get("paso_actual")
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok());

    let terminados = objeto
        .get("terminados")
        .or_else(|| objeto.get("pasos_terminados"))
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_u64)
                .filter_map(|n| usize::try_from(n).ok())
                .collect()
        })
        .unwrap_or_default();

    let supuestos = objeto
        .get("supuestos")
        .and_then(Value::as_array)
        .map(|items| limpiar_supuestos(items.iter().filter_map(Value::as_str)))
        .unwrap_or_default();

    Some(ReporteAvance {
        paso_actual,
        terminados,
        supuestos,
    })
}

fn limpiar_supuestos<'a>(entradas: impl Iterator<Item = &'a str>) -> Vec<String> {
    let mut salida = Vec::new();
    let mut vistos = HashSet::new();
    for crudo in entradas {
        let limpio = crudo.split_whitespace().collect::<Vec<_>>().join(" ");
        if limpio.is_empty() {
            continue;
        }
        let redactado = crate::secretos::redactar(&limpio);
        let acotado: String = redactado.chars().take(MAX_CHARS_SUPUESTO).collect();
        let clave = acotado.to_lowercase();
        if vistos.insert(clave) {
            salida.push(acotado);
            if salida.len() >= MAX_SUPUESTOS {
                break;
            }
        }
    }
    salida
}

/// Combina los `pasos` del plan, el reporte del agente (si existe) y la evidencia disponible.
pub fn construir(
    plan_pasos: &[String],
    reporte: Option<&ReporteAvance>,
    evidencia: &EvidenciaAvance,
) -> AvanceFase {
    let total_pasos = plan_pasos.len();
    let mut terminados_validos: HashSet<usize> = HashSet::new();
    let mut supuestos = Vec::new();
    let mut paso_actual = None;

    if let Some(rep) = reporte {
        for &idx in &rep.terminados {
            if idx < total_pasos {
                terminados_validos.insert(idx);
            }
        }
        if let Some(idx) = rep.paso_actual {
            if idx < total_pasos && !terminados_validos.contains(&idx) {
                paso_actual = Some(idx);
            }
        }
        supuestos = limpiar_supuestos(rep.supuestos.iter().map(String::as_str));
    }

    let mut pasos: Vec<PasoPlanAvance> = plan_pasos
        .iter()
        .enumerate()
        .map(|(indice, texto)| {
            let estado = if terminados_validos.contains(&indice) {
                EstadoPasoPlan::Hecho
            } else if paso_actual == Some(indice) {
                EstadoPasoPlan::EnCurso
            } else {
                EstadoPasoPlan::Pendiente
            };
            PasoPlanAvance {
                indice,
                texto: texto.trim().to_owned(),
                estado,
                evidencia: Vec::new(),
            }
        })
        .collect();

    asignar_evidencia(&mut pasos, evidencia);

    let pasos_hechos = pasos
        .iter()
        .filter(|p| p.estado == EstadoPasoPlan::Hecho)
        .count();

    AvanceFase {
        tiene_reporte: reporte.is_some(),
        paso_actual,
        pasos_hechos,
        total_pasos,
        pasos,
        supuestos,
        pruebas_pasadas: evidencia.pruebas_pasadas,
        tiene_captura: evidencia.tiene_captura,
    }
}

fn asignar_evidencia(pasos: &mut [PasoPlanAvance], evidencia: &EvidenciaAvance) {
    let ultimo_hecho = pasos
        .iter()
        .rposition(|p| p.estado == EstadoPasoPlan::Hecho);
    let Some(ultimo_idx) = ultimo_hecho else {
        return;
    };

    if evidencia.tiene_captura {
        let mut asignada = false;
        for paso in pasos.iter_mut().filter(|p| p.estado == EstadoPasoPlan::Hecho) {
            if menciona_captura(&paso.texto) {
                paso.evidencia.push("captura".into());
                asignada = true;
            }
        }
        if !asignada {
            pasos[ultimo_idx].evidencia.push("captura".into());
        }
    }

    if let Some(cantidad) = evidencia.pruebas_pasadas.filter(|&n| n > 0) {
        let etiqueta = if cantidad == 1 {
            "1 prueba".to_string()
        } else {
            format!("{cantidad} pruebas")
        };
        let mut asignada = false;
        for paso in pasos.iter_mut().filter(|p| p.estado == EstadoPasoPlan::Hecho) {
            if menciona_pruebas(&paso.texto) {
                paso.evidencia.push(etiqueta.clone());
                asignada = true;
            }
        }
        if !asignada {
            pasos[ultimo_idx].evidencia.push(etiqueta);
        }
    }
}

fn menciona_captura(texto: &str) -> bool {
    let lower = texto.to_lowercase();
    ["captura", "pantalla", "vista", "interfaz", "ui", "diseño", "diseno", "visual"]
        .iter()
        .any(|p| lower.contains(p))
}

fn menciona_pruebas(texto: &str) -> bool {
    let lower = texto.to_lowercase();
    ["prueba", "test", "verific", "valid"]
        .iter()
        .any(|p| lower.contains(p))
}

/// Extrae evidencia resumida (pruebas que pasaron y captura) desde la actividad y/o resultado.
pub fn evidencia_desde_actividad(
    actividad: Option<&ActividadCorrida>,
    resultado: Option<&EvidenciaCorrida>,
) -> EvidenciaAvance {
    let mut pruebas_pasadas: Option<usize> = None;
    let mut tiene_captura = false;

    if let Some(act) = actividad {
        for paso in &act.pasos {
            if !paso.fallo && !paso.en_curso && es_evento_captura(paso) {
                tiene_captura = true;
            }
            if !paso.fallo && paso.codigo_salida.is_none_or(|c| c == 0) {
                if let Some(n) = extraer_pruebas_pasadas_paso(paso) {
                    pruebas_pasadas = Some(n);
                }
            }
        }
    }

    if let Some(ev) = resultado {
        if ev.after_capture_id.as_deref().is_some_and(|s| !s.trim().is_empty())
            || ev
                .extra
                .pointer("/evidencia_fase/despues/captura")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.trim().is_empty())
        {
            tiene_captura = true;
        }
        if pruebas_pasadas.is_none() {
            if let Some(salida) = ev.extra.get("tests_output").and_then(Value::as_str) {
                if let Some((pasan, fallan)) = contar_pruebas_en_texto(salida) {
                    if fallan == 0 && pasan > 0 {
                        pruebas_pasadas = Some(pasan);
                    }
                }
            }
        }
    }

    EvidenciaAvance {
        pruebas_pasadas,
        tiene_captura,
    }
}

fn es_evento_captura(paso: &PasoActividad) -> bool {
    paso.tipo == "captura_despues"
        || paso.titulo.to_lowercase().contains("captura")
}

fn extraer_pruebas_pasadas_paso(paso: &PasoActividad) -> Option<usize> {
    for campo in [paso.cuerpo.as_deref(), paso.subtitulo.as_deref(), Some(paso.titulo.as_str())]
        .into_iter()
        .flatten()
    {
        if let Some((pasan, fallan)) = contar_pruebas_en_texto(campo) {
            if fallan == 0 && pasan > 0 {
                return Some(pasan);
            }
        }
    }
    None
}

/// Detecta conteos de pruebas (`4 pass`, `4 passed`, `4 pasaron` y sus pares de fallo) en texto plano o con ANSI.
pub(crate) fn contar_pruebas_en_texto(texto: &str) -> Option<(usize, usize)> {
    let limpio = quitar_ansi(texto);
    let mut pasan: Option<usize> = None;
    let mut fallan: Option<usize> = None;
    let tokens: Vec<&str> = limpio
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    for ventana in tokens.windows(2) {
        let Ok(numero) = ventana[0].parse::<usize>() else {
            continue;
        };
        let palabra = ventana[1].to_ascii_lowercase();
        if matches!(palabra.as_str(), "pass" | "passed" | "pasaron") {
            pasan = Some(numero);
        } else if matches!(palabra.as_str(), "fail" | "failed" | "fallaron") {
            fallan = Some(numero);
        }
    }
    match (pasan, fallan) {
        (Some(p), Some(f)) => Some((p, f)),
        (Some(p), None) if p > 0 => Some((p, 0)),
        (None, Some(f)) if f > 0 => Some((0, f)),
        _ => None,
    }
}

fn quitar_ansi(texto: &str) -> String {
    let mut salida = String::with_capacity(texto.len());
    let mut chars = texto.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for sig in chars.by_ref() {
                if sig.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            salida.push(c);
        }
    }
    salida
}

/// Resuelve la carpeta de trabajo real de la fase (worktree aislado si existe, o repo del manifiesto).
pub fn directorio_trabajo_fase(
    data: &Path,
    run_id: Option<&str>,
    repo_manifiesto: Option<&str>,
) -> Option<PathBuf> {
    if let Some(id) = run_id {
        if uuid::Uuid::parse_str(id).is_ok() {
            let wt = data.join("fases-worktrees").join(id);
            if wt.is_dir() {
                return Some(wt);
            }
        }
    }
    repo_manifiesto
        .map(PathBuf::from)
        .filter(|ruta| ruta.is_dir())
}

/// Arma el avance completo de una tarea concreta dentro de un objetivo (solo lectura).
pub fn avance_fase_tarea(
    data: &Path,
    objetivo: &Objetivo,
    tarea: &Tarea,
    fase_indice: usize,
) -> AvanceFaseActiva {
    let variante = tarea.entrada.variantes.get(tarea.variante);
    let manifiesto: Option<ManifiestoMision> = variante
        .and_then(|v| serde_json::from_value(v.manifiesto.clone()).ok());
    let plan: Option<FasePrevista> = manifiesto
        .as_ref()
        .and_then(crate::evidencia_fase::plan);

    let repo_manifiesto = manifiesto.as_ref().map(|m| m.project.repo.as_str());
    let carpeta = directorio_trabajo_fase(data, tarea.mision.as_deref(), repo_manifiesto);
    let reporte = carpeta.as_deref().and_then(leer_reporte);

    let actividad = tarea
        .mision
        .as_deref()
        .and_then(|m| crate::actividad_corrida::leer(data, m, 0).ok());
    let resultado = tarea
        .mision
        .as_deref()
        .and_then(|m| crate::objetivo_resultado::leer_evidencia(data, m).ok().flatten());
    let evidencia = evidencia_desde_actividad(actividad.as_ref(), resultado.as_ref());

    let pasos_plan: Vec<String> = plan
        .as_ref()
        .map(|f| f.pasos.clone())
        .unwrap_or_default();
    let avance = construir(&pasos_plan, reporte.as_ref(), &evidencia);

    let agente_constructor = variante
        .map(|v| v.agente.clone())
        .or_else(|| {
            manifiesto
                .as_ref()
                .and_then(|m| m.assignments.first().map(|a| a.agent.clone()))
        })
        .unwrap_or_default();
    let agente_revisor = manifiesto
        .as_ref()
        .map(|m| m.agente_auditor().to_owned())
        .unwrap_or_else(|| crate::mission::AUDITOR_POR_DEFECTO.to_owned());
    let proyecto_id = manifiesto
        .as_ref()
        .map(|m| m.project.id.clone())
        .unwrap_or_default();
    let fase_titulo = plan
        .as_ref()
        .map(|f| f.titulo.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| tarea.entrada.criterio.clone());

    let ahora = crate::ahora_fase::resumir_ahora(
        &avance,
        actividad.as_ref(),
        tarea.espera_cuota.as_ref(),
        tarea.intentos,
        &agente_constructor,
    );

    AvanceFaseActiva {
        objetivo_id: objetivo.id.clone(),
        objetivo_titulo: objetivo.titulo.clone(),
        proyecto_id,
        tarea_id: tarea.entrada.id.clone(),
        fase_indice,
        total_fases: objetivo.tareas.len(),
        fase_titulo,
        mision_id: tarea.mision.clone(),
        agente_constructor,
        agente_revisor,
        avance,
        ahora,
    }
}

/// Devuelve el avance de todas las fases actualmente en curso (operación de solo lectura).
pub fn avance_fases_en_curso(data: &Path) -> Result<Vec<AvanceFaseActiva>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let mut salidas = Vec::new();
    for objetivo in &objetivos {
        if objetivo.cancelado || objetivo.vencido {
            continue;
        }
        for (indice, tarea) in objetivo.tareas.iter().enumerate() {
            if tarea.estado == EstadoTarea::EnCurso {
                salidas.push(avance_fase_tarea(data, objetivo, tarea, indice));
            }
        }
    }
    Ok(salidas)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::{AsignacionMision, ProyectoManifiesto};
    use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
    use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
    use serde_json::json;
    use uuid::Uuid;

    fn dir_temporal(prefijo: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("{prefijo}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reporte_valido_combina_pasos_evidencia_y_supuestos() {
        let dir = dir_temporal("avance-valido");
        fs::create_dir_all(dir.join(".quimera")).unwrap();
        fs::write(
            dir.join(ARCHIVO_AVANCE),
            r#"{
                "paso_actual": 2,
                "terminados": [0, 1],
                "supuestos": [
                    "  Usé almacenamiento en memoria porque el plan no indicó motor.  ",
                    "Dejé 5 capítulos como base inicial."
                ]
            }"#,
        )
        .unwrap();

        let reporte = leer_reporte(&dir).expect("debe leer el reporte válido");
        let pasos = vec![
            "Crear vista principal y pantalla de inicio".into(),
            "Agregar pruebas unitarias de guardado".into(),
            "Conectar el mapa con el guardado".into(),
            "Pulir estilos finales".into(),
        ];
        let evidencia = EvidenciaAvance {
            pruebas_pasadas: Some(4),
            tiene_captura: true,
        };
        let avance = construir(&pasos, Some(&reporte), &evidencia);

        assert!(avance.tiene_reporte);
        assert_eq!(avance.paso_actual, Some(2));
        assert_eq!(avance.pasos_hechos, 2);
        assert_eq!(avance.total_pasos, 4);
        assert_eq!(avance.pasos[0].estado, EstadoPasoPlan::Hecho);
        assert_eq!(avance.pasos[0].evidencia, vec!["captura"]);
        assert_eq!(avance.pasos[1].estado, EstadoPasoPlan::Hecho);
        assert_eq!(avance.pasos[1].evidencia, vec!["4 pruebas"]);
        assert_eq!(avance.pasos[2].estado, EstadoPasoPlan::EnCurso);
        assert!(avance.pasos[2].evidencia.is_empty());
        assert_eq!(avance.pasos[3].estado, EstadoPasoPlan::Pendiente);
        assert_eq!(
            avance.supuestos,
            vec![
                "Usé almacenamiento en memoria porque el plan no indicó motor.",
                "Dejé 5 capítulos como base inicial."
            ]
        );
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn reporte_ausente_no_produce_error_y_deja_pasos_pendientes() {
        let dir = dir_temporal("avance-ausente");
        assert!(leer_reporte(&dir).is_none());

        let pasos = vec!["Paso uno".into(), "Paso dos".into()];
        let avance = construir(&pasos, None, &EvidenciaAvance::default());
        assert!(!avance.tiene_reporte);
        assert_eq!(avance.paso_actual, None);
        assert_eq!(avance.pasos_hechos, 0);
        assert_eq!(avance.total_pasos, 2);
        assert!(avance.pasos.iter().all(|p| p.estado == EstadoPasoPlan::Pendiente));
        assert!(avance.supuestos.is_empty());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn reporte_roto_o_no_objeto_se_ignora_sin_error() {
        let dir = dir_temporal("avance-roto");
        fs::create_dir_all(dir.join(".quimera")).unwrap();

        for invalido in ["{json roto", "", "[]", "\"texto\"", "42", "null"] {
            fs::write(dir.join(ARCHIVO_AVANCE), invalido).unwrap();
            assert!(leer_reporte(&dir).is_none(), "debe ignorar {invalido:?}");
        }
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn indices_fuera_de_rango_y_duplicados_se_filtran() {
        let rep = parsear_reporte(
            r#"{"paso_actual": 99, "terminados": [0, 0, 5, 100], "supuestos": []}"#,
        )
        .unwrap();
        let pasos = vec!["Primero".into(), "Segundo".into()];
        let avance = construir(&pasos, Some(&rep), &EvidenciaAvance::default());

        assert!(avance.tiene_reporte);
        assert_eq!(avance.paso_actual, None);
        assert_eq!(avance.pasos_hechos, 1);
        assert_eq!(avance.pasos[0].estado, EstadoPasoPlan::Hecho);
        assert_eq!(avance.pasos[1].estado, EstadoPasoPlan::Pendiente);

        // Si paso_actual ya figura en terminados, Hecho prevalece y no queda en curso a la vez.
        let rep2 = parsear_reporte(r#"{"paso_actual": 1, "terminados": [0, 1]}"#).unwrap();
        let avance2 = construir(&pasos, Some(&rep2), &EvidenciaAvance::default());
        assert_eq!(avance2.paso_actual, None);
        assert_eq!(avance2.pasos_hechos, 2);
    }

    #[test]
    fn supuestos_vacios_y_duplicados_se_limpian() {
        let rep = parsear_reporte(
            r#"{"paso_actual": 0, "terminados": [], "supuestos": ["", "   ", "\n\t"]}"#,
        )
        .unwrap();
        let pasos = vec!["Uno".into()];
        let avance = construir(&pasos, Some(&rep), &EvidenciaAvance::default());
        assert!(avance.tiene_reporte);
        assert!(avance.supuestos.is_empty());

        let rep_dup = parsear_reporte(
            r#"{"paso_actual": 0, "supuestos": ["Usé 5 capítulos", "usé  5  capítulos"]}"#,
        )
        .unwrap();
        let avance_dup = construir(&pasos, Some(&rep_dup), &EvidenciaAvance::default());
        assert_eq!(avance_dup.supuestos, vec!["Usé 5 capítulos"]);
    }

    #[test]
    fn fase_sin_pasos_tolera_reporte_y_no_agrega_instruccion_al_prompt() {
        let fase_vacia = FasePrevista {
            id: "f1".into(),
            titulo: "Sin pasos".into(),
            ..Default::default()
        };
        assert_eq!(instruccion_prompt(Some(&fase_vacia)), "");
        assert_eq!(instruccion_prompt(None), "");

        let rep = parsear_reporte(
            r#"{"paso_actual": 0, "terminados": [0, 1], "supuestos": ["Tomé una decisión."]}"#,
        )
        .unwrap();
        let avance = construir(&[], Some(&rep), &EvidenciaAvance { pruebas_pasadas: Some(3), tiene_captura: false });
        assert!(avance.tiene_reporte);
        assert_eq!(avance.total_pasos, 0);
        assert_eq!(avance.pasos_hechos, 0);
        assert_eq!(avance.paso_actual, None);
        assert!(avance.pasos.is_empty());
        assert_eq!(avance.supuestos, vec!["Tomé una decisión."]);
        assert_eq!(avance.pruebas_pasadas, Some(3));
    }

    #[test]
    fn instruccion_prompt_incluye_ruta_y_rango_cuando_hay_pasos() {
        let fase = FasePrevista {
            id: "f1".into(),
            titulo: "Mapa".into(),
            pasos: vec!["Paso A".into(), "Paso B".into(), "Paso C".into()],
            ..Default::default()
        };
        let texto = instruccion_prompt(Some(&fase));
        assert!(texto.contains(ARCHIVO_AVANCE));
        assert!(texto.contains("0 a 2"));
        assert!(texto.contains("supuestos"));
    }

    #[test]
    fn avance_fases_en_curso_lee_worktree_plan_y_actividad_en_solo_lectura() {
        let data = dir_temporal("avance-activas");
        let run_id = Uuid::new_v4().to_string();
        let wt = data.join("fases-worktrees").join(&run_id);
        fs::create_dir_all(wt.join(".quimera")).unwrap();
        fs::write(
            wt.join(ARCHIVO_AVANCE),
            r#"{"paso_actual":1,"terminados":[0],"supuestos":["Dejé guardado automático cada 30 s."]}"#,
        )
        .unwrap();

        let plan_fase = FasePrevista {
            id: "fase-1".into(),
            titulo: "Guardado y mapa".into(),
            area: "frontend".into(),
            detalle: "Conecta el mapa".into(),
            archivos: vec!["src/mapa.ts".into()],
            objetivo: "Conectar mapa".into(),
            pasos: vec!["Crear almacenamiento".into(), "Conectar mapa".into()],
            criterios: vec!["Guarda sin errores".into()],
            pruebas: vec!["bun test".into()],
            ruta_captura: Some("/".into()),
            ..Default::default()
        };

        let manifiesto = ManifiestoMision {
            turno: Default::default(),
            schema: crate::mission::MISSION_SCHEMA.into(),
            name: Some("La última vigilia".into()),
            project: ProyectoManifiesto {
                id: "proy-1".into(),
                repo: data.to_string_lossy().into_owned(),
                base_commit: "0123456789abcdef0123456789abcdef01234567".into(),
                test_command: Some("bun test".into()),
            },
            objective: "Conectar el mapa con el guardado".into(),
            plantilla: None,
            datos_proyecto: Some(json!({ "plan_fase": plan_fase })),
            assignments: vec![AsignacionMision {
                id: "codex-1".into(),
                agent: "codex".into(),
                write_scope: vec!["src/mapa.ts".into()],
                config: None,
            }],
            authorized_files: vec!["src/mapa.ts".into()],
            budget: None,
            supervisor: Some("claude".into()),
            auditor: Some("claude".into()),
            supervisor_config: None,
            auditor_config: None,
        };

        let nuevo = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: Uuid::new_v4().to_string(),
            titulo: "La última vigilia".into(),
            politica: Politica {
                modo: Modo::Supervisado,
                ..Default::default()
            },
            tareas: vec![TareaInput {
                id: "fase-1".into(),
                criterio: "Conectar mapa".into(),
                depende_de: vec![],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: serde_json::to_value(&manifiesto).unwrap(),
                }],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        };

        let mut objetivo = nuevo.construir();
        objetivo.tareas[0].estado = EstadoTarea::EnCurso;
        objetivo.tareas[0].mision = Some(run_id.clone());

        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();

        crate::actividad_corrida::agregar_eventos(
            &data,
            &run_id,
            &[
                PasoActividad {
                    id: "1".into(),
                    tipo: "comando".into(),
                    titulo: "Pruebas".into(),
                    subtitulo: None,
                    ruta: None,
                    duracion_ms: Some(120),
                    fallo: false,
                    en_curso: false,
                    cuerpo_tipo: Some("texto".into()),
                    cuerpo: Some(" 4 pass\n 0 fail".into()),
                    comando: Some("bun test".into()),
                    codigo_salida: Some(0),
                    rol: Some("implementer".into()),
                    agente: Some("codex".into()),
                    ts: Some(1000),
                    truncado: false,
                },
                PasoActividad {
                    id: "2".into(),
                    tipo: "captura_despues".into(),
                    titulo: "Levantó la app para la captura".into(),
                    subtitulo: None,
                    ruta: None,
                    duracion_ms: Some(500),
                    fallo: false,
                    en_curso: false,
                    cuerpo_tipo: None,
                    cuerpo: None,
                    comando: None,
                    codigo_salida: None,
                    rol: None,
                    agente: None,
                    ts: Some(2000),
                    truncado: false,
                },
            ],
        )
        .unwrap();

        let activas = avance_fases_en_curso(&data).unwrap();
        assert_eq!(activas.len(), 1);
        let item = &activas[0];
        assert_eq!(item.objetivo_id, objetivo.id);
        assert_eq!(item.proyecto_id, "proy-1");
        assert_eq!(item.tarea_id, "fase-1");
        assert_eq!(item.fase_indice, 0);
        assert_eq!(item.total_fases, 1);
        assert_eq!(item.fase_titulo, "Guardado y mapa");
        assert_eq!(item.agente_constructor, "codex");
        assert_eq!(item.agente_revisor, "claude");
        assert!(item.avance.tiene_reporte);
        assert_eq!(item.avance.pasos_hechos, 1);
        assert_eq!(item.avance.total_pasos, 2);
        assert_eq!(item.avance.paso_actual, Some(1));
        assert_eq!(item.avance.pasos[0].evidencia, vec!["captura", "4 pruebas"]);
        assert_eq!(item.avance.supuestos, vec!["Dejé guardado automático cada 30 s."]);

        let _ = fs::remove_dir_all(data);
    }

    #[cfg(unix)]
    #[test]
    fn rechaza_enlaces_simbolicos_en_avance_json() {
        let dir = dir_temporal("avance-symlink");
        let externo = dir.join("afuera.json");
        fs::write(&externo, r#"{"paso_actual":0,"terminados":[],"supuestos":["secreto"]}"#).unwrap();
        fs::create_dir_all(dir.join(".quimera")).unwrap();
        std::os::unix::fs::symlink(&externo, dir.join(ARCHIVO_AVANCE)).unwrap();
        assert!(leer_reporte(&dir).is_none());
        let _ = fs::remove_dir_all(dir);
    }
}
