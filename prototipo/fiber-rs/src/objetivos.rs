//! Contratos y tipos de objetivos persistentes en Quimera.
//!
//! Las políticas son entradas exclusivas del operador humano; ningún modelo de IA
//! puede alterar políticas, aprobar tareas ni declarar una tarea verificada.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::contracts::sha256_hex;
use crate::mission::{validar_manifiesto, ManifiestoMision, MISSION_IMPLEMENTERS};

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

impl NuevoObjetivo {
    /// Valida exhaustivamente la solicitud de creación de un objetivo.
    pub fn validar(&self) -> Result<(), String> {
        if let Some(id) = &self.cuenta_codex { crate::cuentas_codex::validar_id(id)?; }
        if let Some(id) = &self.cuenta_claude { crate::cuentas_codex::validar_id(id)?; }
        if let Some(id) = &self.cuenta_agy { crate::cuentas_codex::validar_id(id)?; }
        uuid::Uuid::parse_str(&self.solicitud_id)
            .map_err(|_| "El parámetro 'solicitud_id' debe ser un UUID válido")?;

        let tit = self.titulo.trim();
        if tit.is_empty() || tit.chars().count() > 200 {
            return Err("El título del objetivo debe tener entre 1 y 200 caracteres".into());
        }

        if self.politica.intentos_totales == 0 {
            return Err("La política debe permitir al menos 1 intento total".into());
        }
        if self.politica.intentos_por_agente == 0
            || self.politica.intentos_por_agente > self.politica.intentos_totales
        {
            return Err(
                "Los intentos por agente deben ser mayores a 0 y no exceder los intentos totales"
                    .into(),
            );
        }
        if self.politica.estancamiento == 0 {
            return Err("El umbral de estancamiento debe ser al menos 1".into());
        }
        if self.politica.max_fases_por_corrida == Some(0) {
            return Err("max_fases_por_corrida debe ser mayor que 0".into());
        }
        if !(1..=4).contains(&self.politica.concurrencia_maxima_fases) {
            return Err("concurrencia_maxima_fases debe ser un entero entre 1 y 4".into());
        }

        if self.tareas.is_empty() || self.tareas.len() > 50 {
            return Err("El objetivo debe tener entre 1 y 50 tareas".into());
        }

        let mut ids_vistos = HashSet::new();
        for t in &self.tareas {
            if let Some(id) = &t.cuenta {
                crate::cuentas_codex::validar_id(id)?;
            }
            let tid = t.id.trim();
            if tid.is_empty() || tid.len() > 64 {
                return Err("El id de cada tarea debe tener entre 1 y 64 caracteres".into());
            }
            if !tid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
                return Err(format!(
                    "El id de tarea '{tid}' contiene caracteres inválidos (solo alfanuméricos, guion y guion bajo)"
                ));
            }
            if !ids_vistos.insert(t.id.clone()) {
                return Err(format!("Id de tarea duplicado: '{}'", t.id));
            }
            if t.criterio.trim().is_empty() || t.criterio.chars().count() > 2000 {
                return Err(format!(
                    "El criterio de la tarea '{}' debe tener entre 1 y 2000 caracteres",
                    t.id
                ));
            }
            if t.variantes.is_empty() {
                return Err(format!("La tarea '{}' debe tener al menos una variante", t.id));
            }

            // Validar manifiesto de cada variante con el validador oficial S0 de fiber-rs
            let mut manifiestos_validados = Vec::new();
            for v in &t.variantes {
                if !MISSION_IMPLEMENTERS.contains(&v.agente.as_str()) {
                    return Err(format!(
                        "La tarea '{}' especifica un agente no soportado '{}'",
                        t.id, v.agente
                    ));
                }
                let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone())
                    .map_err(|e| format!("Manifiesto inválido en tarea '{}': {e}", t.id))?;
                validar_manifiesto(&m)
                    .map_err(|e| format!("Error en manifiesto de tarea '{}': {e}", t.id))?;
                if m.budget.as_ref().and_then(|b| b.max_repairs).unwrap_or(0) > self.politica.permisos.map(|p| p.limites().0).unwrap_or(0) {
                    return Err(format!(
                        "La tarea '{}' supera las reparaciones internas admitidas por su política de permisos",
                        t.id
                    ));
                }
                manifiestos_validados.push(m);
            }

