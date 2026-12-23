use crate::{recomendacion_proyecto::CapaStack, vista_fases};
use fiber_rs::{
    contexto_proyecto::{ContextoProyecto, detectar_contexto},
    plan_stack::PlanProyecto,
    planificacion_fases::{CONTENIDO_DEL_PEDIDO, FasePrevista, REGLA_LOTES, REGLAS_DEL_PLAN},
    requisitos_plan::{self as control, Esqueleto, Fragmentacion, Requisito, TipoRequisito},
    safe_git::head_sha,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::{Path, PathBuf};
use tauri::ipc::Channel;

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "etapa", rename_all = "snake_case")]
pub(crate) enum Avance {
    Esqueleto,
    Detalle { numero: usize, total: usize },
    Control,
}

#[derive(Serialize)]
pub(crate) struct RevisionRequisitos {
    #[serde(flatten)]
    partes: Fragmentacion,
    #[serde(flatten)]
    respuesta: control::RequisitosExtraidos,
}

#[derive(Deserialize)]
pub(crate) struct RevisionParaCrear {
    requisitos: Vec<Requisito>,
    retirados: Vec<String>,
}

pub(crate) fn validar_revision_para_crear(
    fases: &mut [FasePrevista],
    guardados: Option<&[Requisito]>,
    revision: Option<&RevisionParaCrear>,
) -> Result<(), String> {
    let Some(guardados) = guardados else {
        return Ok(());
    };
    let retirados = if let Some(revision) = revision {
        if revision.requisitos != guardados {
            return Err(
                "La lista de requisitos guardada cambió. Volvé a planificar con tu lista.".into(),
            );
        }
        for id in &revision.retirados {
            if !guardados.iter().any(|r| &r.id == id) {
                return Err(format!("El requisito retirado {id} no existe."));
            }
        }
        revision.retirados.as_slice()
    } else {
        &[]
    };
    let vigentes: Vec<_> = guardados
        .iter()
        .filter(|r| !retirados.contains(&r.id))
        .cloned()
        .collect();
    for f in &mut *fases {
        f.requisitos.retain(|id| !retirados.contains(id));
    }
    control::validar_asignacion(fases.iter().map(|f| f.requisitos.as_slice()), &vigentes)
}

trait Consultas {
    fn consultar<T>(
        &mut self,
        texto: &str,
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<T, String>;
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
        validar: impl Fn(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        vista_fases::consultar_planificador(
            self.data,
            self.repo,
            self.agente,
            self.cuenta,
            self.modelo,
            self.proyecto,
            texto,
            vista_fases::ModoConsulta::Partes,
            validar,
        )
    }
}

#[tauri::command]
pub(crate) async fn extraer_requisitos_plan(
    app: tauri::AppHandle,
    prompt: String,
    repo: String,
    agente: String,
    cuenta: Option<String>,
    confirmado: Option<bool>,
    modelo_plan: Option<String>,
    proyecto_plan: Option<String>,
) -> Result<RevisionRequisitos, String> {
    crate::coordinador::validar_confirmacion(cuenta.as_deref(), confirmado)?;
    let data = vista_fases::directorio_datos(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let repo = PathBuf::from(repo);
        let cuenta = cuenta
            .as_deref()
            .ok_or("Elegí una cuenta para planificar.")?;
        vista_fases::validar_cuenta_planificador(&data, &agente, cuenta)?;
        vista_fases::validar_prompt(&prompt)?;
        if prompt.len() <= control::UMBRAL_PLAN_POR_PARTES {
            return Err("Este pedido se puede planificar en una consulta.".into());
        }
        head_sha(&repo).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
        extraer(
            &mut Planificador {
                data: &data,
                repo: &repo,
                agente: &agente,
                cuenta,
                modelo: modelo_plan.as_deref(),
                proyecto: proyecto_plan.as_deref(),
            },
            control::fragmentar(&prompt),
        )
    })
    .await
    .map_err(|e| format!("Fallo interno al extraer requisitos: {e}"))?
}

fn extraer(
    agente: &mut impl Consultas,
    partes: Fragmentacion,
) -> Result<RevisionRequisitos, String> {
    let instrucciones = format!(
        "Extraé todos los requisitos atómicos de los fragmentos numerados del pedido. Conservá cantidades, entregables y condiciones. Cada requisito lleva id (R1, R2…), texto, tipo y fragmentos (lista no vacía de IDs). Tipos: funcion para entregables, restriccion para condiciones que rigen el plan, proceso para cómo se ejecuta el trabajo, exclusion para lo que queda fuera. Si un fragmento da solo contexto, registralo en contexto con id y motivo. Cada fragmento debe aparecer en algún requisito o en contexto, sin estar en ambos. Usá los títulos como contexto. Cada fragmento referencia sus títulos por índice desde 0. Devolvé solo JSON con requisitos y contexto. No ejecutes herramientas ni escribas en el repositorio.\nFragmentos y títulos: {}",
        json!(partes),
    );
    let respuesta = agente
        .consultar(&instrucciones, |texto| {
            control::leer_requisitos(texto, &partes.fragmentos)
        })
        .map_err(|e| format!("Al extraer requisitos: {e}"))?;
    Ok(RevisionRequisitos { partes, respuesta })
}

