//! Una fase vista desde el teléfono: qué se hizo, cómo salió la revisión y qué capturas hay. Es de solo lectura.

use super::*;
use crate::evidence::EvidenciaCorrida;
use crate::pregunta_fase::{es_ruta_sensible, limpiar_texto_seguro};

const MAX_ARCHIVOS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RevisionMovil { Aprobada, ConCorrecciones, Incompleta }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CapturaMovil { Antes, Despues, Movil }

impl CapturaMovil {
    pub fn desde(nombre: &str) -> Option<Self> {
        match nombre { "antes" => Some(Self::Antes), "despues" => Some(Self::Despues), "movil" => Some(Self::Movil), _ => None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ArchivoMovil {
    pub ruta: String,
    pub agregadas: u64,
    pub eliminadas: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct DetalleFaseMovil {
    #[serde(flatten)]
    pub fase: FaseMovil,
    pub posicion: usize,
    pub total: usize,
    pub agente: String,
    pub revisor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<RevisionMovil>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pruebas_pasadas: Option<usize>,
    /// Tiempo de trabajo de los agentes en la última corrida.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duracion_ms: Option<u64>,
    pub pasos: Vec<PasoMovil>,
    pub supuestos: Vec<String>,
    pub archivos: Vec<ArchivoMovil>,
    /// Falta mientras la corrida no termina: un cero diría que no cambió nada.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_archivos: Option<usize>,
    pub capturas: Vec<CapturaMovil>,
}

/// Captura registrada en la evidencia de una fase. El teléfono nunca elige el identificador.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CapturaRegistrada {
    pub proyecto: String,
    pub id: String,
}

fn con_fase<T>(data: &Path, id: &str, fase: &str, usar: impl FnOnce(&Objetivo, usize) -> T) -> Result<Option<T>, String> {
    let objetivos = JsonObjetivosStore::listar_solo_lectura(data)?;
    let Some(o) = objetivos.iter().find(|o| o.id == id) else { return Ok(None) };
    Ok(o.tareas.iter().position(|t| t.entrada.id == fase).map(|i| usar(o, i)))
}

/// La evidencia de una corrida vieja o dañada no impide ver el resto de la fase.
fn evidencia(data: &Path, t: &Tarea) -> Option<EvidenciaCorrida> {
    crate::objetivo_resultado::leer_evidencia(data, t.mision.as_deref()?).ok().flatten()
}

fn id_captura(ev: &EvidenciaCorrida, cual: CapturaMovil) -> Option<&str> {
    let (id, momento) = match cual {
        CapturaMovil::Antes => (&ev.before_capture_id, "antes"),
        CapturaMovil::Despues | CapturaMovil::Movil => (&ev.after_capture_id, "despues"),
    };
    id.as_deref().or_else(|| ev.extra["evidencia_fase"][momento]["captura"].as_str()).filter(|s| !s.trim().is_empty())
}

/// Con `Movil` devuelve la captura «después», que es la que registra su versión de teléfono.
pub fn captura(data: &Path, id: &str, fase: &str, cual: CapturaMovil) -> Result<Option<CapturaRegistrada>, String> {
    Ok(con_fase(data, id, fase, |o, i| {
        let ev = evidencia(data, &o.tareas[i])?;
        Some(CapturaRegistrada { id: id_captura(&ev, cual)?.into(), proyecto: ev.project_id.clone() })
    })?.flatten())
}

pub fn detalle_fase(data: &Path, id: &str, fase: &str) -> Result<Option<DetalleFaseMovil>, String> {
    con_fase(data, id, fase, |o, i| {
        let t = &o.tareas[i];
        let vista = avance_fase_tarea(data, o, t, i);
        let ev = evidencia(data, t);
        let estado = estado_fase(data, t);
        let (archivos, total_archivos) = ev.as_ref().map_or((vec![], None), |ev| (archivos(ev), Some(ev.changed_files.len())));
        DetalleFaseMovil {
            fase: FaseMovil { id: t.entrada.id.clone(), titulo: titulo_fase(t, i), estado },
            posicion: i + 1,
            total: o.tareas.len(),
            agente: nombre_proveedor(&vista.agente_constructor),
            revisor: nombre_proveedor(&vista.agente_revisor),
            revision: revision(t, ev.as_ref()),
            pruebas_pasadas: vista.avance.pruebas_pasadas,
            duracion_ms: ev.as_ref().and_then(duracion),
            pasos: vista.avance.pasos.iter().filter(|p| texto_publicable(&p.texto))
                // Una fase verificada terminó aunque el agente no haya marcado cada paso.
                .map(|p| PasoMovil {
                    texto: recortar(&p.texto, MAX_TITULO),
                    estado: if estado == EstadoFaseMovil::Verificada { EstadoPasoPlan::Hecho } else { p.estado.clone() },
                }).collect(),
            supuestos: vista.avance.supuestos.iter().map(|s| limpiar_texto_seguro(s, MAX_DETALLE)).filter(|s| texto_publicable(s)).collect(),
            archivos,
            total_archivos,
            capturas: ev.as_ref().map_or(vec![], |ev| [CapturaMovil::Antes, CapturaMovil::Despues].into_iter()
                .filter(|c| id_captura(ev, *c).is_some()).collect()),
        }
    })
}

fn revision(t: &Tarea, ev: Option<&EvidenciaCorrida>) -> Option<RevisionMovil> {
    match t.estado {
        EstadoTarea::Verificada => return Some(RevisionMovil::Aprobada),
        EstadoTarea::AuditoriaIncompleta => return Some(RevisionMovil::Incompleta),
        EstadoTarea::EnCurso | EstadoTarea::Pendiente => return None,
        _ => {}
    }
    match ev?.audit_verdict.as_deref()? {
        "PASS" => Some(RevisionMovil::Aprobada),
        "REPAIR" | "BLOCK" => Some(RevisionMovil::ConCorrecciones),
        _ => None,
    }
}

fn duracion(ev: &EvidenciaCorrida) -> Option<u64> {
    let inicio = ev.receipts.iter().filter_map(|r| r.start_ms).min()?;
    ev.receipts.iter().filter_map(|r| r.end_ms).max()?.checked_sub(inicio).filter(|ms| *ms > 0)
}

fn archivos(ev: &EvidenciaCorrida) -> Vec<ArchivoMovil> {
    ev.file_diffs.iter()
        .filter(|d| ruta_publicable(&d.path) && !es_ruta_sensible(&d.path))
        .take(MAX_ARCHIVOS)
        .map(|d| ArchivoMovil { ruta: d.path.clone(), agregadas: d.added_lines, eliminadas: d.removed_lines })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::{dir, objetivo};
    use super::*;
    use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
    use serde_json::json;

    fn con_evidencia(data: &Path, id: &str, indice: usize) -> String {
        let mision = uuid::Uuid::new_v4().to_string();
        StorePorOperacion::nuevo(data.to_owned()).cambiar(id, "corrida", &mut |o| { o.tareas[indice].mision = Some(mision.clone()); Ok(()) }).unwrap();
        let ev = json!({
            "run_id": mision, "project_id": "p", "mode": "real", "status": "VERIFIED", "objective": "Instrucciones internas",
            "changed_files": ["src/a.rs", ".env", "src/b.rs"], "provider_invocations": 2, "audit_verdict": "PASS",
            "before_capture_id": "cap-antes", "after_capture_id": null,
            "receipts": [
                { "agent": "codex", "role": "implementer", "executable": "/privado/codex", "exit_code": 0, "termination": "x", "start_ms": 1000, "end_ms": 61000 },
                { "agent": "claude", "role": "auditor", "executable": "/privado/claude", "exit_code": 0, "termination": "x", "start_ms": 62000, "end_ms": 91000 }],
            "file_diffs": [
                { "path": "src/a.rs", "added_lines": 12, "removed_lines": 3, "patch": "+codigo_secreto", "truncated": false },
                { "path": "/Users/persona/otro.rs", "added_lines": 1, "removed_lines": 0, "patch": "", "truncated": false },
                { "path": "claves/id_rsa", "added_lines": 1, "removed_lines": 0, "patch": "", "truncated": false }],
            "extra": { "tests_output": "48 pass\n0 fail", "evidencia_fase": { "despues": { "captura": "cap-despues" } } }
        });
        let carpeta = data.join("objetivos-resultados");
        std::fs::create_dir_all(&carpeta).unwrap();
        std::fs::write(carpeta.join(format!("{mision}.json")), ev.to_string()).unwrap();
        mision
    }

    #[test]
    fn una_fase_verificada_muestra_su_resultado_sin_codigo_ni_rutas_privadas() {
        let d = dir();
        let o = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::Pendiente]);
        con_evidencia(&d, &o.id, 0);
        let f = detalle_fase(&d, &o.id, "fase-1").unwrap().unwrap();
        assert_eq!((f.posicion, f.total, f.revision), (1, 2, Some(RevisionMovil::Aprobada)));
        assert_eq!((f.agente.as_str(), f.revisor.as_str()), ("Codex", "Claude"));
        assert_eq!((f.pruebas_pasadas, f.duracion_ms, f.total_archivos), (Some(48), Some(90_000), Some(3)));
        assert_eq!(f.archivos, [ArchivoMovil { ruta: "src/a.rs".into(), agregadas: 12, eliminadas: 3 }]);
        assert_eq!(f.capturas, [CapturaMovil::Antes, CapturaMovil::Despues]);
        let texto = serde_json::to_string(&f).unwrap();
        for privado in ["codigo_secreto", "/Users", "id_rsa", ".env", "/privado", "Instrucciones internas", "cap-antes", "repositorio-privado"] {
            assert!(!texto.contains(privado), "se expuso {privado}: {texto}");
        }
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn una_fase_sin_correr_no_inventa_datos_y_una_ajena_no_existe() {
        let d = dir();
        let o = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::Pendiente]);
        let f = detalle_fase(&d, &o.id, "fase-2").unwrap().unwrap();
        assert_eq!((f.revision, f.pruebas_pasadas, f.duracion_ms, f.total_archivos), (None, None, None, None));
        assert!(f.capturas.is_empty() && f.archivos.is_empty());
        assert!(detalle_fase(&d, &o.id, "fase-9").unwrap().is_none());
        assert!(detalle_fase(&d, "otro", "fase-1").unwrap().is_none());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn la_captura_sale_de_la_evidencia_de_esa_fase() {
        let d = dir();
        let o = objetivo(&d, &[EstadoTarea::Verificada, EstadoTarea::Verificada]);
        con_evidencia(&d, &o.id, 0);
        let ver = |fase: &str, cual| captura(&d, &o.id, fase, cual).unwrap().map(|c| (c.proyecto, c.id));
        assert_eq!(ver("fase-1", CapturaMovil::Antes), Some(("p".into(), "cap-antes".into())));
        assert_eq!(ver("fase-1", CapturaMovil::Movil), Some(("p".into(), "cap-despues".into())));
        assert_eq!(ver("fase-2", CapturaMovil::Antes), None);
        assert!(CapturaMovil::desde("cap-antes").is_none());
        std::fs::remove_dir_all(d).unwrap();
    }
}
