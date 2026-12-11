//! Actúa en la compuerta de integración de escritorio antes de que Fiber lance otra fase.
use super::padre_preparacion;
use fiber_rs::{
    objetivos::{EstadoTarea, NuevoObjetivo, Objetivo},
    objetivos_store::{ObjetivosStore, StorePorOperacion},
    safe_git::head_sha,
};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(crate) struct Store {
    interno: StorePorOperacion,
    data: PathBuf,
    #[cfg(test)]
    opciones: Option<instalador_rs::OpcionesInstalacion>,
}

impl Store {
    pub(crate) fn nuevo(data: PathBuf) -> Self {
        Self {
            interno: StorePorOperacion::nuevo(data.clone()),
            data,
            #[cfg(test)]
            opciones: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn con_instalador(data: PathBuf, opciones: instalador_rs::OpcionesInstalacion) -> Self {
        Self { opciones: Some(opciones), ..Self::nuevo(data) }
    }
}

pub(crate) fn despues_de_integrar(
    store: &mut dyn ObjetivosStore,
    data: &Path,
    objetivo: &Objetivo,
    pausar: bool,
) -> Result<Objetivo, String> {
    if !fiber_rs::dependencias_stack::instalacion_en_fase() { return Ok(objetivo.clone()); }
    let repos: std::collections::BTreeSet<_> = objetivo
        .tareas
        .iter()
        .filter(|t| t.integrada_en.is_some())
        .filter_map(|t| {
            t.entrada
                .variantes
                .get(t.variante)?
                .manifiesto
                .pointer("/project/repo")?
                .as_str()
        })
        .collect();
    let mut actual = objetivo.clone();
    for repo in repos {
        let ruta = Path::new(repo);
        let resultado = if crate::instalador::activo() {
            crate::instalador::instalar_entre_fases(ruta, data).map(|_| ())
        } else {
            super::al_integrar(ruta, data)
        };
        match resultado {
            Ok(_) => actual = actualizar_base(store, data, &actual, ruta)?,
            Err(error) if pausar => {
                actual = store.cambiar(&actual.id, "dependencias_en_espera", &mut |o| {
                    if o.estado() != fiber_rs::objetivos::EstadoObjetivo::Verificado {
                        o.pausado = true;
                    }
                    if o.avisos.len() < 100 && !o.avisos.contains(&error) {
                        o.avisos.push(error.clone());
                    }
                    Ok(())
                })?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(actual)
}

pub(crate) fn comprobar_herramientas(data: &Path, objetivo: &Objetivo) -> Result<(), String> {
    let mut bases = std::collections::BTreeSet::new();
    for (i, tarea) in objetivo.tareas.iter().enumerate() {
        if !objetivo.lista(i) {
            continue;
        }
        let Some(proyecto) = tarea
            .entrada
            .variantes
            .get(tarea.variante)
            .and_then(|v| v.manifiesto.get("project"))
        else {
            continue;
        };
        if let (Some(repo), Some(commit)) =
            (proyecto["repo"].as_str(), proyecto["base_commit"].as_str())
        {
            if bases.insert((repo, commit)) {
                super::pruebas::plan_aprobado(Path::new(repo), commit, data)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn actualizar_base(
    store: &mut dyn ObjetivosStore,
    data: &Path,
    objetivo: &Objetivo,
    repo: &Path,
) -> Result<Objetivo, String> {
    let Ok(actual) = head_sha(repo) else {
        return Ok(objetivo.clone());
    };
    let candidatos = |o: &Objetivo| {
        o.tareas.iter().any(|t| {
            t.checkpoint.is_none()
                && t.rama_fase.is_none()
                && matches!(
                    t.estado,
                    EstadoTarea::Pendiente
                        | EstadoTarea::EsperandoAprobacion
                        | EstadoTarea::Fallida
                )
                && t.entrada.variantes.iter().any(|v| {
                    v.manifiesto
                        .pointer("/project/repo")
                        .and_then(Value::as_str)
                        == repo.to_str()
                        && v.manifiesto
                            .pointer("/project/base_commit")
                            .and_then(Value::as_str)
                            != Some(actual.as_str())
                })
        })
    };
    if !candidatos(objetivo) {
        return Ok(objetivo.clone());
    }
    let base = if crate::instalador::activo() {
        crate::instalador::padre_instalacion(repo, &actual)?
    } else {
        padre_preparacion(repo, &actual, data)?
    };
    let Some(base) = base else {
        return Ok(objetivo.clone());
    };

    store.cambiar(&objetivo.id, "base_preparacion_dependencias", &mut |o| {
        let mut cambio = false;
        for t in &mut o.tareas {
            if t.checkpoint.is_some()
                || t.rama_fase.is_some()
                || !matches!(
                    t.estado,
                    EstadoTarea::Pendiente
                        | EstadoTarea::EsperandoAprobacion
                        | EstadoTarea::Fallida
                )
            {
                continue;
            }
            for v in &mut t.entrada.variantes {
                if v.manifiesto
                    .pointer("/project/repo")
                    .and_then(Value::as_str)
                    == repo.to_str()
                    && v.manifiesto
                        .pointer("/project/base_commit")
                        .and_then(Value::as_str)
                        == Some(base.as_str())
                {
                    v.manifiesto["project"]["base_commit"] = json!(actual);
                    if t.base_integrada.as_deref() == Some(base.as_str()) {
                        t.base_integrada = Some(actual.clone());
                    }
                    cambio = true;
                }
            }
        }
        if cambio {
            o.revision_plan += 1;
        }
        Ok(())
    })
}

impl ObjetivosStore for Store {
    fn listar(&self) -> Result<Vec<Objetivo>, String> {
        self.interno.listar()
    }
    fn obtener(&self, id: &str) -> Result<Objetivo, String> {
        self.interno.obtener(id)
    }
    fn crear(&mut self, o: &Objetivo) -> Result<(), String> {
        self.interno.crear(o)
    }
    fn cambiar(
        &mut self,
        id: &str,
        evento: &str,
        f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>,
    ) -> Result<Objetivo, String> {
        let objetivo = self.interno.cambiar(id, evento, f)?;
        if evento == "resultado_intento" {
            #[cfg(test)]
            if let Some(opciones) = &self.opciones {
                return crate::instalador_faltante::resolver_con_opciones(&mut self.interno, &objetivo, opciones);
            }
            return crate::instalador_faltante::resolver(&mut self.interno, &objetivo);
        }
        if evento == "integracion_fase" {
            return despues_de_integrar(&mut self.interno, &self.data, &objetivo, true);
        }
        Ok(objetivo)
    }
    fn cambiar_con_detalle(
        &mut self,
        id: &str,
        evento: &str,
        detalle: Value,
        f: &mut dyn FnMut(&mut Objetivo) -> Result<(), String>,
    ) -> Result<Objetivo, String> {
        self.interno.cambiar_con_detalle(id, evento, detalle, f)
    }
    fn eventos(&self, id: &str) -> Result<Value, String> {
        self.interno.eventos(id)
    }
    fn eliminar(&mut self, id: &str) -> Result<(), String> {
        self.interno.eliminar(id)
    }
    fn reporte(&self, id: &str) -> Result<Value, String> {
        self.interno.reporte(id)
    }
    fn guardar_plantilla(&mut self, nombre: &str, o: &Objetivo) -> Result<Value, String> {
        self.interno.guardar_plantilla(nombre, o)
    }
    fn listar_plantillas(&self) -> Result<Value, String> {
        self.interno.listar_plantillas()
    }
    fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String> {
        self.interno.obtener_plantilla(id)
    }
}