pub(crate) fn planificar(
    mut agente: Planificador<'_>,
    prompt: &str,
    stack: &[CapaStack],
    requisitos: &[Requisito],
    avance: Option<Channel<Avance>>,
) -> Result<Vec<FasePrevista>, String> {
    vista_fases::validar_cuenta_planificador(agente.data, agente.agente, agente.cuenta)?;
    let partes = control::fragmentar(prompt);
    control::validar_lista(requisitos, &partes.fragmentos)?;
    let repo = agente
        .repo
        .to_str()
        .ok_or("Ruta del repositorio inválida.")?;
    let head =
        head_sha(agente.repo).map_err(|e| format!("Repositorio inválido o sin commits: {e}"))?;
    let clave = vista_fases::clave_cache_con_stack(prompt, repo, &head, stack);
    if let Some(fases) = vista_fases::leer_cache_revisado(agente.data, &clave, requisitos)? {
        return Ok(fases);
    }
    vista_fases::exigir_runner(prompt, stack, agente.repo)?;
    let contexto = detectar_contexto(agente.repo)?;
    let (data, ruta) = (agente.data, agente.repo);
    let plan = armar(
        &mut agente,
        requisitos,
        &partes,
        stack,
        &contexto,
        ruta,
        |etapa| {
            if let Some(canal) = &avance {
                let _ = canal.send(etapa);
            }
        },
    )?;
    vista_fases::guardar_plan_instalado(data, prompt, repo, &head, stack, &plan, Some(requisitos))
}

fn armar(
    agente: &mut impl Consultas,
    requisitos: &[Requisito],
    partes: &Fragmentacion,
    stack: &[CapaStack],
    contexto: &ContextoProyecto,
    repo: &Path,
    avance: impl Fn(Avance),
) -> Result<PlanProyecto, String> {
    let stack =
        crate::recomendacion_proyecto::formatear_restriccion_stack(stack).unwrap_or_default();
    let inventario: Vec<_> = contexto
        .archivos_codigo
        .iter()
        .chain(&contexto.archivos_pruebas)
        .filter(|p| fiber_rs::scope_audit::patron_valido(p))
        .take(80)
        .collect();
    let comando = contexto
        .comando_pruebas
        .as_deref()
        .unwrap_or("sin detectar");
    let reglas = format!(
        "{REGLAS_DEL_PLAN} {REGLA_LOTES} {CONTENIDO_DEL_PEDIDO}\n{stack}\nInventario disponible: {}\nComando detectado: {comando}",
        json!(inventario)
    );
    avance(Avance::Esqueleto);
    let esquema = agente
        .consultar(&instrucciones_esqueleto(requisitos, &reglas), |texto| {
            control::leer_esqueleto(texto, requisitos)
        })
        .map_err(|e| format!("Al armar el esqueleto: {e}"))?;
    let mut dependencias = esquema.dependencias.clone();
    let mut detalles: Vec<control::DetalleFase> = Vec::new();
    for (i, fase) in esquema.esquema.iter().enumerate() {
        avance(Avance::Detalle {
            numero: i + 1,
            total: esquema.esquema.len(),
        });
        let instrucciones = instrucciones_detalle(
            i,
            &esquema,
            &detalles,
            requisitos,
            partes,
            &reglas,
            &dependencias,
        );
        let (detalle, unidas) = agente
            .consultar(&instrucciones, |texto| {
                let detalle = control::leer_detalle(texto, fase, requisitos)?;
                let mut unidas = dependencias.clone();
                control::unir_dependencias(&mut unidas, &detalle.dependencias_nuevas)?;
                Ok((detalle, unidas))
            })
            .map_err(|e| format!("Al detallar la fase {} («{}»): {e}", i + 1, fase.titulo))?;
        detalles.push(detalle);
        dependencias = unidas;
    }
    avance(Avance::Control);
    let validar = || {
        let plan = control::unir(esquema, detalles, requisitos)?;
        let texto = serde_json::to_string(&plan).map_err(|e| e.to_string())?;
        let plan =
            vista_fases::leer_plan_reparado(&texto, repo, contexto.comando_pruebas.as_deref())?;
        control::validar_asignacion(
            plan.fases.iter().map(|f| f.requisitos.as_slice()),
            requisitos,
        )?;
        Ok::<_, String>(plan)
    };
    validar().map_err(|e| format!("En el control final del plan: {e}"))
}

