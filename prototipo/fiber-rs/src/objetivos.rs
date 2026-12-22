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
    #[serde(default, skip_serializing_if = "crate::destrabador::Configuracion::es_defecto")]
    pub destrabador: crate::destrabador::Configuracion,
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
            destrabador: Default::default(),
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

impl TareaInput {
    pub(crate) fn es_fase_prevista(&self) -> bool {
        self.variantes.iter().any(|v| v.manifiesto.pointer("/datos_proyecto/plan_fase").is_some_and(|p| !p.is_null()))
            || self.id.strip_prefix("fase-").and_then(|n| n.parse::<usize>().ok()).is_some_and(|n| n > 0)
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rtk_tokens_ahorrados: Option<u64>,
}

impl UsoObservado {
    pub fn desde_recibos(recibos: &[crate::evidence::ReciboInvocacion]) -> Self {
        let mut invocaciones_por_proveedor = BTreeMap::new();
        let mut duracion_ms = Some(0u64);
        let mut rtk_tokens_ahorrados = None::<u64>;
        for recibo in recibos {
            if let Some(tokens) = recibo.rtk_tokens_ahorrados {
                rtk_tokens_ahorrados = Some(rtk_tokens_ahorrados.unwrap_or_default().saturating_add(tokens));
            }
            *invocaciones_por_proveedor.entry(recibo.agent.clone()).or_insert(0) += 1;
            duracion_ms = duracion_ms.zip(recibo.start_ms.zip(recibo.end_ms))
                .and_then(|(total, (inicio, fin))| fin.checked_sub(inicio).and_then(|d| total.checked_add(d)));
        }
        Self { invocaciones_por_proveedor, duracion_ms, rtk_tokens_ahorrados }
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
    /// Número del intento excepcional autorizado, incluso si queda en espera por cuota.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intento_concedido: Option<u32>,
    pub repetidos: u32,
    pub firma_error: Option<String>,
    pub mision: Option<String>,
    pub historial_misiones: Vec<String>,
    /// Última misión descartada al empezar de cero. Nunca se usa su relevo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relevo_descartado: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ajuste_proximo_intento: Option<crate::objetivo_alcance::AjusteIntento>,
    #[serde(default, skip_serializing_if = "crate::destrabador::Historial::vacio")]
    pub destrabador: crate::destrabador::Historial,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rama_integracion: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub espera_cuota: Option<EsperaCuota>,
    /// Cuentas de Codex, Claude y Gravity con las que arrancó el último intento.
    #[serde(default)]
    pub cuentas_intento: [Option<String>; 3],
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct EsperaCuota {
    pub agente: String,
    pub hasta_unix: u64,
    #[serde(default)]
    pub hora_conocida: bool,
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
    #[serde(default)]
    pub invocaciones_cierre: u64,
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
    pub fn agoto_por_pruebas(&self) -> bool {
        self.estado == EstadoTarea::Fallida
            && self.firma_error.as_deref() == Some(crate::mission_orchestration::FALLO_PRUEBAS)
    }

    pub fn esperando_cuota(&self) -> bool {
        self.estado == EstadoTarea::Pendiente && self.espera_cuota.is_some()
    }

    pub fn nueva(entrada: TareaInput) -> Self {
        let cuenta = entrada.cuenta.clone();
        let motivo = if entrada.revision_manual { "Pendiente de autorización del operador" }
            else { "Pendiente de despacho automático" };
        Self {
            entrada,
            estado: EstadoTarea::Pendiente,
            variante: 0,
            intentos: 0,
            intentos_agente: 0,
            intento_concedido: None,
            repetidos: 0,
            firma_error: None,
            mision: None,
            historial_misiones: Vec::new(),
            relevo_descartado: None,
            ajuste_proximo_intento: None,
            destrabador: Default::default(),
            uso_intentos: Vec::new(),
            motivo: motivo.into(),
            base_integrada: None,
            division_aplicada: false,
            candidato_reversion: None,
            intento_aprobado: false,
            diagnostico: None,
            arranque_reserva: None,
            cuentas_intento: Default::default(),
            checkpoint: None,
            cuenta,
            rama_fase: None,
            commit_fase: None,
            integrada_en: None,
            rama_integracion: None,
            espera_cuota: None,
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
    pub fn ejecucion_automatica(&self) -> bool {
        self.politica.permisos.is_some() || self.tareas.iter().any(|t| t.entrada.es_fase_prevista())
    }

    pub fn desbloquear_plan_automatico(&mut self) {
        if !self.ejecucion_automatica() { return; }
        for t in &mut self.tareas {
            t.entrada.revision_manual = false;
            if Self::espera_inicio_legado(t) {
                t.estado = EstadoTarea::Pendiente;
                t.motivo = "Pendiente de despacho automático".into();
            }
        }
    }

    pub(crate) fn espera_inicio_legado(t: &Tarea) -> bool {
        t.intentos == 0 && matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion)
            && (crate::fases_integracion::bloqueo_base_legado(&t.motivo)
                || t.motivo == "Pendiente de autorización del operador"
                || t.motivo.contains("autoriza el primer intento"))
    }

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
                if self.ejecucion_automatica() {
                    return if self.pausado { EstadoObjetivo::Pausado } else { EstadoObjetivo::EnCurso };
                }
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
        self.lista_en(i, crate::cuota_espera::ahora_secs())
    }

    /// Comprueba si la tarea en índice `i` está lista para ser despachada en el instante `ahora_secs`.
    pub fn lista_en(&self, i: usize, ahora_secs: u64) -> bool {
        if self.pausado || self.cancelado || self.vencido || i >= self.tareas.len() {
            return false;
        }
        let t = &self.tareas[i];
        if t.estado != EstadoTarea::Pendiente {
            return false;
        }
        if t.espera_cuota.as_ref().is_some_and(|e| e.hasta_unix > ahora_secs) {
            return false;
        }
        if t.entrada.revision_manual && !t.intento_aprobado && !self.ejecucion_automatica() {
            return false;
        }
        t.entrada.depende_de.iter().all(|dep| {
            self.tareas
                .iter()
                .any(|p| p.entrada.id == *dep && p.estado == EstadoTarea::Verificada
                    && (!self.ejecucion_automatica() || p.rama_fase.is_none()))
        })
    }

    /// Comprueba que la aceptación corresponde al plan intacto antes de cualquier intento.
    pub fn autorizar_plan_inicial(&self) -> Result<(), String> {
        if self.tareas.is_empty() || self.tareas.iter().any(|t| {
            t.estado != EstadoTarea::Pendiente || t.intentos != 0 || !t.entrada.es_fase_prevista()
        }) {
            return Err("La aceptación solo aplica al primer inicio de un plan revisado.".into());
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

    pub(crate) fn reserva_intento(&self, i: usize) -> u64 {
        let costo = self.costo_intento(i);
        self.politica.max_invocaciones.map_or(costo, |max| costo.min(max.saturating_sub(self.invocaciones_reservadas)))
    }

    pub fn permite_intento(&self, i: usize) -> bool {
        self.reserva_intento(i) > 0 || self.costo_intento(i) == 0
    }

    /// Aplica el resultado de un fallo a la tarea `i`, administrando reintentos y política.
    pub fn fallo(&mut self, i: usize, firma: String, bloqueo: bool) {
        self.fallo_con_motivo(i, firma.clone(), firma, bloqueo);
    }

    /// Aplica un fallo conservando la firma técnica separada del motivo visible.
    pub fn fallo_con_motivo(&mut self, i: usize, firma: String, motivo: String, bloqueo: bool) {
        self.clasificar_fallo(i, firma, motivo, bloqueo, false);
    }

    pub(crate) fn fallo_pruebas(&mut self, i: usize) {
        use crate::mission_orchestration::{FALLO_PRUEBAS, MOTIVO_FALLO_PRUEBAS};
        let motivo = format!("{FALLO_PRUEBAS}: {MOTIVO_FALLO_PRUEBAS}");
        self.clasificar_fallo(i, FALLO_PRUEBAS.into(), motivo.clone(), false, true);
        if self.presupuesto_agotado() {
            self.fallar_por_presupuesto(i);
            return;
        }
        let automatica = self.ejecucion_automatica();
        let t = &mut self.tareas[i];
        t.diagnostico = Some(Diagnostico::Pruebas);
        t.motivo = motivo;
        t.intento_aprobado = t.estado == EstadoTarea::Pendiente && !automatica;
    }

    fn clasificar_fallo(&mut self, i: usize, firma: String, motivo: String, bloqueo: bool, pruebas: bool) {
        let automatica = pruebas || self.ejecucion_automatica();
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

        if t.intentos >= self.politica.intentos_totales || t.intento_concedido == Some(t.intentos) {
            t.estado = EstadoTarea::Fallida;
            return;
        }

        if !pruebas && t.repetidos >= self.politica.estancamiento {
            t.estado = if automatica { EstadoTarea::Fallida } else { EstadoTarea::EsperandoAprobacion };
            t.motivo = format!(
                "Pausa por estancamiento: {} firmas consecutivas iguales. Último fallo: {}",
                t.repetidos, t.motivo
            );
            return;
        }

        // Si se agotaron los intentos del agente actual
        if t.intentos_agente >= self.politica.intentos_por_agente {
            if t.variante < self.politica.sustituciones && t.variante + 1 < t.entrada.variantes.len() {
                if automatica || self.politica.modo == Modo::AutonomoControlado {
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
        if automatica || (self.politica.modo == Modo::AutonomoControlado && !t.entrada.revision_manual) {
            t.estado = EstadoTarea::Pendiente;
        } else {
            t.estado = EstadoTarea::EsperandoAprobacion;
        }
    }
}

mod tiempo;
pub use tiempo::{tiempo_actual_rfc3339, formatear_rfc3339, parsear_tiempo_rfc3339};