            // Excluir archivos de aceptación del alcance de escritura
            for arch in &t.archivos_aceptacion {
                for m in &manifiestos_validados {
                    if crate::scope_audit::ruta_autorizada(arch, &m.authorized_files)
                        || m.assignments.iter().any(|a| crate::scope_audit::ruta_autorizada(arch, &a.write_scope))
                    {
                        return Err(format!(
                            "El archivo de aceptación '{arch}' no puede estar en el alcance de escritura de la tarea '{}'",
                            t.id
                        ));
                    }
                }
            }

            // Las variantes deben coincidir en proyecto, objetivo y presupuesto base
            let m0 = &manifiestos_validados[0];
            for m in &manifiestos_validados[1..] {
                if m.project != m0.project
                    || m.objective != m0.objective
                    || m.authorized_files != m0.authorized_files
                {
                    return Err(format!(
                        "Las variantes de la tarea '{}' solo pueden diferir en el implementador",
                        t.id
                    ));
                }
            }
        }

        // Validación de dependencias y detección de ciclos (Kahn / orden topológico)
        let mut in_degree: HashMap<&str, usize> = HashMap::new();
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for t in &self.tareas {
            in_degree.insert(&t.id, 0);
            adj.insert(&t.id, Vec::new());
        }
        for t in &self.tareas {
            for dep in &t.depende_de {
                if !in_degree.contains_key(dep.as_str()) {
                    return Err(format!(
                        "La tarea '{}' depende de '{}' que no existe en el objetivo",
                        t.id, dep
                    ));
                }
                if dep == &t.id {
                    return Err(format!("La tarea '{}' no puede depender de sí misma", t.id));
                }
                adj.get_mut(dep.as_str()).unwrap().push(&t.id);
                *in_degree.get_mut(t.id.as_str()).unwrap() += 1;
            }
        }

        let mut queue = VecDeque::new();
        for (&id, &deg) in &in_degree {
            if deg == 0 {
                queue.push_back(id);
            }
        }

        let mut visitados = 0;
        while let Some(u) = queue.pop_front() {
            visitados += 1;
            if let Some(vecinos) = adj.get(u) {
                for &v in vecinos {
                    let deg = in_degree.get_mut(v).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(v);
                    }
                }
            }
        }

        if visitados != self.tareas.len() {
            return Err("Las dependencias entre tareas contienen un ciclo o son inválidas".into());
        }

        // Exigir que las dependencias aparezcan antes en la lista para claridad operativa
        let mut vistos_en_orden = BTreeSet::new();
        for t in &self.tareas {
            for dep in &t.depende_de {
                if !vistos_en_orden.contains(dep) {
                    return Err(format!(
                        "La tarea '{}' debe aparecer después de su dependencia '{}'",
                        t.id, dep
                    ));
                }
            }
            vistos_en_orden.insert(t.id.clone());
        }

        Ok(())
    }

    /// Construye la entidad de objetivo persistente a partir de la entrada validada.
    pub fn construir(self) -> Objetivo {
        let canonical_str =
            serde_json::to_string(&self).expect("NuevoObjetivo debe ser serializable a JSON");
        let firma_solicitud = sha256_hex(&canonical_str);
        let ahora_rfc3339 = tiempo_actual_rfc3339();

        Objetivo {
            mensajes: Vec::new(),
            cuenta_codex: self.cuenta_codex,
            cuenta_claude: self.cuenta_claude,
            cuenta_agy: self.cuenta_agy,
            id: self.solicitud_id,
            firma_solicitud,
            titulo: self.titulo,
            politica: self.politica,
            pausado: true,
            cancelado: false,
            creado_en: ahora_rfc3339,
            invocaciones_reservadas: 0,
            vencido: false,
            revision_plan: 0,
            observaciones_host: Vec::new(),
            tareas: self.tareas.into_iter().map(Tarea::nueva).collect(),
            avisos: Vec::new(),
            fases_verificadas_corrida: 0,
        }
    }
}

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
            return EstadoObjetivo::Verificado;
        }
        if self.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            return EstadoObjetivo::EnCurso;
        }
        if self
            .tareas
            .iter()
            .any(|t| t.estado == EstadoTarea::EsperandoAprobacion)
        {
            return EstadoObjetivo::EsperandoOperador;
        }
        if self.pausado {
            return EstadoObjetivo::Pausado;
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
        tarea.entrada.variantes[tarea.variante]
            .manifiesto
            .pointer("/budget/max_provider_invocations")
            .and_then(Value::as_u64)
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

/// Devuelve la fecha/hora actual formateada en RFC3339 UTC.
pub fn tiempo_actual_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    formatear_rfc3339(secs)
}

