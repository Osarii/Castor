//! Vista demo del plan vivo para pruebas en debug (`QUIMERA_PLAN_VIVO_DEMO=1`).
//!
//! Este módulo solo se compila con `#[cfg(debug_assertions)]` y nunca existe en release.
//! Devuelve una fase realista que avanza sola cada pocos segundos y responde preguntas
//! con una respuesta fija razonable sin invocar ningún proveedor ni agente.

use std::ffi::OsStr;
use std::sync::OnceLock;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use fiber_rs::actividad_corrida::{ActividadCorrida, AlcanceActividad, PasoActividad, PasoVivo, ResumenHuella};
use fiber_rs::ahora_fase::{EstadoActividadAhora, EventoAgrupado, ResumenAhora};
use fiber_rs::avance_fase::{AvanceFase, AvanceFaseActiva, EstadoPasoPlan, PasoPlanAvance};

use fiber_rs::portada_hoy::{EstadoPortada, PortadaHoy};
use fiber_rs::resumen_movil::{DetalleMovil, EstadoFaseMovil, EstadoProyectoMovil, FaseMovil, ProyectoMovil};

use crate::plan_vivo::RespuestaPreguntaFase;

pub(crate) const ENV_DEMO: &str = "QUIMERA_PLAN_VIVO_DEMO";
pub(crate) const DEMO_OBJETIVO_ID: &str = "demo-plan-vivo-obj";
pub(crate) const DEMO_PROYECTO_ID: &str = "demo-la-ultima-vigilia";
pub(crate) const DEMO_TAREA_ID: &str = "fase-7";
pub(crate) const DEMO_MISION_ID: &str = "demo-plan-vivo-mision";
pub(crate) const SEGUNDOS_POR_ETAPA: u64 = 5;

const TOTAL_ETAPAS: u64 = 4;

static INICIO_DEMO: OnceLock<Instant> = OnceLock::new();

pub(crate) fn activo_con(debug: bool, valor: Option<&OsStr>) -> bool {
    debug && valor == Some(OsStr::new("1"))
}

pub(crate) fn activo() -> bool {
    activo_con(cfg!(debug_assertions), std::env::var_os(ENV_DEMO).as_deref())
}

fn ahora_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(1_700_000_000_000)
}

fn etapa_actual() -> u64 {
    let segs = INICIO_DEMO.get_or_init(Instant::now).elapsed().as_secs();
    (segs / SEGUNDOS_POR_ETAPA) % TOTAL_ETAPAS
}

