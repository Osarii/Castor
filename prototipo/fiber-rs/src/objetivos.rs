//! Contratos y tipos de objetivos persistentes en Quimera.
//!
//! Las políticas son entradas exclusivas del operador humano; ningún modelo de IA
//! puede alterar políticas, aprobar tareas ni declarar una tarea verificada.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;


/// Modo de ejecución del objetivo persistente.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Supervisado,
    Semiautonomo,
    AutonomoControlado,
}

/// Ventana UTC permitida para despachar intentos.
pub use crate::objetivo_horario::VentanaUtc;
fn concurrencia_uno() -> u8 { 1 }
fn es_concurrencia_uno(valor: &u8) -> bool { *valor == 1 }
fn es_falso(valor: &bool) -> bool { !valor }

/// Política de reintentos, límites y autonomía.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Politica {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permisos: Option<crate::permisos::ModoPermisos>,
    pub modo: Modo,
    pub intentos_por_agente: u32,
    pub intentos_totales: u32,
    pub sustituciones: usize,
    pub estancamiento: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ventanas_utc: Vec<VentanaUtc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vence_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_invocaciones: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_fases_por_corrida: Option<u32>,
    #[serde(default = "concurrencia_uno", skip_serializing_if = "es_concurrencia_uno")]
    pub concurrencia_maxima_fases: u8,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub repartir_cuentas: bool,
}

impl Default for Politica {
    fn default() -> Self {
        Self {
            permisos: None,
            modo: Modo::Supervisado,
            intentos_por_agente: 3,
            intentos_totales: 6,
            sustituciones: 1,
            estancamiento: 2,
            ventanas_utc: Vec::new(),
            vence_en: None,
            max_invocaciones: None,
            max_fases_por_corrida: None,
            concurrencia_maxima_fases: 1,
            repartir_cuentas: false,
        }
    }
}

/// Variante de agente para una tarea.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Variante {
    pub agente: String,
    pub manifiesto: Value,
}

/// Definición de entrada para una tarea.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TareaInput {
    pub id: String,
    pub criterio: String,
    #[serde(default)]
    pub depende_de: Vec<String>,
    pub variantes: Vec<Variante>,
    #[serde(default)]
    pub revision_manual: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archivos_aceptacion: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prueba_aceptacion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta: Option<String>,
}

/// Solicitud de creación de un objetivo.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct NuevoObjetivo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_codex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_claude: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_agy: Option<String>,
    pub solicitud_id: String,
    pub titulo: String,
    #[serde(default)]
    pub politica: Politica,
    pub tareas: Vec<TareaInput>,
}

/// Estados de alto nivel del objetivo (según contrato de Quimera).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoObjetivo {
    Pausado,
    EnCurso,
    EsperandoOperador,
    Verificado,
    Cancelado,
    Bloqueado,
}

