//! Avance guardado de los proyectos para Conversar. Es de solo lectura.
//!
//! Resume cada objetivo con lo que Quimera ya registró: fases verificadas, fase actual y
//! resultado de cada fase. No calcula tiempos: no existe una estimación guardada. Los textos
//! pasan por el mismo filtro de secretos y rutas que «Preguntar sobre esta fase».

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::hoy_resumen::ResumenObjetivoHoy;
use crate::objetivos::{EstadoTarea, Objetivo, Tarea};
use crate::objetivos_store::JsonObjetivosStore;
use crate::planificacion_fases::FasePrevista;
use crate::pregunta_fase::limpiar_texto_seguro;

/// Tope del detalle por fases en una consulta; los resúmenes se envían siempre.
pub const MAX_BYTES_DETALLE: usize = 20 * 1024;

/// Tarea visible en Conversar, en el mismo orden que `contexto.tareas`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ObjetivoVisible {
    pub id: String,
    pub proyecto: String,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ResultadoFase {
    pub revision: &'static str,
    pub archivos_cambiados: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct EnCurso {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ahora: String,
    pub pasos_hechos: usize,
    pub pasos_total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pruebas_pasadas: Option<usize>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct FaseAsistente {
    pub numero: usize,
    pub titulo: String,
    pub estado: EstadoTarea,
    pub objetivo: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resultado: Option<ResultadoFase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub en_curso: Option<EnCurso>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub motivo: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct AvanceAsistente {
    /// Posición en `contexto.tareas`.
    pub tarea: usize,
    pub proyecto: String,
    pub titulo: String,
    pub estado: String,
    pub situacion: String,
    pub fases_verificadas: usize,
    pub fases_total: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fase_actual: Option<usize>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub fases: Vec<FaseAsistente>,
    pub detalle_omitido: bool,
}

/// Arma el avance de las tareas visibles. `textos` va del más reciente al más antiguo: el
/// detalle se limita a los proyectos que nombra el primero que mencione alguno.
pub fn avance_para_asistente(
    data: &Path,
    visibles: &[ObjetivoVisible],
    textos: &[&str],
) -> Result<Vec<AvanceAsistente>, String> {
    if visibles.is_empty() {
        return Ok(vec![]);
    }
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let resumenes = crate::hoy_resumen::resumen_objetivos_hoy(data)?;
    let mut filas: Vec<(&Objetivo, AvanceAsistente)> = visibles
        .iter()
        .enumerate()
        .filter_map(|(i, visible)| {
            let objetivo = objetivos.iter().find(|o| o.id == visible.id)?;
            let resumen = resumenes.iter().find(|r| r.objetivo_id == visible.id)?;
            Some((objetivo, resumir(i, visible, objetivo, resumen)))
        })
        .collect();

    let nombradas = textos
        .iter()
        .map(|texto| {
            let texto = normalizar(texto);
            filas.iter().map(|(_, f)| nombra(&texto, &f.titulo) || nombra(&texto, &f.proyecto)).collect::<Vec<_>>()
        })
        .find(|marcas| marcas.contains(&true))
        .unwrap_or_else(|| vec![true; filas.len()]);

    let mut disponibles = MAX_BYTES_DETALLE;
    for ((objetivo, fila), con_detalle) in filas.iter_mut().zip(nombradas) {
        if !con_detalle || disponibles == 0 {
            continue;
        }
        let fases: Vec<_> = objetivo.tareas.iter().enumerate().map(|(i, t)| detallar(data, objetivo, t, i)).collect();
        let bytes = serde_json::to_string(&fases).map_err(|e| e.to_string())?.len();
        if bytes > disponibles {
            disponibles = 0;
            continue;
        }
        disponibles -= bytes;
        fila.fases = fases;
        fila.detalle_omitido = false;
    }
    Ok(filas.into_iter().map(|(_, fila)| fila).collect())
}

fn resumir(tarea: usize, visible: &ObjetivoVisible, o: &Objetivo, r: &ResumenObjetivoHoy) -> AvanceAsistente {
    let fases_verificadas = o.tareas.iter().filter(|t| t.estado == EstadoTarea::Verificada).count();
    let completas = fases_verificadas == o.tareas.len();
    let situacion = limpiar_texto_seguro(&r.razon, 240);
    AvanceAsistente {
        tarea,
        proyecto: limpiar_texto_seguro(&visible.proyecto, 80),
        titulo: limpiar_texto_seguro(&o.titulo, 80),
        estado: r.etiqueta_estado.clone(),
        // Con todas las fases verificadas, un fallo pertenece al cierre y no a la última fase.
        situacion: if completas && !r.terminado && !o.tareas.is_empty() {
            format!("Todas las fases están verificadas; falta el cierre del proyecto: {situacion}")
        } else { situacion },
        fases_verificadas,
        fases_total: o.tareas.len(),
        fase_actual: r.fase_indice.filter(|_| !completas).map(|i| i + 1),
        fases: vec![],
        detalle_omitido: true,
    }
}

fn detallar(data: &Path, objetivo: &Objetivo, t: &Tarea, indice: usize) -> FaseAsistente {
    let plan: Option<FasePrevista> = t.entrada.variantes.get(t.variante)
        .and_then(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase"))
        .and_then(|p| serde_json::from_value(p.clone()).ok());
    let criterio = t.entrada.criterio.trim();
    let titulo = plan.as_ref().map(|p| p.titulo.trim()).filter(|s| !s.is_empty())
        .unwrap_or_else(|| criterio.lines().next().unwrap_or_default());
    let alcance = plan.as_ref().map(|p| p.objetivo.trim()).filter(|s| !s.is_empty()).unwrap_or(criterio);
    let resultado = t.mision.as_deref()
        .and_then(|m| crate::objetivo_resultado::leer_evidencia(data, m).ok().flatten())
        .map(|e| ResultadoFase {
            revision: match e.audit_verdict.as_deref() {
                Some("PASS") => "aprobada",
                Some(_) => "con observaciones",
                None => "sin revisión terminada",
            },
            archivos_cambiados: e.changed_files.len(),
        });
    let en_curso = (t.estado == EstadoTarea::EnCurso).then(|| {
        let vista = crate::avance_fase::avance_fase_tarea(data, objetivo, t, indice);
        EnCurso {
            ahora: limpiar_texto_seguro(&vista.ahora.frase, 160),
            pasos_hechos: vista.avance.pasos_hechos,
            pasos_total: vista.avance.total_pasos,
            pruebas_pasadas: vista.avance.pruebas_pasadas,
        }
    });
    // En una fase verificada el motivo solo registra la integración en Git.
    let motivo = (t.estado != EstadoTarea::Verificada && !t.motivo.trim().is_empty())
        .then(|| limpiar_texto_seguro(&t.motivo, 240));
    FaseAsistente {
        numero: indice + 1,
        titulo: limpiar_texto_seguro(titulo, 120),
        estado: t.estado.clone(),
        objetivo: limpiar_texto_seguro(alcance, 280),
        resultado,
        en_curso,
        motivo,
    }
}

/// Minúsculas, sin tildes y con un espacio entre palabras: «ERP-CRM» equivale a «erp crm».
fn normalizar(texto: &str) -> String {
    let llano: String = texto.to_lowercase().chars().map(|c| match c {
        'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u',
        c if c.is_alphanumeric() => c,
        _ => ' ',
    }).collect();
    format!(" {} ", llano.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn nombra(texto: &str, nombre: &str) -> bool {
    let nombre = normalizar(nombre);
    nombre.trim().chars().count() >= 3 && texto.contains(&nombre)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objetivos::{Politica, TareaInput, Variante};
    use serde_json::json;
    use uuid::Uuid;

    const MISION: &str = "11111111-1111-4111-8111-111111111111";

    fn fase(n: usize, estado: EstadoTarea, motivo: &str) -> Tarea {
        let mut t = Tarea::nueva(TareaInput {
            id: format!("fase-{n}"),
            criterio: format!("Criterio {n}"),
            depende_de: vec![],
            variantes: vec![Variante { agente: "codex".into(), manifiesto: json!({
                "project": {"id": "proy-1", "repo": "/tmp/repo", "base_commit": "0123456789abcdef0123456789abcdef01234567"},
            }) }],
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None,
            cuenta: None,
        });
        t.estado = estado;
        t.motivo = motivo.into();
        t
    }

    fn objetivo(id: &str, titulo: &str, tareas: Vec<Tarea>) -> Objetivo {
        Objetivo {
            mensajes: vec![], cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
            id: id.into(), firma_solicitud: "f".into(), titulo: titulo.into(), politica: Politica::default(),
            pausado: false, cancelado: false, creado_en: "2026-12-21T10:00:00Z".into(),
            invocaciones_reservadas: 0, invocaciones_cierre: 0, vencido: false, revision_plan: 1,
            observaciones_host: vec![], tareas, avisos: vec![], fases_verificadas_corrida: 0,
        }
    }

    fn con_datos(objetivos: &[Objetivo], probar: impl FnOnce(&Path)) {
        let dir = std::env::temp_dir().join(format!("contexto-asistente-{}", Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("objetivos-resultados")).unwrap();
        std::fs::write(dir.join("objetivos.json"), json!({"esquema": crate::objetivos_store::ESQUEMA_OBJETIVOS_JSON, "version": 1, "objetivos": objetivos}).to_string()).unwrap();
        std::fs::write(dir.join("objetivos-resultados").join(format!("{MISION}.json")), json!({
            "run_id": MISION, "project_id": "proy-1", "mode": "mission", "status": "VERIFIED", "objective": "x",
            "changed_files": ["a.ts", "b.ts"], "provider_invocations": 1, "receipts": [], "audit_verdict": "PASS",
        }).to_string()).unwrap();
        probar(&dir);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn visible(id: &str, proyecto: &str) -> ObjetivoVisible {
        ObjetivoVisible { id: id.into(), proyecto: proyecto.into() }
    }

    #[test]
    fn entrega_fases_verificadas_fase_actual_y_resultados_guardados() {
        let mut lista = fase(1, EstadoTarea::Verificada, "Fase integrada; la base vigente es 0123");
        lista.mision = Some(MISION.into());
        let o = objetivo("o1", "erp-crm", vec![lista, fase(2, EstadoTarea::EnCurso, ""), fase(3, EstadoTarea::Pendiente, "")]);
        con_datos(&[o], |dir| {
            let avance = avance_para_asistente(dir, &[visible("o1", "ERP")], &["¿cómo va el proyecto erp-crm?"]).unwrap();
            let a = &avance[0];
            assert_eq!((a.tarea, a.fases_verificadas, a.fases_total, a.fase_actual), (0, 1, 3, Some(2)));
            assert_eq!(a.fases[0].resultado, Some(ResultadoFase { revision: "aprobada", archivos_cambiados: 2 }));
            assert_eq!(a.fases[0].motivo, None);
            assert!(a.fases[1].en_curso.is_some() && a.fases[1].resultado.is_none());
            assert_eq!(a.fases[2].estado, EstadoTarea::Pendiente);
        });
    }

    #[test]
    fn el_detalle_sigue_al_proyecto_nombrado_y_a_la_conversacion() {
        let datos = [
            objetivo("o1", "erp-crm", vec![fase(1, EstadoTarea::Verificada, "")]),
            objetivo("o2", "Política CR", vec![fase(1, EstadoTarea::Pendiente, "")]),
        ];
        con_datos(&datos, |dir| {
            let visibles = [visible("o2", "Política CR"), visible("borrado", "Otro"), visible("o1", "erp-crm")];
            let con_fases = |textos: &[&str]| avance_para_asistente(dir, &visibles, textos).unwrap()
                .into_iter().filter(|a| !a.detalle_omitido).map(|a| a.tarea).collect::<Vec<_>>();
            assert_eq!(con_fases(&["¿y la politica cr?", "cómo va erp crm"]), [0]);
            assert_eq!(con_fases(&["¿qué ha construido?", "cómo va ERP CRM"]), [2]);
            assert_eq!(con_fases(&["¿qué hay pendiente?"]), [0, 2]);
            assert_eq!(avance_para_asistente(dir, &visibles, &["erp-crm"]).unwrap().len(), 2);
        });
    }

    #[test]
    fn un_cierre_fallido_no_se_atribuye_a_la_ultima_fase() {
        let o = objetivo("o1", "erp-crm", vec![fase(1, EstadoTarea::Verificada, "")]);
        let mut r = crate::hoy_resumen::resumir_objetivo(&o, None, None, None);
        assert!(!resumir(0, &visible("o1", "ERP"), &o, &r).situacion.contains("cierre"));
        r.terminado = false;
        r.razon = "Falta iniciar sesión en el proveedor".into();
        let a = resumir(0, &visible("o1", "ERP"), &o, &r);
        assert_eq!((a.fases_verificadas, a.fase_actual), (1, None));
        assert_eq!(a.situacion, "Todas las fases están verificadas; falta el cierre del proyecto: Falta iniciar sesión en el proveedor");
    }

    #[test]
    fn acota_el_detalle_y_no_filtra_rutas_del_equipo() {
        let motivo = format!("Falló /Users/persona/privado {}", "palabra ".repeat(100));
        let muchas = (1..=80).map(|n| fase(n, EstadoTarea::Fallida, &motivo)).collect();
        let datos = [objetivo("o1", "Grande", muchas), objetivo("o2", "Chico", vec![fase(1, EstadoTarea::Fallida, &motivo)])];
        con_datos(&datos, |dir| {
            let avance = avance_para_asistente(dir, &[visible("o1", "Grande"), visible("o2", "Chico")], &["Grande"]).unwrap();
            assert!(avance[0].detalle_omitido && avance[0].fases.is_empty());
            assert_eq!(avance[0].fases_total, 80);
            let chico = serde_json::to_string(&avance_para_asistente(dir, &[visible("o2", "Chico")], &["Chico"]).unwrap()).unwrap();
            assert!(chico.contains("[ruta omitida]") && !chico.contains("/Users/"), "{chico}");
        });
    }

    #[test]
    fn sin_tareas_visibles_no_lee_el_almacen() {
        assert!(avance_para_asistente(Path::new("/no-existe"), &[], &["hola"]).unwrap().is_empty());
    }
}