/// Construye el estado de ejemplo para un segundo relativo dado (ciclo determinista de 4 etapas).
pub(crate) fn fase_demo_en_segundo(segundos: u64) -> AvanceFaseActiva {
    let etapa = (segundos / SEGUNDOS_POR_ETAPA) % TOTAL_ETAPAS;
    let base_ts = 1_700_000_000_000u64 + segundos * 1000;

    let paso_0 = PasoPlanAvance {
        indice: 0,
        texto: "Crear estructura de capítulos y diálogos iniciales".into(),
        estado: EstadoPasoPlan::Hecho,
        evidencia: vec!["captura".into()],
    };
    let paso_1 = PasoPlanAvance {
        indice: 1,
        texto: "Implementar guardado de progreso y pruebas de escenas".into(),
        estado: EstadoPasoPlan::Hecho,
        evidencia: vec!["6 pruebas".into()],
    };

    let (paso_2, paso_3, paso_actual, pasos_hechos, pruebas_pasadas, ahora) = match etapa {
        0 => (
            PasoPlanAvance {
                indice: 2,
                texto: "Conectar el mapa narrativo con las decisiones del jugador".into(),
                estado: EstadoPasoPlan::EnCurso,
                evidencia: vec![],
            },
            PasoPlanAvance {
                indice: 3,
                texto: "Ajustar transiciones finales y verificar accesibilidad".into(),
                estado: EstadoPasoPlan::Pendiente,
                evidencia: vec![],
            },
            Some(2),
            2,
            Some(6),
            ResumenAhora {
                frase: "Conectar el mapa narrativo con las decisiones del jugador. Una prueba falló y la está corrigiendo.".into(),
                estado: EstadoActividadAhora::Reintentando,
                ultimos_eventos: vec![
                    EventoAgrupado {
                        texto: "Editó src/historia/mapaNarrativo.ts".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(4_000)),
                    },
                    EventoAgrupado {
                        texto: "Falló 1 prueba".into(),
                        cantidad: 1,
                        fallo: true,
                        ultimo_ts: Some(base_ts.saturating_sub(2_000)),
                    },
                    EventoAgrupado {
                        texto: "Reintento de corrección".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts),
                    },
                ],
                resumen_repeticiones: Some("2 arranques · 1 reintento".into()),
            },
        ),
        1 => (
            PasoPlanAvance {
                indice: 2,
                texto: "Conectar el mapa narrativo con las decisiones del jugador".into(),
                estado: EstadoPasoPlan::EnCurso,
                evidencia: vec![],
            },
            PasoPlanAvance {
                indice: 3,
                texto: "Ajustar transiciones finales y verificar accesibilidad".into(),
                estado: EstadoPasoPlan::Pendiente,
                evidencia: vec![],
            },
            Some(2),
            2,
            Some(8),
            ResumenAhora {
                frase: "Conectar el mapa narrativo con las decisiones del jugador. Las últimas 8 pruebas pasaron.".into(),
                estado: EstadoActividadAhora::Construyendo,
                ultimos_eventos: vec![
                    EventoAgrupado {
                        texto: "Editó src/historia/mapaNarrativo.ts".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(8_000)),
                    },
                    EventoAgrupado {
                        texto: "Falló 1 prueba".into(),
                        cantidad: 1,
                        fallo: true,
                        ultimo_ts: Some(base_ts.saturating_sub(6_000)),
                    },
                    EventoAgrupado {
                        texto: "Reintento de corrección".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(4_000)),
                    },
                    EventoAgrupado {
                        texto: "Editó src/historia/decisiones.ts".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(2_000)),
                    },
                    EventoAgrupado {
                        texto: "Pasaron 8 pruebas".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts),
                    },
                ],
                resumen_repeticiones: Some("2 arranques · 1 reintento".into()),
            },
        ),
        2 => (
            PasoPlanAvance {
                indice: 2,
                texto: "Conectar el mapa narrativo con las decisiones del jugador".into(),
                estado: EstadoPasoPlan::Hecho,
                evidencia: vec!["8 pruebas".into()],
            },
            PasoPlanAvance {
                indice: 3,
                texto: "Ajustar transiciones finales y verificar accesibilidad".into(),
                estado: EstadoPasoPlan::EnCurso,
                evidencia: vec![],
            },
            Some(3),
            3,
            Some(8),
            ResumenAhora {
                frase: "Ajustar transiciones finales y verificar accesibilidad. Recién editó src/historia/transiciones.ts.".into(),
                estado: EstadoActividadAhora::Construyendo,
                ultimos_eventos: vec![
                    EventoAgrupado {
                        texto: "Editó src/historia/transiciones.ts".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(2_000)),
                    },
                    EventoAgrupado {
                        texto: "Tomó una captura de pantalla".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts),
                    },
                ],
                resumen_repeticiones: Some("2 arranques · 1 reintento".into()),
            },
        ),
        _ => (
            PasoPlanAvance {
                indice: 2,
                texto: "Conectar el mapa narrativo con las decisiones del jugador".into(),
                estado: EstadoPasoPlan::Hecho,
                evidencia: vec!["8 pruebas".into()],
            },
            PasoPlanAvance {
                indice: 3,
                texto: "Ajustar transiciones finales y verificar accesibilidad".into(),
                estado: EstadoPasoPlan::EnCurso,
                evidencia: vec![],
            },
            Some(3),
            3,
            Some(12),
            ResumenAhora {
                frase: "Ajustar transiciones finales y verificar accesibilidad. Está revisando los cambios finales de la fase.".into(),
                estado: EstadoActividadAhora::Revisando,
                ultimos_eventos: vec![
                    EventoAgrupado {
                        texto: "Editó src/historia/transiciones.ts".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(5_000)),
                    },
                    EventoAgrupado {
                        texto: "Tomó una captura de pantalla".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts.saturating_sub(3_000)),
                    },
                    EventoAgrupado {
                        texto: "Pasaron 12 pruebas".into(),
                        cantidad: 1,
                        fallo: false,
                        ultimo_ts: Some(base_ts),
                    },
                ],
                resumen_repeticiones: Some("2 arranques · 1 reintento".into()),
            },
        ),
    };

    AvanceFaseActiva {
        objetivo_id: DEMO_OBJETIVO_ID.into(),
        objetivo_titulo: "La última vigilia".into(),
        proyecto_id: DEMO_PROYECTO_ID.into(),
        tarea_id: DEMO_TAREA_ID.into(),
        fase_indice: 6,
        total_fases: 7,
        fase_titulo: "Modo historia".into(),
        mision_id: Some(DEMO_MISION_ID.into()),
        agente_constructor: "codex".into(),
        agente_revisor: "claude".into(),
        avance: AvanceFase {
            tiene_reporte: true,
            paso_actual,
            pasos_hechos,
            total_pasos: 4,
            pasos: vec![paso_0, paso_1, paso_2, paso_3],
            supuestos: vec![
                "Dejé 5 capítulos base con guardado automático al cambiar de escena porque el plan no fijó el total.".into(),
            ],
            pruebas_pasadas,
            tiene_captura: true,
        },
        ahora,
    }
}