/// Estados de una tarea (según contrato de Quimera).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoTarea {
    Pendiente,
    EsperandoAprobacion,
    EnCurso,
    Verificada,
    Parcial,
    Fallida,
    FallidaAuditoria,
    AuditoriaIncompleta,
    Descartada,
    Bloqueada,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Diagnostico {
    Pruebas,
    Auditoria,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Traspaso {
    pub intento: u32,
    pub mision_anterior: String,
    pub diagnostico: Diagnostico,
}

impl Traspaso {
    pub fn instruccion(&self) -> String {
        let estrategia = match self.diagnostico {
            Diagnostico::Pruebas => {
                "Identifique primero qué comportamiento espera la prueba que falla y compruebe una hipótesis antes de editar. Conserve los criterios de aceptación."
            }
            Diagnostico::Auditoria => {
                "Contraste primero la implementación con el contrato y revise los casos límite. Compruebe una hipótesis distinta antes de proponer cambios."
            }
        };
        format!(
            "\n\nIntento {} del objetivo. Misión anterior: {}. {} El alcance, los permisos y las pruebas autorizadas siguen definidos por S0.",
            self.intento, self.mision_anterior, estrategia
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CandidatoReversion {
    pub commit: String,
    pub referencia: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsoIntento {
    pub mision: String,
    pub agente: String,
    pub reservadas: u64,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reservadas_por_proveedor: BTreeMap<String, u64>,
    pub uso_observado: Option<UsoObservado>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct UsoObservado {
    pub invocaciones_por_proveedor: BTreeMap<String, u64>,
    pub duracion_ms: Option<u64>,
}

impl UsoObservado {
    pub fn desde_recibos(recibos: &[crate::evidence::ReciboInvocacion]) -> Self {
        let mut invocaciones_por_proveedor = BTreeMap::new();
        let mut duracion_ms = Some(0u64);
        for recibo in recibos {
            *invocaciones_por_proveedor.entry(recibo.agent.clone()).or_insert(0) += 1;
            duracion_ms = duracion_ms.zip(recibo.start_ms.zip(recibo.end_ms))
                .and_then(|(total, (inicio, fin))| fin.checked_sub(inicio).and_then(|d| total.checked_add(d)));
        }
        Self { invocaciones_por_proveedor, duracion_ms }
    }
}

/// Representación interna persistente de una tarea.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Tarea {
    pub entrada: TareaInput,
    pub estado: EstadoTarea,
    pub variante: usize,
    pub intentos: u32,
    pub intentos_agente: u32,
    pub repetidos: u32,
    pub firma_error: Option<String>,
    pub mision: Option<String>,
    pub historial_misiones: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uso_intentos: Vec<UsoIntento>,
    pub motivo: String,
    #[serde(default)]
    pub base_integrada: Option<String>,
    #[serde(default)]
    pub division_aplicada: bool,
    #[serde(default)]
    pub candidato_reversion: Option<CandidatoReversion>,
    #[serde(default)]
    pub intento_aprobado: bool,
    #[serde(default)]
    pub diagnostico: Option<Diagnostico>,
    #[serde(default)]
    pub arranque_reserva: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<CheckpointTarea>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta: Option<String>,
    /// Rama `castor/fase/<run_id>` con el resultado verificado, pendiente de integrar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rama_fase: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_fase: Option<String>,
    /// HEAD resultante cuando la compuerta `confirmar_integracion` integró la rama.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub integrada_en: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct CheckpointTarea {
    pub run_id: String,
    pub archivos_tocados: Vec<String>,
    pub base_commit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_rama: Option<String>,
}

/// Representación interna persistente de un objetivo.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Objetivo {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mensajes: Vec<crate::mensajes_cola::MensajeCola>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_codex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_claude: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cuenta_agy: Option<String>,
    pub id: String,
    pub firma_solicitud: String,
    pub titulo: String,
    pub politica: Politica,
    pub pausado: bool,
    pub cancelado: bool,
    pub creado_en: String,
    pub invocaciones_reservadas: u64,
    pub vencido: bool,
    pub revision_plan: u64,
    #[serde(default)]
    pub observaciones_host: Vec<Value>,
    pub tareas: Vec<Tarea>,
    #[serde(default)]
    pub avisos: Vec<String>,
    #[serde(default)]
    pub fases_verificadas_corrida: u32,
}

mod entrada;

impl Tarea {
    pub fn nueva(entrada: TareaInput) -> Self {
        let cuenta = entrada.cuenta.clone();
        Self {
            entrada,
            estado: EstadoTarea::Pendiente,
            variante: 0,
            intentos: 0,
            intentos_agente: 0,
            repetidos: 0,
            firma_error: None,
            mision: None,
            historial_misiones: Vec::new(),
            uso_intentos: Vec::new(),
            motivo: "Pendiente de autorización del operador".into(),
            base_integrada: None,
            division_aplicada: false,
            candidato_reversion: None,
            intento_aprobado: false,
            diagnostico: None,
            arranque_reserva: None,
            checkpoint: None,
            cuenta,
            rama_fase: None,
            commit_fase: None,
            integrada_en: None,
        }
    }

    /// Reanuda explícitamente una tarea parcial conservando su checkpoint para inspección.
    pub fn reanudar(&mut self) -> Result<(), String> {
        if self.estado != EstadoTarea::Parcial {
            return Err("Solo una tarea parcial puede reanudarse".into());
        }
        self.estado = EstadoTarea::Pendiente;
        self.motivo = "Reanudada explícitamente desde su checkpoint".into();
        Ok(())
    }
}

impl Objetivo {
    /// Determina el estado consolidado del objetivo según el contrato.
    pub fn estado(&self) -> EstadoObjetivo {
        if self.cancelado {
            return EstadoObjetivo::Cancelado;
        }
        if self.tareas.iter().any(|t| t.estado == EstadoTarea::Bloqueada) {
            return EstadoObjetivo::Bloqueado;
        }
        if !self.tareas.is_empty()
            && self
                .tareas
                .iter()
                .all(|t| t.estado == EstadoTarea::Verificada || t.estado == EstadoTarea::Descartada)
            && self.tareas.iter().any(|t| t.estado == EstadoTarea::Verificada)
        {
            if self.tareas.iter().any(|t| t.rama_fase.is_some() && t.integrada_en.is_none()) {
                return EstadoObjetivo::EsperandoOperador;
            }
            return EstadoObjetivo::Verificado;
        }
        if self.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            return EstadoObjetivo::EnCurso;
        }
        if self
            .tareas
            .iter()
            .any(|t| matches!(t.estado, EstadoTarea::EsperandoAprobacion | EstadoTarea::AuditoriaIncompleta | EstadoTarea::FallidaAuditoria))
        {
            return EstadoObjetivo::EsperandoOperador;
        }
        if self.pausado {
            return EstadoObjetivo::Pausado;
        }
        if !self.tareas.iter().any(|t| t.estado == EstadoTarea::Pendiente)
            && self.tareas.iter().any(|t| matches!(t.estado, EstadoTarea::Fallida | EstadoTarea::Parcial))
        {
            return EstadoObjetivo::EsperandoOperador;
        }
        EstadoObjetivo::EnCurso
    }

    /// Comprueba si la tarea en índice `i` está lista para ser despachada.
    pub fn lista(&self, i: usize) -> bool {
        if self.pausado || self.cancelado || i >= self.tareas.len() {
            return false;
        }
        let t = &self.tareas[i];
        if t.estado != EstadoTarea::Pendiente {
            return false;
        }
        if t.entrada.revision_manual && !t.intento_aprobado {
            return false;
        }
        t.entrada.depende_de.iter().all(|dep| {
            self.tareas
                .iter()
                .any(|p| p.entrada.id == *dep && p.estado == EstadoTarea::Verificada)
        })
    }

    /// La confirmación del plan completo autoriza únicamente los primeros intentos del plan intacto.
    pub fn autorizar_plan_inicial(&mut self) -> Result<(), String> {
        if self.tareas.is_empty() || self.tareas.iter().any(|t| {
            t.estado != EstadoTarea::Pendiente || t.intentos != 0 ||
                t.entrada.variantes.iter().any(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase").is_none())
        }) {
            return Err("La autorización del plan completo solo aplica al primer inicio de un plan revisado.".into());
        }
        for tarea in &mut self.tareas {
            tarea.intento_aprobado = true;
        }
        Ok(())
    }

    /// Comprueba si el objetivo ha expirado en la fecha/hora indicada (segundos UNIX).
    pub fn vencio(&self, ahora_secs: u64) -> bool {
        let limite_secs = self.politica.vence_en.as_deref().and_then(parsear_tiempo_rfc3339);
        crate::objetivo_horario::esta_vencido(ahora_secs, limite_secs)
    }

    /// Comprueba si el despacho está en horario habilitado.
    pub fn en_horario(&self, ahora_secs: u64) -> bool {
        let limite_secs = self.politica.vence_en.as_deref().and_then(parsear_tiempo_rfc3339);
        crate::objetivo_horario::puede_iniciar_con_vencimiento(
            ahora_secs,
            &self.politica.ventanas_utc,
            limite_secs,
        )
    }

    /// Estima el costo en invocaciones de un intento para la tarea `i`.
    pub fn costo_intento(&self, i: usize) -> u64 {
        let tarea = &self.tareas[i];
        tarea
            .entrada
            .variantes
            .get(tarea.variante)
            .and_then(|v| {
                v.manifiesto.pointer("/budget/max_provider_invocations").and_then(Value::as_u64)
                    .or_else(|| {
                        let manifiesto = serde_json::from_value(v.manifiesto.clone()).ok()?;
                        Some(u64::from(crate::mission_orchestration::presupuesto_automatico(&manifiesto)))
                    })
            })
            .unwrap_or(3)
    }

    /// Comprueba si el presupuesto restante cubre un intento de la tarea `i`.
    pub fn permite_intento(&self, i: usize) -> bool {
        match self.politica.max_invocaciones {
            Some(max) => {
                let restante = max.saturating_sub(self.invocaciones_reservadas);
                self.costo_intento(i) <= restante
            }
            None => true,
        }
    }

    /// Aplica el resultado de un fallo a la tarea `i`, administrando reintentos y política.
    pub fn fallo(&mut self, i: usize, firma: String, bloqueo: bool) {
        self.fallo_con_motivo(i, firma.clone(), firma, bloqueo);
    }

    /// Aplica un fallo conservando la firma técnica separada del motivo visible.
    pub fn fallo_con_motivo(&mut self, i: usize, firma: String, motivo: String, bloqueo: bool) {
        let t = &mut self.tareas[i];
        if t.firma_error.as_deref() == Some(&firma) {
            t.repetidos += 1;
        } else {
            t.repetidos = 1;
        }
        t.firma_error = Some(firma.clone());
        t.motivo = if motivo.starts_with("BLOQUEO:")
            || motivo.starts_with("CONFLICTO_INTEGRACION")
            || motivo.starts_with("Fase cancelada")
            || motivo.starts_with("Límite")
        {
            motivo
        } else {
            motivo.chars().take(600).collect()
        };

        if bloqueo {
            t.estado = EstadoTarea::Bloqueada;
            return;
        }

        if t.intentos >= self.politica.intentos_totales {
            t.estado = EstadoTarea::Fallida;
            return;
        }

        if t.repetidos >= self.politica.estancamiento {
            t.estado = EstadoTarea::EsperandoAprobacion;
            t.motivo = format!(
                "Pausa por estancamiento: {} firmas consecutivas iguales. Requiere revisión del operador. Último fallo: {}",
                t.repetidos, t.motivo
            );
            return;
        }

        // Si se agotaron los intentos del agente actual
        if t.intentos_agente >= self.politica.intentos_por_agente {
            if t.variante < self.politica.sustituciones && t.variante + 1 < t.entrada.variantes.len() {
                if self.politica.modo == Modo::AutonomoControlado {
                    // Sustitución de agente: NO se reinicia el contador total de intentos
                    t.variante += 1;
                    t.intentos_agente = 0;
                    t.intento_aprobado = false;
                    t.estado = EstadoTarea::Pendiente;
                    t.motivo = format!(
                        "Sustitución de agente a '{}' tras agotar intentos del anterior",
                        t.entrada.variantes[t.variante].agente
                    );
                    return;
                } else {
                    t.estado = EstadoTarea::EsperandoAprobacion;
                    t.motivo =
                        "Intentos del agente agotados. Requiere autorización del operador para sustituir agente."
                            .into();
                    return;
                }
            } else {
                t.estado = EstadoTarea::Fallida;
                t.motivo = "Agotadas todas las variantes autorizadas para la tarea".into();
                return;
            }
        }

        // Si es autónomo controlado y no requiere revisión manual por cada intento, se vuelve a encolar
        if self.politica.modo == Modo::AutonomoControlado && !t.entrada.revision_manual {
            t.estado = EstadoTarea::Pendiente;
        } else {
            t.estado = EstadoTarea::EsperandoAprobacion;
        }
    }
}

mod tiempo;
pub use tiempo::{tiempo_actual_rfc3339, formatear_rfc3339, parsear_tiempo_rfc3339};
