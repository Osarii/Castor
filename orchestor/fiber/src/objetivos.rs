//! Durable objective contracts. Policies are operator input, never model output.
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
}
impl Default for Politica {
    fn default() -> Self {
        Self {
            modo: Modo::Supervisado,
            intentos_por_agente: 3,
            intentos_totales: 6,
            sustituciones: 1,
            estancamiento: 2,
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
    pub motivo: String,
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
            let mut agentes = BTreeSet::new();
            for v in &t.variantes {
                if !["codex", "antigravity"].contains(&v.agente.as_str())
                    || !agentes.insert(&v.agente)
                {
                    return Err("Cada variante requiere un implementador distinto soportado".into());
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
            creado_en: chrono::Utc::now().to_rfc3339(),
            tareas: self
                .tareas
                .into_iter()
                .map(|entrada| Tarea {
                    entrada,
                    estado: EstadoTarea::Pendiente,
                    variante: 0,
                    intentos: 0,
                    intentos_agente: 0,
                    repetidos: 0,
                    firma_error: None,
                    mision: None,
                    historial_misiones: vec![],
                    motivo: "Pendiente de autorización del operador".into(),
                })
                .collect(),
        }
    }
}
impl Objetivo {
    pub fn lista(&self, i: usize) -> bool {
        let t = &self.tareas[i];
        !self.pausado
            && !self.cancelado
            && t.estado == EstadoTarea::Pendiente
            && t.entrada.depende_de.iter().all(|d| {
                self.tareas
                    .iter()
                    .any(|p| &p.entrada.id == d && p.estado == EstadoTarea::Verificada)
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
        if self.politica.modo == Modo::AutonomoControlado {
            t.estado = EstadoTarea::Pendiente;
        }
    }
}
