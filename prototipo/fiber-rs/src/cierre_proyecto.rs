//! Cierre persistente de un objetivo integrado, fuera de su repositorio.
mod contexto;
mod auditoria;
mod real;
mod reparacion;
pub use reparacion::agregar_reparacion;
pub mod recorrido;

use crate::{
    cuota_espera::{INTERVALO_REINTENTO_SECS, ahora_secs, extraer_info_error},
    evidence::ReciboInvocacion,
    objetivos::{EsperaCuota, EstadoTarea, Objetivo},
    objetivos_store::JsonObjetivosStore,
};
use recorrido::{Paso, ResultadoPaso};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, atomic::AtomicBool},
};
use uuid::Uuid;

pub use contexto::{ProyectoCierre, copia};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoCierre {
    #[default]
    Pendiente,
    Resumen,
    EsperaCuota,
    Recorrido,
    Terminado,
    Fallido,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct CierreProyecto {
    pub estado: EstadoCierre,
    pub espera: Option<EsperaCuota>,
    pub error: Option<String>,
    pub resumen: Option<String>,
    pub pasos: Vec<ResultadoPaso>,
    pub web: bool,
    pub paso: usize,
    pub total: usize,
    pub commit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminado_en: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auditoria_final: Option<auditoria::Resultado>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prueba_real: Option<real::Resultado>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_recorrido: Option<String>,
    #[serde(default, skip_serializing_if = "es_falso")]
    pub humo_superado: bool,
    repo: Option<PathBuf>,
    guion: Vec<Paso>,
    recibos: Vec<ReciboInvocacion>,
    uso_interrumpido: u64,
    mision: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    auditoria_en_curso: Option<(String,u64)>,
}

fn es_falso(valor: &bool) -> bool { !valor }

pub fn corresponde(o: &Objetivo) -> bool {
    !o.cancelado
        && !o.tareas.is_empty()
        && o.tareas.iter().all(|t| {
            t.entrada.es_fase_prevista()
                && t.estado == EstadoTarea::Verificada
                && t.rama_fase.is_none()
                && t.integrada_en
                    .as_deref()
                    .is_some_and(crate::safe_git::es_sha_git)
        })
}

fn ruta(data: &Path, id: &str) -> Result<PathBuf, String> {
    let id = Uuid::parse_str(id).map_err(|_| "Identificador de objetivo inválido.")?;
    Ok(data
        .join("objetivos-resultados")
        .join(format!("{id}-cierre.json")))
}

pub fn leer(data: &Path, id: &str) -> Result<Option<CierreProyecto>, String> {
    match fs::File::open(ruta(data, id)?) {
        Ok(file) => serde_json::from_reader(std::io::BufReader::new(file))
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

impl CierreProyecto {
    pub fn exportar(&self, ruta: &Path) -> Result<(), String> {
        let resumen = self
            .resumen
            .as_deref()
            .ok_or("El resumen no está disponible.")?;
        let padre = ruta
            .parent()
            .ok_or("El destino no tiene una carpeta válida.")?
            .canonicalize()
            .map_err(|e| e.to_string())?;
        if self.repo.as_ref().is_some_and(|repo| {
            padre.starts_with(repo)
                || ruta
                    .canonicalize()
                    .is_ok_and(|archivo| archivo.starts_with(repo))
        }) {
            return Err(
                "Elige una ubicación fuera del repositorio para exportar el resumen.".into(),
            );
        }
        JsonObjetivosStore::escribir_atomico(ruta, resumen.as_bytes())
    }

    fn guardar(&self, data: &Path, id: &str) -> Result<(), String> {
        let mut valor = serde_json::to_value(self).map_err(|e| e.to_string())?;
        let repo = valor["repo"].take();
        crate::secretos::redactar_json(&mut valor);
        valor["repo"] = repo;
        JsonObjetivosStore::escribir_atomico(
            &ruta(data, id)?,
            &serde_json::to_vec(&valor).map_err(|e| e.to_string())?,
        )
    }

    fn listo(&self, ahora: u64) -> bool {
        match self.estado {
            EstadoCierre::Pendiente | EstadoCierre::Resumen | EstadoCierre::Recorrido => true,
            EstadoCierre::EsperaCuota => {
                self.espera.as_ref().is_some_and(|e| e.hasta_unix <= ahora)
            }
            EstadoCierre::Terminado | EstadoCierre::Fallido => false,
        }
    }

    fn fallo(&mut self, error: String, ahora: u64) {
        let cuota = extraer_info_error(&error).or_else(|| {
            let detalle = error.strip_prefix("CEREBRO_CUPOS_ESPERA:")?;
            let reinicio = detalle
                .split("reinicio en Unix ")
                .nth(1)
                .and_then(|s| {
                    s.split_whitespace()
                        .next()?
                        .trim_end_matches(';')
                        .parse()
                        .ok()
                })
                .or_else(|| {
                    detalle
                        .contains("00:00 UTC")
                        .then(|| (ahora / 86400 + 1) * 86400)
                });
            Some(("claude".into(), reinicio))
        });
        if let Some((agente, reinicio)) = cuota {
            let reinicio = reinicio.filter(|&ts| ts > ahora);
            self.espera = Some(EsperaCuota {
                agente,
                hasta_unix: reinicio.unwrap_or(ahora + INTERVALO_REINTENTO_SECS),
                hora_conocida: reinicio.is_some(),
            });
            self.estado = EstadoCierre::EsperaCuota;
        } else {
            self.estado = EstadoCierre::Fallido;
            self.error = Some(error);
        }
    }

    pub fn invocaciones(&self) -> u64 {
        self.recibos.len() as u64 + self.uso_interrumpido
    }
}

fn cambio_integrado(c: &CierreProyecto, o: &Objetivo) -> bool {
    o.tareas.last().filter(|t| reparacion::es_reparacion(&t.entrada.id))
        .and_then(|t| t.integrada_en.as_deref())
        .is_some_and(|sha| c.commit.as_deref().is_some_and(|anterior| anterior != sha))
}

pub fn pendiente(data: &Path, o: &Objetivo) -> bool {
    corresponde(o) && leer(data, &o.id).is_ok_and(|c| c.is_none_or(|c| {
        c.listo(ahora_secs()) || cambio_integrado(&c, o)
            || (c.error_recorrido.as_ref().is_some_and(|e| reparacion::admite(o, e)))
    }))
}

pub fn rehacer(data: &Path, o: &Objetivo) -> Result<(), String> {
    if !corresponde(o) {
        return Err("El proyecto todavía tiene fases sin integrar.".into());
    }
    let mut cierre = leer(data, &o.id)?.ok_or("No se encontró un cierre para volver a verificar.")?;
    if cierre.estado == EstadoCierre::Terminado && cierre.web && !cierre.humo_superado {
        // El guion anterior solo era informativo. Se conserva el consumo contabilizado.
        cierre = CierreProyecto {
            auditoria_final: cierre.auditoria_final,
            recibos: cierre.recibos,
            uso_interrumpido: cierre.uso_interrumpido,
            ..Default::default()
        };
    } else if cierre.estado != EstadoCierre::Fallido {
        return Err("El cierre no está disponible para volver a verificar.".into());
    }
    cierre.estado = EstadoCierre::Pendiente;
    cierre.error = None;
    cierre.error_recorrido = None;
    if cierre.prueba_real.take().is_some() || cierre.auditoria_final.is_some() {
        cierre.resumen = None;
    }
    cierre.guardar(data, &o.id)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Borrador {
    construido: Vec<String>,
    ejecucion: String,
    fases: Vec<String>,
    pruebas: String,
    pendientes: String,
    pasos: Vec<Paso>,
}

fn validar(texto: &str, total: usize, web: bool) -> Result<Borrador, String> {
    if texto.len() > 30_000 {
        return Err("La respuesta del cierre supera 30 KB.".into());
    }
    let b: Borrador = crate::proveedor_real::evento_terminal::extraer_json(texto)
        .map_err(|e| format!("El cierre no devolvió un guion válido: {e}"))?;
    if !(2..=4).contains(&b.construido.len())
        || b.fases.len() != total
        || b.construido
            .iter()
            .chain(&b.fases)
            .chain([&b.ejecucion, &b.pruebas, &b.pendientes])
            .any(|s| s.trim().is_empty())
        || (web && (!(4..=10).contains(&b.pasos.len()) || b.pasos.iter().any(|p| !p.valido_web())))
        || (!web && !b.pasos.is_empty())
    {
        return Err(
            "El resumen o el guion del cierre está incompleto o contiene acciones inválidas."
                .into(),
        );
    }
    Ok(b)
}

fn markdown(o: &Objetivo, b: &Borrador) -> String {
    let fases = o
        .tareas
        .iter()
        .zip(&b.fases)
        .map(|(t, texto)| {
            format!(
                "- {} · `{}`",
                texto.split_whitespace().collect::<Vec<_>>().join(" "),
                t.integrada_en.as_deref().unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "# {}\n\n## Qué se construyó\n\n{}\n\n## Cómo correrlo\n\n{}\n\n## Fases\n\n{}\n\n## Pruebas\n\n{}\n\n## Pendientes y riesgos conocidos\n\n{}",
        o.titulo,
        b.construido.join("\n\n"),
        b.ejecucion,
        fases,
        b.pruebas,
        b.pendientes
    )
}

/// Genera el cierre informativo del encargo 29 para consumidores del contrato anterior.
pub fn ejecutar(
    data: &Path,
    o: &Objetivo,
    run: &str,
    cancelar: &Arc<AtomicBool>,
    tomar_recorrido: impl FnOnce(
        &ProyectoCierre,
        &[Paso],
        &mut dyn FnMut(usize) -> Result<(), String>,
    ) -> Result<Vec<ResultadoPaso>, String>,
) -> Result<(), String> {
    ejecutar_con_compuerta(
        data,
        o,
        run,
        false,
        cancelar,
        real::lanzar,
        &mut |p, r| auditoria::invocar(data, o, run, p, cancelar, r),
        |proyecto, prompt| redactar(data, o, run, proyecto, cancelar, prompt),
        tomar_recorrido,
    )
}

/// El trabajador de escritorio mantiene la reserva de misión mientras ejecuta este método.
pub fn ejecutar_verificado(
    data: &Path,
    o: &Objetivo,
    run: &str,
    cancelar: &Arc<AtomicBool>,
    tomar_recorrido: impl FnOnce(
        &ProyectoCierre,
        &[Paso],
        &mut dyn FnMut(usize) -> Result<(), String>,
    ) -> Result<Vec<ResultadoPaso>, String>,
) -> Result<(), String> {
    ejecutar_con_compuerta(
        data,
        o,
        run,
        true,
        cancelar,
        real::lanzar,
        &mut |p, r| auditoria::invocar(data, o, run, p, cancelar, r),
        |proyecto, prompt| redactar(data, o, run, proyecto, cancelar, prompt),
        tomar_recorrido,
    )
}

#[cfg(test)]
fn ejecutar_con(
    data: &Path,
    o: &Objetivo,
    run: &str,
    redactar: impl FnOnce(&ProyectoCierre, &str) -> (Result<String, String>, Vec<ReciboInvocacion>),
    tomar_recorrido: impl FnOnce(
        &ProyectoCierre,
        &[Paso],
        &mut dyn FnMut(usize) -> Result<(), String>,
    ) -> Result<Vec<ResultadoPaso>, String>,
) -> Result<(), String> {
    ejecutar_con_compuerta(
        data, o, run, false, &AtomicBool::new(false), real::lanzar, &mut |_,_| Err("Sin agente".into()), redactar, tomar_recorrido,
    )
}

fn ejecutar_con_compuerta(
    data: &Path,
    o: &Objetivo,
    run: &str,
    exigir_humo: bool,
    cancelar: &AtomicBool,
    lanzar: real::Lanzar,
    auditar: &mut auditoria::Invocar,
    redactar: impl FnOnce(&ProyectoCierre, &str) -> (Result<String, String>, Vec<ReciboInvocacion>),
    tomar_recorrido: impl FnOnce(
        &ProyectoCierre,
        &[Paso],
        &mut dyn FnMut(usize) -> Result<(), String>,
    ) -> Result<Vec<ResultadoPaso>, String>,
) -> Result<(), String> {
    if !corresponde(o) {
        return Ok(());
    }
    let ahora = ahora_secs();
    let mut cierre = leer(data, &o.id)?.unwrap_or_default();
    if cambio_integrado(&cierre, o) {
        cierre = CierreProyecto {
            recibos: cierre.recibos,
            uso_interrumpido: cierre.uso_interrumpido,
            ..Default::default()
        };
    }
    if !cierre.listo(ahora) {
        return Ok(());
    }
    if cierre.estado == EstadoCierre::Resumen {
        if let Some(run) = cierre.mision.take() {
            cierre.uso_interrumpido +=
                crate::objetivo_presupuesto::uso_documentado(Some(data), &run, None).invocaciones();
        }
        cierre.fallo("Se interrumpió la preparación del resumen.".into(), ahora);
        return cierre.guardar(data, &o.id);
    }
    let proyecto = match ProyectoCierre::nuevo(o, cierre.commit.as_deref()) {
        Ok(p) => p,
        Err(e) => {
            cierre.fallo(e, ahora);
            return cierre.guardar(data, &o.id);
        }
    };
    if cierre.prueba_real.is_none() {
        cierre.prueba_real = real::medir(lanzar, data, &proyecto, cancelar)?;
        if let Some(r) = &cierre.prueba_real {
            cierre.commit = Some(proyecto.commit.clone());
            cierre.repo = Some(proyecto.repo.clone());
            if let Some(error) = &r.error {
                cierre.resumen = Some(r.tabla());
                if r.regresion && real::intentos(o) < 2 {
                    cierre.error_recorrido = Some(error.clone());
                }
                cierre.estado = EstadoCierre::Fallido;
                cierre.error = Some(error.clone());
                return cierre.guardar(data, &o.id);
            }
        }
    }
    let resultado = (|| {
        if cierre.resumen.is_none() {
            let usado = o
                .invocaciones_en_fases()
                .saturating_add(cierre.invocaciones().max(o.invocaciones_cierre));
            if o.politica.max_invocaciones.is_some_and(|max| usado >= max) {
                return Err(
                    "El presupuesto de invocaciones del proyecto se agotó antes del cierre.".into(),
                );
            }
            cierre.estado = EstadoCierre::Resumen;
            cierre.espera = None;
            cierre.mision = Some(run.into());
            cierre.guardar(data, &o.id)?;
        }

        if cierre.resumen.is_none() {
            let prompt = proyecto.prompt(data, o)?;
            let (respuesta, recibos) = redactar(&proyecto, &prompt);
            cierre.recibos.extend(recibos);
            let b = validar(&respuesta?, o.tareas.len(), proyecto.web)?;
            if exigir_humo && proyecto.web && b.pasos.last().and_then(|p| p.esperado.as_deref()).is_none_or(|selector| {
                matches!(selector.trim(), "html" | "body" | ":root" | "main" | "header" | "#app" | "#root" | "*")
            }) {
                return Err("El guion debe comprobar un resultado observable del flujo principal en su último paso.".into());
            }
            cierre.mision = None;
            cierre.resumen = Some(markdown(o, &b));
            cierre.commit = Some(proyecto.commit.clone());
            cierre.repo = Some(proyecto.repo.clone());
            cierre.web = proyecto.web;
            cierre.guion = if proyecto.web {
                b.pasos
            } else {
                proyecto.pasos_lectura()
            };
        }
        let reanudando = cierre.auditoria_en_curso.is_some()
            || (cierre.estado == EstadoCierre::EsperaCuota && cierre.auditoria_final.is_some());
        if !reanudando {
            cierre.estado = EstadoCierre::Recorrido;
            cierre.total = cierre.guion.len();
            cierre.paso = usize::from(cierre.total > 0);
            let guion = cierre.guion.clone();
            cierre.guardar(data, &o.id)?;
            let resultados = tomar_recorrido(&proyecto, &guion, &mut |paso| {
                cierre.paso = paso;
                cierre.guardar(data, &o.id)
            });
            if exigir_humo && (proyecto.web || proyecto.api) {
                let fallo = match &resultados {
                    Err(error) => Some(error.clone()),
                    Ok(pasos) if pasos.len() != guion.len() || pasos.is_empty() => {
                        Some("El recorrido no aportó evidencia para todos los pasos.".into())
                    }
                    Ok(pasos) => pasos.iter().find(|p| p.estado != recorrido::EstadoPaso::Funciono).map(|p| {
                        format!("{} ({}). {}", p.titulo, p.ruta, p.error.as_deref().unwrap_or("El paso no se completó."))
                    }),
                };
                if let Some(error) = fallo {
                    let error = crate::secretos::redactar(&error);
                    cierre.pasos = resultados.unwrap_or_default();
                    if !error.starts_with(crate::arranque_proyecto::PREFIJO_SISTEMA)
                        && !error.starts_with(crate::arranque_proyecto::PREFIJO_ENTORNO)
                        && !error.contains("TERMINATION_UNCONFIRMED")
                        && !error.contains("CANCELLED")
                    {
                        cierre.error_recorrido = Some(error.clone());
                    }
                    return Err(error);
                }
            }
            cierre.pasos = resultados?;
            cierre.error_recorrido = None;
            cierre.humo_superado = exigir_humo && (proyecto.web || proyecto.api);
        }
        if !auditoria::ejecutar(&mut cierre, data, o, &proyecto, run, cancelar, auditar)? {
            return Ok(());
        }
        let uso = proyecto.uso(data, o, &cierre.recibos, cierre.invocaciones());
        if let Some(resumen) = &mut cierre.resumen {
            if cierre.humo_superado {
                resumen.push_str(&format!(
                    "\n\n## Verificación de la aplicación\n\nSe completaron {} pasos del recorrido sobre la aplicación real en un entorno aislado.",
                    cierre.pasos.len()
                ));
            }
            if cierre.prueba_real.is_none() && !proyecto.web && !proyecto.api {
                resumen.push_str("\n\nNo hay una prueba con datos reales configurada.");
            }
            resumen.push_str(&uso);
        }
        cierre.estado = EstadoCierre::Terminado;
        cierre.terminado_en = Some(crate::objetivos::tiempo_actual_rfc3339());
        Ok(())
    })();
    cierre.mision = None;
    if let Err(error) = resultado {
        cierre.fallo(error, ahora_secs());
    }
    if matches!(cierre.estado, EstadoCierre::Terminado | EstadoCierre::Fallido) {
        if let Some(r) = &cierre.prueba_real {
            let tabla = r.tabla();
            let resumen = cierre.resumen.get_or_insert_with(String::new);
            if !resumen.ends_with(&tabla) {
                resumen.push_str(&tabla);
            }
        }
    }
    cierre.guardar(data, &o.id)
}

fn redactar(
    data: &Path,
    o: &Objetivo,
    run: &str,
    proyecto: &ProyectoCierre,
    cancelar: &Arc<AtomicBool>,
    prompt: &str,
) -> (Result<String, String>, Vec<ReciboInvocacion>) {
    use crate::{agents::ConfigAgentes, proveedor_real::ProveedorMisionReal};
    let carpeta = match contexto::CarpetaTemporal::nueva() {
        Ok(c) => c,
        Err(error) => return (Err(error), vec![]),
    };
    let mut entorno = crate::despacho_real::entorno_base(data, true);
    crate::despacho_real::aplicar_cuentas(&mut entorno, [None, o.cuenta_claude.as_deref(), None]);
    let config = match ConfigAgentes::desde_env(&entorno, carpeta.0.clone()) {
        Ok(c) => c,
        Err(error) => return (Err(error), vec![]),
    };
    let proveedor = ProveedorMisionReal::nuevo(
        config,
        Arc::from(crate::isolation::aislamiento_nativo()),
        vec![],
        false,
        cancelar.clone(),
    )
    .con_registro_actividad(data.to_owned(), run.into())
    .con_contexto_modulos(proyecto.id.clone(), Some(data.to_owned()))
    .con_timeout(Some(180_000));
    (
        proveedor.redactar_cierre(prompt, proyecto.modelo_claude.clone()),
        proveedor.recibos(),
    )
}

#[cfg(test)]
mod tests;
