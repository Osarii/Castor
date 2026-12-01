//! Revisión humana bajo demanda; no guarda aprobaciones ni ejecuta código del proyecto.
use crate::{contratos::{Hallazgo, Nivel, Tarea}, objetivos_store::{ObjetivosStore, StorePorOperacion}};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Serialize)]
pub struct Informe {
    pub nivel: Nivel,
    pub hallazgos: Vec<Hallazgo>,
    pub no_ejecutadas: Vec<String>,
    pub base: String,
    pub candidato: String,
    pub destino: String,
    pub rama_destino: String,
    pub huella: String,
}
impl Informe {
    pub(crate) fn validar(&self, v: &Value) -> Result<(), String> {
        if v["confirmado"] != true || v["huella"].as_str() != Some(&self.huella) {
            return Err("CEREBRO_VEREDICTO_CAMBIO: vuelve a revisar; falta la aprobación o cambiaron el candidato, la base o las comprobaciones.".into());
        }
        if self.nivel == Nivel::Rompe && v["aceptar_rompe"] != true {
            return Err("CEREBRO_VEREDICTO_ROMPE: integrar con rompe exige aceptar el riesgo por separado.".into());
        }
        Ok(())
    }
}

pub(crate) fn evaluar(data: &Path, t: Tarea, candidato: &str, objetivo: &str, revision: u64, proyecto: &str) -> Result<Informe, String> {
    let _ambito = super::ambito(Some(data));
    let destino = crate::safe_git::head_sha(&t.repo)?;
    let rama_destino = crate::safe_git::git_seguro(&t.repo, &["symbolic-ref", "--quiet", "HEAD"])
        .map_err(|_| "CEREBRO_VEREDICTO: cambia a una rama antes de integrar".to_string())?;
    let mut no_ejecutadas = crate::contratos::motor::areas_sin_comprobacion();
    for (nombre, estado) in [
        ("Impacto", super::impacto::habilitado(&data.join("cerebro"), &t.repo)),
        ("Secretos y dependencias", super::seguridad::habilitado(&data.join("cerebro"), &t.repo)),
    ] {
        match estado {
            Ok(true) => (),
            Ok(false) => no_ejecutadas.push(format!("{nombre}: no se ejecutó; comprobación desactivada.")),
            Err(_) => no_ejecutadas.push(format!("{nombre}: no se pudo determinar la activación; revisa el fallo indicado.")),
        }
    }
    let base = t.base_commit.clone();
    let tarea = t.tarea_id.clone();
    let repo = crate::safe_git::git_seguro(&t.repo, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
    let contexto = crate::contratos::motor::ContextoModulo {
        proyecto_id: Some(proyecto.into()), datos_dir: Some(data.into()),
    };
    let hallazgos = crate::contratos::motor::con_contexto(Some(contexto), || {
        crate::contratos::motor::hallazgos_integracion(t, candidato)
    })?;
    let nivel = crate::contratos::veredicto(&hallazgos);
    let mut i = Informe { nivel, hallazgos, no_ejecutadas, base, candidato: candidato.into(), destino,
        rama_destino: crate::secretos::redactar(&rama_destino), huella: String::new() };
    let bytes = serde_json::to_vec(&(&i, repo, rama_destino, objetivo, tarea, revision)).map_err(|e| e.to_string())?;
    i.huella = format!("{:x}", Sha256::digest(bytes));
    Ok(i)
}

pub fn comando(data: &Path, accion: &str, v: Value) -> Result<Value, String> {
    let raiz = data.parent().ok_or("Falta la carpeta del motor")?;
    let id = v["id"].as_str().filter(|s| !s.is_empty()).ok_or("Falta el objetivo")?;
    let tid = v["tarea"].as_str().filter(|s| !s.is_empty()).ok_or("Falta la fase")?;
    let mut store = StorePorOperacion::nuevo(raiz.into());
    match accion {
        "veredicto_integrar" => serde_json::to_value(crate::fases_integracion::integrar_fase_revisada(
            &mut store, raiz, id, tid, Some(&v))?).map_err(|e| e.to_string()),
        "veredicto_analizar" => {
            let o = store.obtener(id)?;
            if o.cancelado || o.vencido || !crate::fases_integracion::es_integracion_de_fase(&store, id, tid) {
                return Err("La fase no está verificada y pendiente de integrar".into());
            }
            let tarea = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or("Fase desconocida")?;
            let m = tarea.entrada.variantes.get(tarea.variante).ok_or("Variante desconocida")?;
            let m: crate::mission::ManifiestoMision = serde_json::from_value(m.manifiesto.clone()).map_err(|e| e.to_string())?;
            let repo = Path::new(&m.project.repo);
            let rama = tarea.rama_fase.as_deref().ok_or("Falta la rama de la fase")?;
            let candidato = crate::safe_git::git_seguro(repo, &["rev-parse", "--verify", &format!("refs/heads/{rama}^{{commit}}")])?;
            if tarea.commit_fase.as_deref().is_some_and(|c| c != candidato) { return Err("La rama cambió después de verificarse".into()); }
            let t = crate::contratos::motor::tarea(&m, repo, tid, vec![]);
            serde_json::to_value(evaluar(raiz, t, &candidato, id, o.revision_plan, &m.project.id)?).map_err(|e| e.to_string())
        }
        _ => Err("Acción de veredicto desconocida".into()),
    }
}

#[cfg(test)] mod tests;
