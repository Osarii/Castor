//! Plan de un pedido largo en una consulta, con control en Rust de que no se olvide ningún punto.
use crate::{
    recomendacion_proyecto::{
        CapaStack, DatoFaltante, PEDIR_DATOS_FALTANTES, TIPOS_PROYECTO, validar_revision_pedido,
    },
    vista_fases::{self, ModoConsulta, Respuesta},
};
use fiber_rs::{
    contexto_proyecto::{ContextoProyecto, detectar_contexto},
    dependencias_stack,
    plan_stack::{self, PlanProyecto},
    planificacion_fases::{FasePrevista, validar_fases},
    requisitos_plan::{self as control, Fragmentacion, Fuera, RevisionPuntos},
    safe_git::head_sha,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use tauri::ipc::Channel;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "etapa", rename_all = "snake_case")]
pub(crate) enum Avance {
    Plan,
    Faltantes { cantidad: usize },
    Guardando,
}

/// Lo que la revisión inicial averigua en un pedido corto; acá llega con el plan.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct DatosPedido {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tipo_proyecto: Option<String>,
    #[serde(default)]
    palabras_skills: Vec<String>,
    #[serde(default)]
    datos_faltantes: Vec<DatoFaltante>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub(crate) struct CoberturaPlan {
    fuera: Vec<Fuera>,
    /// Por qué no se pudo completar la segunda consulta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    aviso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    datos: Option<DatosPedido>,
}

#[derive(Debug, Serialize)]
pub(crate) struct CoberturaRevisable {
    puntos: Vec<control::Fragmento>,
    titulos: Vec<String>,
    #[serde(flatten)]
    resultado: CoberturaPlan,
}

#[derive(Debug, Serialize)]
pub(crate) struct PlanRevisable {
    pub fases: Vec<FasePrevista>,
    /// Solo en pedidos largos.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cobertura: Option<CoberturaRevisable>,
}

fn revisable(
    fases: Vec<FasePrevista>,
    resultado: CoberturaPlan,
    partes: Fragmentacion,
) -> PlanRevisable {
    PlanRevisable {
        fases,
        cobertura: Some(CoberturaRevisable {
            puntos: partes.puntos().cloned().collect(),
            titulos: partes.titulos,
            resultado,
        }),
    }
}

/// Las citas solo sirven para revisar el plan: se quitan para no gastar contexto en cada fase.
pub(crate) fn validar_revision_para_crear(
    prompt: &str,
    fases: &mut [FasePrevista],
    cobertura: Option<&CoberturaPlan>,
    revision: Option<RevisionPuntos>,
) -> Result<(), String> {
    if let Some(cobertura) = cobertura {
        let revision = revision.unwrap_or_else(|| RevisionPuntos {
            fuera: cobertura.fuera.iter().map(|f| f.id.clone()).collect(),
            retirados: vec![],
        });
        control::validar_creacion(&control::fragmentar(prompt), fases, &cobertura.fuera, &revision)?;
    }
    for fase in fases {
        fase.cubre.clear();
    }
    Ok(())
}

trait Consultas {
    fn consultar<T>(
        &mut self,
        texto: &str,
        modo: ModoConsulta,
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<Respuesta<T>, String>;
}

pub(crate) struct Planificador<'a> {
    pub data: &'a Path,
    pub repo: &'a Path,
    pub agente: &'a str,
    pub cuenta: &'a str,
    pub modelo: Option<&'a str>,
    pub proyecto: Option<&'a str>,
}

impl Consultas for Planificador<'_> {
    fn consultar<T>(
        &mut self,
        texto: &str,
        modo: ModoConsulta,
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<Respuesta<T>, String> {
        vista_fases::consultar_guardando(
            self.data,
            self.repo,
            self.agente,
            self.cuenta,
            self.modelo,
            self.proyecto,
            texto,
            modo,
            validar,
        )
    }
}

pub(crate) fn planificar(
    agente: Planificador<'_>,
    prompt: &str,
    stack: &[CapaStack],
    pedir_datos: bool,
    avance: Option<Channel<Avance>>,
) -> Result<PlanRevisable, String> {
    vista_fases::validar_cuenta_planificador(agente.data, agente.agente, agente.cuenta)?;
    let (data, repo) = (agente.data, agente.repo);
    let existente = agente.proyecto.is_some_and(|id| !id.trim().is_empty());
    let datos = pedir_datos.then_some(existente);
    planificar_con(agente, data, repo, prompt, stack, datos, |etapa| {
        if let Some(canal) = &avance {
            let _ = canal.send(etapa);
        }
    })
}

/// `datos`: si se piden los datos del proyecto y, en ese caso, si el proyecto ya existía.
fn planificar_con(
    mut agente: impl Consultas,
    data: &Path,
    ruta: &Path,
    prompt: &str,
    stack: &[CapaStack],
    datos: Option<bool>,
    avance: impl Fn(Avance),
) -> Result<PlanRevisable, String> {
    let partes = control::fragmentar(prompt);
    let repo = ruta.to_str().ok_or("Ruta del repositorio inválida.")?;
    let head = head_sha(ruta).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    let clave = vista_fases::clave_cache_con_stack(prompt, repo, &head, stack);
    if let Some((plan, cobertura)) = vista_fases::leer_cache_revisado(data, &clave)? {
        return Ok(revisable(plan.fases, cobertura, partes));
    }
    let (plan, cobertura) = match vista_fases::leer_sin_instalar(data, &clave)? {
        Some(guardado) => guardado,
        None => {
            vista_fases::exigir_runner(prompt, stack, ruta)?;
            let contexto = detectar_contexto(ruta)?;
            armar(&mut agente, prompt, &partes, stack, &contexto, ruta, datos, &avance)?
        }
    };
    avance(Avance::Guardando);
    let fases = vista_fases::guardar_plan_instalado(
        data,
        prompt,
        repo,
        &head,
        stack,
        &plan,
        Some(&cobertura),
    )?;
    Ok(revisable(fases, cobertura, partes))
}