fn instrucciones_esqueleto(requisitos: &[Requisito], reglas: &str) -> String {
    // Se reutiliza la política de paquetes sin pedir un plan con la clave `fases`.
    let dependencias = fiber_rs::plan_stack::FORMATO
        .split_once("dependencias es")
        .unwrap()
        .1;
    format!(
        "Armá el esqueleto en orden de ejecución. Devuelve solo un objeto JSON con esquema y dependencias. \
Cada entrada de esquema lleva id (texto), titulo, area (backend/frontend/integracion/pruebas/docs/datos/otro), objetivo, depende_de (IDs anteriores o []), requisitos (IDs asignados), lote_datos cuando corresponda y motivo_fase_unica si hay una sola. \
Armá 2 a 6 fases contando una por serie; una sola requiere justificar el cambio mínimo. Asigná cada funcion y restriccion al menos una vez. Respetá los requisitos de proceso y nunca asignes una exclusion. No escribas pasos, criterios ni pruebas todavía. dependencias es{dependencias}\n{reglas}\nNo ejecutes herramientas ni escribas en el repositorio.\nRequisitos revisados: {}",
        json!(requisitos)
    )
}

fn instrucciones_detalle(
    indice: usize,
    esqueleto: &Esqueleto,
    detalles: &[control::DetalleFase],
    requisitos: &[Requisito],
    partes: &Fragmentacion,
    reglas: &str,
    dependencias: &[fiber_rs::dependencias_stack::Dependencia],
) -> String {
    let fase = &esqueleto.esquema[indice];
    let relevantes: Vec<_> = requisitos
        .iter()
        .filter(|r| r.tipo != TipoRequisito::Funcion || fase.requisitos.contains(&r.id))
        .collect();
    let ids: std::collections::HashSet<_> = relevantes
        .iter()
        .filter(|r| fase.requisitos.contains(&r.id))
        .flat_map(|r| &r.fragmentos)
        .collect();
    let esquema_visible: Vec<_> = esqueleto
        .esquema
        .iter()
        .enumerate()
        .map(|(i, cabecera)| {
            let mut cabecera = json!(cabecera);
            if i != indice {
                cabecera
                    .as_object_mut()
                    .expect("cabecera como objeto")
                    .remove("requisitos");
            }
            cabecera
        })
        .collect();
    let origen: Vec<_> = partes
        .fragmentos
        .iter()
        .filter(|f| ids.contains(&f.id))
        .collect();
    let titulos: std::collections::BTreeMap<_, _> = origen
        .iter()
        .flat_map(|f| &f.titulos)
        .map(|&i| (i, &partes.titulos[i]))
        .collect();
    let archivos_previos: Vec<_> = detalles
        .iter()
        .map(|d| json!({ "id": d.fase.id, "archivos": d.fase.archivos }))
        .collect();
    let entrega = fiber_rs::guia_web::ENTREGA_LOCAL;
    let diseno = fiber_rs::guia_web::DISENO;
    format!(
        "Detallá solo la fase {}. Devolvé un objeto JSON con fase, cobertura y, si hace falta, dependencias_nuevas. \
Copia sin cambios los campos de la fase en el esqueleto y agrega detalle breve, pasos, criterios, pruebas, archivos (rutas exactas), comando_pruebas según las reglas, ruta_captura para la interfaz y endpoints locales de lectura con valores de ejemplo para la API. \
Cada fase de código incluye sus propias pruebas y un comando que funciona desde la raíz sin descargas ni servicios externos. Quimera instala los paquetes y escribe los manifiestos antes de ejecutar las fases. No planifiques editar los manifiestos ni los lockfiles. Los paquetes nuevos son de registro y llevan nombre, version, desarrollo y ecosistema (npm o cargo). \
Cobertura es una lista de objetos con requisito (ID) y criterio (posición empezando en 1 dentro de fase.criterios). Incluí una entrada por cada funcion y restriccion asignada a esta fase. Aplicá todas las restricciones y reglas de proceso, incluso si se comprueban en otra fase. Respetá las exclusiones. No ejecutes herramientas ni escribas en el repositorio.\n{reglas}\n{entrega}\n{diseno}\nEsqueleto: {}\nDependencias ya previstas: {}\nArchivos asignados antes: {}\nRequisitos de la fase y reglas generales: {}
Fragmentos de origen de los requisitos asignados, con índices de títulos y sus títulos: {}",
        json!(fase.id),
        json!(esquema_visible),
        json!(dependencias),
        json!(archivos_previos),
        json!(relevantes),
        json!({ "fragmentos": origen, "titulos": titulos })
    )
}

#[cfg(test)]
#[path = "plan_por_partes_tests.rs"]
mod tests;