/// Formatea segundos UNIX a cadena RFC3339 UTC.
pub fn formatear_rfc3339(secs: u64) -> String {
    let dias = secs / 86400;
    let resto_dia = secs % 86400;
    let horas = resto_dia / 3600;
    let minutos = (resto_dia % 3600) / 60;
    let segundos = resto_dia % 60;

    let (anio, mes, dia) = dias_a_fecha(dias);
    format!("{anio:04}-{mes:02}-{dia:02}T{horas:02}:{minutos:02}:{segundos:02}Z")
}

/// Parsea una cadena RFC3339 básica a segundos UNIX.
pub fn parsear_tiempo_rfc3339(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.len() < 19 {
        return None;
    }
    let anio: u64 = s[0..4].parse().ok()?;
    let mes: u64 = s[5..7].parse().ok()?;
    let dia: u64 = s[8..10].parse().ok()?;
    let hora: u64 = s[11..13].parse().ok()?;
    let min: u64 = s[14..16].parse().ok()?;
    let sec: u64 = s[17..19].parse().ok()?;

    if !(1..=12).contains(&mes)
        || !(1..=31).contains(&dia)
        || hora > 23
        || min > 59
        || sec > 60
    {
        return None;
    }
    let dias = fecha_a_dias(anio, mes, dia)?;
    Some(dias * 86400 + hora * 3600 + min * 60 + sec)
}

fn dias_a_fecha(mut dias: u64) -> (u64, u64, u64) {
    let mut anio = 1970;
    loop {
        let bisiesto = es_bisiesto(anio);
        let dias_anio = if bisiesto { 366 } else { 365 };
        if dias < dias_anio {
            break;
        }
        dias -= dias_anio;
        anio += 1;
    }
    let dias_mes = if es_bisiesto(anio) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    let mut mes = 1;
    for &d in &dias_mes {
        if dias < d {
            break;
        }
        dias -= d;
        mes += 1;
    }
    (anio, mes, dias + 1)
}

fn fecha_a_dias(anio: u64, mes: u64, dia: u64) -> Option<u64> {
    if anio < 1970 {
        return None;
    }
    let mut dias = 0;
    for y in 1970..anio {
        dias += if es_bisiesto(y) { 366 } else { 365 };
    }
    let dias_mes = if es_bisiesto(anio) {
        [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    } else {
        [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]
    };
    for m in 1..mes {
        dias += dias_mes[(m - 1) as usize];
    }
    dias += dia - 1;
    Some(dias)
}

fn es_bisiesto(anio: u64) -> bool {
    (anio.is_multiple_of(4) && !anio.is_multiple_of(100)) || anio.is_multiple_of(400)
}