#[allow(clippy::too_many_arguments)]
fn armar(
    agente: &mut impl Consultas,
    prompt: &str,
    partes: &Fragmentacion,
    stack: &[CapaStack],
    contexto: &ContextoProyecto,
    repo: &Path,
    datos: Option<bool>,
    avance: &impl Fn(Avance),
) -> Result<(PlanProyecto, CoberturaPlan), String> {
    let comando = contexto.comando_pruebas.as_deref();
    avance(Avance::Plan);
    let instrucciones = instrucciones_plan(partes, stack, contexto, datos.is_some())?;
    let respuesta = agente.consultar(&instrucciones, ModoConsulta::Cobertura, |texto| {
        let mut plan = vista_fases::leer_plan_reparado(texto, repo, comando)?;
        let valor = plan_stack::leer_json(texto)?;
        let fuera = control::aplicar_cobertura(&valor, &mut plan.fases, partes)?;
        Ok((plan, fuera, valor))
    })?;
    let (mut plan, mut fuera, valor) = respuesta.valor;
    let datos = datos.and_then(|existente| datos_del_pedido(valor, prompt, existente));
    let mut aviso = None;
    let faltan = control::sin_cubrir(partes, &plan.fases, &control::ids_fuera(&fuera));
    if !faltan.is_empty() && !respuesta.corregida {
        avance(Avance::Faltantes {
            cantidad: faltan.len(),
        });
        let instrucciones = control::instrucciones_agregados(partes, &faltan, &plan.fases);
        match agente.consultar(&instrucciones, ModoConsulta::Agregados, plan_stack::leer_json) {
            Ok(agregados) => {
                let anterior = plan.clone();
                control::unir_agregados(
                    &agregados.valor,
                    &mut plan.fases,
                    &mut fuera,
                    partes,
                    |fases| validar_union(fases, &anterior, repo, comando),
                );
            }
            // El plan ya es válido: la persona resuelve los puntos sin gastar otra consulta.
            Err(e) => aviso = Some(format!("La segunda consulta no sirvió: {e}")),
        }
    }
    Ok((plan, CoberturaPlan { fuera, aviso, datos }))
}

/// Las mismas reglas del plan, sin corregirlo: lo que ya estaba no cambia.
fn validar_union(
    fases: &[FasePrevista],
    anterior: &PlanProyecto,
    repo: &Path,
    comando: Option<&str>,
) -> Result<(), String> {
    let nuevos = fases
        .iter()
        .zip(&anterior.fases)
        .flat_map(|(f, antes)| f.archivos.iter().filter(|a| !antes.archivos.contains(a)));
    if !dependencias_stack::instalacion_en_fase() && nuevos.into_iter().any(|a| dependencias_stack::es_dependencia(a)) {
        return Err("Los manifiestos los escribe Quimera.".into());
    }
    let json = serde_json::to_string(fases).map_err(|e| e.to_string())?;
    let plan = PlanProyecto {
        fases: validar_fases(&json)?,
        dependencias: anterior.dependencias.clone(),
    };
    let perdido = plan.fases.iter().zip(fases).flat_map(|(a, b)| b.archivos.iter().filter(|r| !a.archivos.contains(r))).next();
    if let Some(ruta) = perdido {
        return Err(format!("La ruta {ruta} no es exacta o ya está incluida."));
    }
    plan_stack::validar_con_contexto(&plan, repo, comando)
}

/// Los datos opcionales nunca invalidan el plan.
fn datos_del_pedido(mut valor: Value, prompt: &str, existente: bool) -> Option<DatosPedido> {
    valor["prompt"] = prompt.into();
    let revision = validar_revision_pedido(&valor.to_string(), prompt, existente).ok()?;
    Some(DatosPedido {
        tipo_proyecto: revision.tipo_proyecto,
        palabras_skills: revision.palabras_skills,
        datos_faltantes: revision.datos_faltantes,
    })
}

fn instrucciones_plan(
    partes: &Fragmentacion,
    stack: &[CapaStack],
    contexto: &ContextoProyecto,
    pedir_datos: bool,
) -> Result<String, String> {
    let plan = vista_fases::instrucciones_plan_con_contexto(&partes.numerado(), stack, contexto)?;
    let mut texto = format!("{plan}\n{}", control::FORMATO_COBERTURA);
    if pedir_datos {
        texto.push_str(&format!(
            "\nAgrega también tipo_proyecto ({}) y palabras_skills (3 a 8 palabras clave cortas en español e inglés). {PEDIR_DATOS_FALTANTES} Agrega fase a cada dato, con el id de la fase que lo usa: el plan no espera la respuesta, Quimera la suma como criterio de esa fase.",
            TIPOS_PROYECTO.join(", ")
        ));
        if stack.is_empty() {
            texto.push_str(" Como no hay un stack elegido, usa el que indique la solicitud o el del repositorio. Si no hay ninguno, usa React + Vite + TypeScript para interfaces con interacción o animaciones y HTML/CSS sin framework para páginas estáticas.");
        }
    }
    Ok(texto)
}

#[cfg(test)]
#[path = "plan_por_partes_tests.rs"]
mod tests;