/// Estado actual del plan vivo de prueba, avanzando automáticamente con el reloj del proceso.
pub(crate) fn fase_demo_actual() -> AvanceFaseActiva {
    let segs = INICIO_DEMO.get_or_init(Instant::now).elapsed().as_secs();
    fase_demo_en_segundo(segs)
}

/// Pone la fase de ejemplo en la portada de Hoy, sin acciones que toquen el motor.
pub(crate) fn portada_demo(real: PortadaHoy) -> PortadaHoy {
    let fase = fase_demo_actual();
    let foco = DetalleMovil {
        proyecto: ProyectoMovil {
            grupo: None,
            id: fase.objetivo_id,
            titulo: fase.objetivo_titulo,
            estado: EstadoProyectoMovil::Trabajando,
            creado_en: String::new(),
            fases: (0..fase.total_fases).map(|i| FaseMovil {
                id: if i == fase.fase_indice { fase.tarea_id.clone() } else { format!("fase-{}", i + 1) },
                titulo: if i == fase.fase_indice { fase.fase_titulo.clone() } else { format!("Fase {}", i + 1) },
                estado: match i.cmp(&fase.fase_indice) {
                    std::cmp::Ordering::Less => EstadoFaseMovil::Verificada,
                    std::cmp::Ordering::Equal => EstadoFaseMovil::EnCurso,
                    std::cmp::Ordering::Greater => EstadoFaseMovil::Pendiente,
                },
            }).collect(),
            fase_actual: Some(fase.fase_indice),
            ahora: Some(fase.ahora.frase),
            agente: Some("Codex".into()),
            aviso: None,
            acciones: vec![],
        },
        inicio_ms: None,
        pasos: vec![],
        eventos: vec![],
        pruebas_pasadas: fase.avance.pruebas_pasadas,
        archivos_cambiados: None,
    };
    PortadaHoy { estado: EstadoPortada::Trabajando, foco: Some(foco), ..real }
}

/// Respuesta fija razonable en modo demo sin invocar ningún proveedor ni agente.
pub(crate) fn responder_pregunta(pregunta: &str) -> RespuestaPreguntaFase {
    let actual = fase_demo_actual();
    let contexto_bytes = serde_json::to_string(&actual).map(|s| s.len()).unwrap_or(0);
    let hechos = actual.avance.pasos_hechos;
    let total = actual.avance.total_pasos;
    let paso_activo = actual
        .avance
        .paso_actual
        .and_then(|idx| actual.avance.pasos.get(idx))
        .map(|p| p.texto.as_str())
        .unwrap_or("revisión final");

    let lower = pregunta.to_lowercase();
    let texto = if lower.contains("capít") || lower.contains("capit") || lower.contains("supuesto") {
        format!(
            "En Modo historia, el agente dejó 5 capítulos base con guardado automático al cambiar de escena porque el plan no indicaba una cantidad exacta. Ahora lleva {hechos} de {total} pasos listos y sigue en «{paso_activo}»."
        )
    } else if lower.contains("falta") || lower.contains("cuánto") || lower.contains("cuanto") {
        let pendientes = total.saturating_sub(hechos);
        format!(
            "En La última vigilia · Modo historia lleva {hechos} de {total} pasos terminados (quedan {pendientes} por cerrar). En este momento trabaja en «{paso_activo}» tras 1 reintento previo."
        )
    } else {
        format!(
            "La fase «Modo historia» de La última vigilia lleva {hechos} de {total} pasos completos. Ahora está en «{paso_activo}» tras 1 reintento, y anotó un supuesto: 5 capítulos base con guardado automático al cambiar de escena."
        )
    };

    RespuestaPreguntaFase {
        texto,
        contexto_bytes,
    }
}

