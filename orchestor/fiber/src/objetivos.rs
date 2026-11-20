//! Durable objective contracts. Policies are operator input, never model output.
use crate::objetivo_horario::VentanaUtc;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    Supervisado,
    Semiautonomo,
    AutonomoControlado,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Politica {
    pub modo: Modo,
    pub intentos_por_agente: u32,
    pub intentos_totales: u32,
    pub sustituciones: usize,
    pub estancamiento: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ventanas_utc: Vec<VentanaUtc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vence_en: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_invocaciones: Option<u64>,
}
impl Default for Politica {
    fn default() -> Self {
        Self {
            modo: Modo::Supervisado,
            intentos_por_agente: 3,
            intentos_totales: 6,
            sustituciones: 1,
            estancamiento: 2,
            ventanas_utc: vec![],
            vence_en: None,
            max_invocaciones: None,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Variante {
    pub agente: String,
    pub manifiesto: Value,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TareaInput {
    pub id: String,
    pub criterio: String,
    #[serde(default)]
    pub depende_de: Vec<String>,
    pub variantes: Vec<Variante>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub revision_manual: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archivos_aceptacion: Vec<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NuevoObjetivo {
    pub solicitud_id: String,
    pub titulo: String,
    #[serde(default)]
    pub politica: Politica,
    pub tareas: Vec<TareaInput>,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum EstadoTarea {
    Pendiente,
    Preparando,
    Ejecutando,
    Verificada,
    EsperandoHumano,
    BloqueadaRecuperacion,
    Cancelada,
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
    pub mision_anterior: uuid::Uuid,
    pub diagnostico: Diagnostico,
}

impl Traspaso {
    pub fn instruccion(&self) -> String {
        let estrategia = match self.diagnostico {
            Diagnostico::Pruebas => "Identifica primero qué comportamiento espera la prueba que falla y comprueba una hipótesis antes de editar. Conserva los criterios de aceptación.",
            Diagnostico::Auditoria => "Contrasta primero la implementación con el contrato y revisa los casos límite. Comprueba una hipótesis distinta antes de proponer cambios.",
        };
        format!("

Intento {} del objetivo. Misión anterior: {}. {} El alcance, los permisos y las pruebas autorizadas siguen definidos por S0.", self.intento, self.mision_anterior, estrategia)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CandidatoReversion {
    pub commit: String,
    pub referencia: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UsoIntento {
    pub mision: String,
    pub agente: String,
    pub reservadas: u64,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub reservadas_por_proveedor: std::collections::BTreeMap<String, u64>,
    pub uso_observado: Option<UsoObservado>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UsoObservado {
    pub invocaciones_por_proveedor: std::collections::BTreeMap<String, u64>,
    pub duracion_ms: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) arranque_reserva: Option<String>,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Objetivo {
    pub firma_solicitud: String,
    pub id: String,
    pub titulo: String,
    pub politica: Politica,
    pub tareas: Vec<Tarea>,
    pub pausado: bool,
    pub cancelado: bool,
    pub creado_en: String,
    #[serde(default)]
    pub invocaciones_reservadas: u64,
    #[serde(default)]
    pub vencido: bool,
    #[serde(default)]
    pub revision_plan: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub observaciones_host: Vec<crate::objetivo_validacion::ObservacionHost>,
}
pub(crate) fn archivos_escritura(manifiesto: &Value) -> impl Iterator<Item = &str> {
    let autorizados = manifiesto
        .get("authorized_files")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();
    let asignaciones = manifiesto
        .get("assignments")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .flat_map(|a| {
            a.get("write_scope")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        });
    autorizados.chain(asignaciones).filter_map(Value::as_str)
}

impl NuevoObjetivo {
    pub fn validar(&self) -> Result<(), String> {
        let p = &self.politica;
        uuid::Uuid::parse_str(&self.solicitud_id).map_err(|_| {
            "solicitud_id debe ser un UUID para evitar creaciones duplicadas".to_string()
        })?;
        if self.titulo.trim().is_empty()
            || self.titulo.len() > 500
            || self.tareas.is_empty()
            || self.tareas.len() > 100
        {
            return Err("Objetivo: título y entre 1 y 100 tareas requeridos".into());
        }
        if !(1..=3).contains(&p.intentos_por_agente)
            || !(1..=30).contains(&p.intentos_totales)
            || p.sustituciones > 4
            || !(1..=3).contains(&p.estancamiento)
        {
            return Err(
                "Política inválida: máximo 3 intentos por agente, 30 totales y 4 sustituciones"
                    .into(),
            );
        }
        if p.ventanas_utc.len() > 14 || p.ventanas_utc.iter().any(|ventana| !ventana.validar()) {
            return Err("Ventanas UTC inválidas: use días ISO y minutos entre 0 y 1440".into());
        }
        if p.max_invocaciones.is_some_and(|max| max == 0) {
            return Err("El límite de invocaciones debe ser positivo".into());
        }
        let mut conocidos = BTreeSet::new();
        for t in &self.tareas {
            if t.id.is_empty()
                || t.id.len() > 80
                || !t
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"_-".contains(&c))
                || !conocidos.insert(t.id.clone())
                || t.criterio.trim().is_empty()
                || t.criterio.len() > 4000
            {
                return Err("ID de tarea duplicado/inválido o criterio vacío".into());
            }
            if t.variantes.is_empty() || t.variantes.len() > p.sustituciones + 1 {
                return Err("Variantes fuera del límite autorizado".into());
            }
            if t.archivos_aceptacion.len() > 100
                || t.archivos_aceptacion
                    .iter()
                    .any(|ruta| !crate::contracts::valid_mission_path(ruta))
            {
                return Err("Las rutas de aceptación deben ser archivos válidos de S0".into());
            }
            let mut agentes = BTreeSet::new();
            for v in &t.variantes {
                if !["codex", "antigravity"].contains(&v.agente.as_str())
                    || !agentes.insert(&v.agente)
                {
                    return Err("Cada variante requiere un implementador distinto soportado".into());
                }
                if archivos_escritura(&v.manifiesto).any(|ruta| {
                    t.archivos_aceptacion
                        .iter()
                        .any(|protegida| crate::contracts::overlaps(ruta, protegida))
                }) {
                    return Err(
                        "El alcance de escritura coincide con un archivo de aceptación protegido"
                            .into(),
                    );
                }
                // One mission = one attempt; prevent nested repair loops.
                if v.manifiesto
                    .pointer("/budget/max_repairs")
                    .and_then(Value::as_u64)
                    != Some(0)
                {
                    return Err("Cada manifiesto debe fijar budget.max_repairs: 0; el objetivo controla los reintentos".into());
                }
                if v.manifiesto.get("implementers") != Some(&serde_json::json!([v.agente])) {
                    return Err(
                        "implementers debe contener únicamente al agente de la variante".into(),
                    );
                }
            }
            // A replacement may change implementer, never objective/scope/tests.
            let normalize = |v: &Variante| {
                let mut m = v.manifiesto.clone();
                if let Some(o) = m.as_object_mut() {
                    o.remove("implementers");
                    if let Some(a) = o.get_mut("assignments").and_then(Value::as_array_mut) {
                        for task in a {
                            if let Some(t) = task.as_object_mut() {
                                t.insert("agent".into(), Value::String("IMPLEMENTADOR".into()));
                            }
                        }
                    }
                }
                m
            };
            if t.variantes
                .iter()
                .any(|v| normalize(v) != normalize(&t.variantes[0]))
            {
                return Err("Las variantes solo pueden diferir en implementers".into());
            }
        }
        // Require a topological input order: catches cycles and unknown dependencies.
        let mut vistos = BTreeSet::new();
        for t in &self.tareas {
            if t.depende_de.iter().any(|d| !vistos.contains(d)) {
                return Err(
                    "Ordene las tareas después de sus dependencias; no se permiten ciclos".into(),
                );
            }
            vistos.insert(t.id.clone());
        }
        Ok(())
    }
    pub fn construir(self) -> Objetivo {
        let firma_solicitud =
            crate::contracts::sha256_hex(serde_json::to_vec(&self).expect("serializable input"));
        Objetivo {
            firma_solicitud,
            id: self.solicitud_id,
            titulo: self.titulo,
            politica: self.politica,
            pausado: true,
            cancelado: false,
            creado_en: Utc::now().to_rfc3339(),
            invocaciones_reservadas: 0,
            vencido: false,
            revision_plan: 0,
            observaciones_host: vec![],
            tareas: self.tareas.into_iter().map(Tarea::nueva).collect(),
        }
    }
}
impl Tarea {
    pub(crate) fn nueva(entrada: TareaInput) -> Self {
        Self {
            entrada,
            estado: EstadoTarea::Pendiente,
            variante: 0,
            intentos: 0,
            intentos_agente: 0,
            repetidos: 0,
            firma_error: None,
            mision: None,
            historial_misiones: vec![],
            uso_intentos: vec![],
            base_integrada: None,
            division_aplicada: false,
            candidato_reversion: None,
            intento_aprobado: false,
            diagnostico: None,
            arranque_reserva: None,
            motivo: "Pendiente de autorización del operador".into(),
        }
    }
}
impl Objetivo {
    pub fn lista(&self, i: usize) -> bool {
        let t = &self.tareas[i];
        !self.pausado
            && !self.cancelado
            && t.estado == EstadoTarea::Pendiente
            && (!t.entrada.revision_manual || t.intento_aprobado)
            && t.entrada.depende_de.iter().all(|d| {
                self.tareas
                    .iter()
                    .any(|p| &p.entrada.id == d && p.estado == EstadoTarea::Verificada)
            })
    }
    pub fn vencio(&self, ahora: DateTime<Utc>) -> bool {
        self.politica.vence_en.is_some_and(|limite| ahora >= limite)
    }

    pub fn en_horario(&self, ahora: DateTime<Utc>) -> bool {
        !self.vencio(ahora)
            && (self.politica.ventanas_utc.is_empty()
                || self
                    .politica
                    .ventanas_utc
                    .iter()
                    .any(|ventana| ventana.abierta(ahora)))
    }

    pub fn costo_intento(&self, i: usize) -> u64 {
        let tarea = &self.tareas[i];
        tarea.entrada.variantes[tarea.variante]
            .manifiesto
            .pointer("/budget/max_provider_invocations")
            .and_then(Value::as_u64)
            .unwrap_or(3) // Supervisor, implementador y auditor. Sin reparaciones S0.
    }

    pub fn permite_intento(&self, i: usize) -> bool {
        self.politica.max_invocaciones.is_none_or(|max| {
            self.costo_intento(i) <= max.saturating_sub(self.invocaciones_reservadas)
        })
    }

    pub fn fallo(&mut self, i: usize, firma: String, seguridad: bool) {
        let t = &mut self.tareas[i];
        t.repetidos = if t.firma_error.as_ref() == Some(&firma) {
            t.repetidos + 1
        } else {
            1
        };
        t.firma_error = Some(firma.clone());
        t.motivo = firma;
        t.estado = EstadoTarea::EsperandoHumano;
        if seguridad
            || t.intentos >= self.politica.intentos_totales
            || t.repetidos >= self.politica.estancamiento
        {
            return;
        }
        if t.intentos_agente >= self.politica.intentos_por_agente {
            if t.variante + 1 >= t.entrada.variantes.len() {
                return;
            }
            if self.politica.modo != Modo::AutonomoControlado {
                return;
            }
            t.variante += 1;
            t.intentos_agente = 0;
        }
        if self.politica.modo == Modo::AutonomoControlado && !t.entrada.revision_manual {
            t.estado = EstadoTarea::Pendiente;
        }
    }
}