/// Traza técnica de ejemplo para que «Ver línea de tiempo técnica» muestre actividad en modo demo.
pub(crate) fn actividad_demo(desde: usize) -> ActividadCorrida {
    let ahora = ahora_unix_ms();
    let etapa = etapa_actual();
    let mut todos = vec![
        PasoActividad {
            id: "demo-1".into(),
            tipo: "edicion".into(),
            titulo: "Editó src/historia/capitulos.ts".into(),
            subtitulo: Some("Estructura inicial de capítulos".into()),
            ruta: Some("src/historia/capitulos.ts".into()),
            duracion_ms: Some(420),
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("Se definieron 5 capítulos base y sus diálogos iniciales.".into()),
            comando: None,
            codigo_salida: None,
            rol: Some("implementador".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(42_000)),
            truncado: false,
        },
        PasoActividad {
            id: "demo-2".into(),
            tipo: "comando".into(),
            titulo: "Pruebas de escenas".into(),
            subtitulo: Some("6 pruebas pasaron".into()),
            ruta: None,
            duracion_ms: Some(1_150),
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("6 pass\n0 fail".into()),
            comando: Some("bun test src/historia".into()),
            codigo_salida: Some(0),
            rol: Some("implementador".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(30_000)),
            truncado: false,
        },
        PasoActividad {
            id: "demo-3".into(),
            tipo: "edicion".into(),
            titulo: "Editó src/historia/mapaNarrativo.ts".into(),
            subtitulo: Some("Conexión de decisiones".into()),
            ruta: Some("src/historia/mapaNarrativo.ts".into()),
            duracion_ms: Some(380),
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("Se enlazó el grafo de decisiones con el guardado.".into()),
            comando: None,
            codigo_salida: None,
            rol: Some("implementador".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(18_000)),
            truncado: false,
        },
        PasoActividad {
            id: "demo-4".into(),
            tipo: "comando".into(),
            titulo: "Pruebas del mapa narrativo".into(),
            subtitulo: Some("Falló 1 prueba · reintentando".into()),
            ruta: None,
            duracion_ms: Some(890),
            fallo: true,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("5 pass\n1 fail".into()),
            comando: Some("bun test src/historia/mapaNarrativo.test.ts".into()),
            codigo_salida: Some(1),
            rol: Some("reparacion".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(10_000)),
            truncado: false,
        },
    ];

    if etapa >= 1 {
        todos.push(PasoActividad {
            id: "demo-5".into(),
            tipo: "comando".into(),
            titulo: "Verificación del mapa narrativo".into(),
            subtitulo: Some("8 pruebas pasaron".into()),
            ruta: None,
            duracion_ms: Some(940),
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("8 pass\n0 fail".into()),
            comando: Some("bun test src/historia".into()),
            codigo_salida: Some(0),
            rol: Some("implementador".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(5_000)),
            truncado: false,
        });
    }
    if etapa >= 2 {
        todos.push(PasoActividad {
            id: "demo-6".into(),
            tipo: "edicion".into(),
            titulo: "Editó src/historia/transiciones.ts".into(),
            subtitulo: Some("Transiciones y accesibilidad".into()),
            ruta: Some("src/historia/transiciones.ts".into()),
            duracion_ms: Some(310),
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("Se ajustó el foco y movimiento reducido entre capítulos.".into()),
            comando: None,
            codigo_salida: None,
            rol: Some("implementador".into()),
            agente: Some("codex".into()),
            ts: Some(ahora.saturating_sub(2_000)),
            truncado: false,
        });
    }

    let total = todos.len();
    let pasos = if desde < total {
        todos[desde..].to_vec()
    } else {
        Vec::new()
    };

    ActividadCorrida {
        total,
        pasos,
        alcance: AlcanceActividad::default(),
        huella_sistema: ResumenHuella::default(),
        paso_vivo: Some(PasoVivo {
            tipo: "agente".into(),
            inicio_ms: ahora.saturating_sub(45_000),
            agente: Some("codex".into()),
            rol: Some(if etapa == 3 { "auditor".into() } else { "implementador".into() }),
        }),
        ultimo_evento_ms: Some(ahora),
        uso_en_curso: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_nunca_se_activa_fuera_de_debug() {
        let uno = Some(OsStr::new("1"));
        assert!(!activo_con(false, uno));
        assert!(!activo_con(false, None));
        assert!(!activo_con(true, None));
        assert!(!activo_con(true, Some(OsStr::new("0"))));
        assert!(!activo_con(true, Some(OsStr::new("true"))));
        assert!(activo_con(true, uno));
    }

    #[test]
    fn fase_demo_cumple_estructura_inicial_y_avanza_sola() {
        let e0 = fase_demo_en_segundo(0);
        assert_eq!(e0.objetivo_titulo, "La última vigilia");
        assert_eq!(e0.fase_titulo, "Modo historia");
        assert_eq!(e0.avance.total_pasos, 4);
        assert_eq!(e0.avance.pasos_hechos, 2);
        assert_eq!(e0.avance.paso_actual, Some(2));
        assert_eq!(e0.avance.pasos[0].estado, EstadoPasoPlan::Hecho);
        assert!(!e0.avance.pasos[0].evidencia.is_empty());
        assert_eq!(e0.avance.pasos[1].estado, EstadoPasoPlan::Hecho);
        assert!(!e0.avance.pasos[1].evidencia.is_empty());
        assert_eq!(e0.avance.pasos[2].estado, EstadoPasoPlan::EnCurso);
        assert_eq!(e0.avance.pasos[3].estado, EstadoPasoPlan::Pendiente);
        assert_eq!(e0.avance.supuestos.len(), 1);
        assert_eq!(e0.ahora.estado, EstadoActividadAhora::Reintentando);
        assert!(!e0.ahora.ultimos_eventos.is_empty());
        assert!(e0.ahora.resumen_repeticiones.as_deref().unwrap_or("").contains("reintento"));

        // Etapa 1: agrega eventos nuevos manteniendo el paso 2 en curso.
        let e1 = fase_demo_en_segundo(SEGUNDOS_POR_ETAPA);
        assert_eq!(e1.avance.paso_actual, Some(2));
        assert!(e1.ahora.ultimos_eventos.len() > e0.ahora.ultimos_eventos.len());
        assert_eq!(e1.ahora.estado, EstadoActividadAhora::Construyendo);

        // Etapa 2: el paso 2 termina y empieza el paso 3.
        let e2 = fase_demo_en_segundo(SEGUNDOS_POR_ETAPA * 2);
        assert_eq!(e2.avance.pasos_hechos, 3);
        assert_eq!(e2.avance.paso_actual, Some(3));
        assert_eq!(e2.avance.pasos[2].estado, EstadoPasoPlan::Hecho);
        assert_eq!(e2.avance.pasos[3].estado, EstadoPasoPlan::EnCurso);

        // Etapa 3: revisando el último paso con evento adicional.
        let e3 = fase_demo_en_segundo(SEGUNDOS_POR_ETAPA * 3);
        assert_eq!(e3.ahora.estado, EstadoActividadAhora::Revisando);
        assert!(e3.ahora.ultimos_eventos.len() > e2.ahora.ultimos_eventos.len());
    }

    #[test]
    fn pregunta_y_actividad_demo_responden_sin_proveedores() {
        let resp = responder_pregunta("¿Por qué 5 capítulos?");
        assert!(resp.texto.contains("5 capítulos"));
        assert!(resp.contexto_bytes > 0);

        let resp2 = responder_pregunta("¿Cuánto le falta?");
        assert!(resp2.texto.contains("Modo historia"));

        let act = actividad_demo(0);
        assert!(act.total >= 4);
        assert_eq!(act.pasos.len(), act.total);
        assert!(actividad_demo(act.total).pasos.is_empty());
    }
}
