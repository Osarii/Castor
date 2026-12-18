//! Lectura del tablero en la misma actualización que la lista de objetivos.
use std::{collections::HashSet, path::Path};

use serde::Serialize;
use serde_json::Value;

use crate::avance_fase::{avance_fase_tarea, AvanceFaseActiva};
use crate::objetivos::{EstadoTarea, Objetivo};
use crate::relevo_fase::{NotaRelevo, Relevo};

#[derive(Serialize)]
pub(crate) struct FaseTablero<'a> {
    objetivo_id: &'a str,
    fase_id: &'a str,
    mision: Option<&'a str>,
    avance: Option<AvanceFaseActiva>,
    revisando: bool,
    notas: Vec<NotaRelevo>,
}

pub(crate) fn leer<'a>(
    data: &Path,
    objetivos: &'a [Objetivo],
    ids: &[Value],
) -> Vec<FaseTablero<'a>> {
    let ids: HashSet<_> = ids.iter().filter_map(Value::as_str).collect();
    let mut fases = Vec::new();
    for objetivo in objetivos.iter().filter(|o| ids.contains(o.id.as_str())) {
        for (indice, tarea) in objetivo.tareas.iter().enumerate() {
            let mision = tarea.mision.as_deref();
            let activa =
                tarea.estado == EstadoTarea::EnCurso && !objetivo.cancelado && !objetivo.vencido;
            let paso_vivo = mision.and_then(|run| crate::actividad_corrida::paso_vivo(data, run));
            let revisando = matches!(
                tarea.estado,
                EstadoTarea::EnCurso | EstadoTarea::AuditoriaIncompleta
            ) && paso_vivo.as_ref().is_some_and(|paso| {
                paso.tipo == "auditoria" || paso.rol.as_deref() == Some("auditor")
            });
            let variante = tarea.entrada.variantes.get(tarea.variante);
            let agente_actual = variante.map(|v| v.agente.as_str()).unwrap_or_default();
            let mut vistos = HashSet::new();
            let notas: Vec<_> = mision
                .into_iter()
                .chain(tarea.historial_misiones.iter().rev().map(String::as_str))
                .filter(|run| vistos.insert(*run))
                .filter_map(|run| {
                    let en_curso = activa && Some(run) == mision;
                    let agente = tarea
                        .uso_intentos
                        .iter()
                        .find(|uso| uso.mision == run)
                        .map(|uso| uso.agente.as_str())
                        .unwrap_or(agente_actual);
                    let agente = if en_curso {
                        paso_vivo
                            .as_ref()
                            .filter(|paso| {
                                matches!(paso.rol.as_deref(), Some("implementer" | "reparación"))
                            })
                            .and_then(|paso| paso.agente.as_deref())
                            .unwrap_or(agente)
                    } else {
                        agente
                    };
                    Relevo::nota_tablero(data, run, en_curso, agente)
                })
                .collect();
            if activa || revisando || !notas.is_empty() {
                fases.push(FaseTablero {
                    objetivo_id: &objetivo.id,
                    fase_id: &tarea.entrada.id,
                    mision,
                    avance: (activa || revisando)
                        .then(|| avance_fase_tarea(data, objetivo, tarea, indice)),
                    revisando,
                    notas,
                });
            }
        }
    }
    fases
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actividad_corrida::EtapaActividad;
    use crate::objetivos::{NuevoObjetivo, TareaInput, Variante};
    use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
    use crate::relevo_fase::ARCHIVO;
    use crate::runner::EjecutorFailClosed;
    use serde_json::json;
    use std::{fs, sync::Arc};
    use uuid::Uuid;

    #[test]
    fn la_lista_actualiza_el_tablero_sin_cambiar_la_version_de_los_objetivos() {
        let data = std::env::temp_dir().join(format!("tablero-{}", Uuid::new_v4()));
        let run = Uuid::new_v4().to_string();
        let repo = data.join("fases-worktrees").join(&run);
        fs::create_dir_all(repo.join(".quimera")).unwrap();
        let mut objetivo = NuevoObjetivo {
            solicitud_id: Uuid::new_v4().to_string(),
            titulo: "Proyecto de prueba".into(),
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            politica: Default::default(),
            tareas: vec![TareaInput {
                id: "fase-1".into(),
                criterio: "Completar el plan".into(),
                depende_de: vec![],
                variantes: vec![Variante {
                    agente: "codex".into(),
                    manifiesto: json!({}),
                }],
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        }
        .construir();
        objetivo.tareas[0].estado = EstadoTarea::EnCurso;
        objetivo.tareas[0].mision = Some(run.clone());
        objetivo.tareas[0].historial_misiones.push(run.clone());
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();
        let listar = |datos| {
            crate::autonomia::comando(
                &data,
                Arc::new(EjecutorFailClosed),
                "listar_si_cambio",
                datos,
            )
            .unwrap()
        };

        let inicial = listar(json!({}));
        assert!(inicial.get("tablero").is_none());
        let version = &inicial["version"];
        let ids = json!([objetivo.id]);
        let nota = "## Hallazgos\nEncontré el plan.\n## Propuestas\n- Revisar el pie";
        fs::write(repo.join(ARCHIVO), nota).unwrap();
        let auditoria = EtapaActividad::iniciar(&data, &run, "auditoria", None);
        let durante = listar(json!({ "version": version, "tablero": ids }));
        assert_eq!(&durante["version"], version);
        assert!(durante["objetivos"].is_null());
        assert_eq!(durante["tablero"][0]["revisando"], true);
        assert_eq!(durante["tablero"][0]["avance"]["tarea_id"], "fase-1");
        let notas = durante["tablero"][0]["notas"].as_array().unwrap();
        assert_eq!(notas.len(), 1);
        assert_eq!(notas[0]["texto"], nota);
        assert_eq!(notas[0]["agente"], "codex");
        assert!(notas[0]["hora_ms"].as_u64().unwrap() > 0);
        assert_eq!(
            listar(json!({ "version": version, "tablero": ["otro"] }))["tablero"],
            json!([])
        );
        drop(auditoria);
        assert_eq!(
            listar(json!({ "version": version, "tablero": ids }))["tablero"][0]["revisando"],
            false
        );

        let mut copia = Relevo::default();
        copia.capturar(&repo, Some("claude"));
        copia.guardar(&data, &run).unwrap();
        fs::remove_file(repo.join(ARCHIVO)).unwrap();
        store
            .cambiar(&objetivo.id, "verificar", &mut |o| {
                o.tareas[0].estado = EstadoTarea::Verificada;
                Ok(())
            })
            .unwrap();
        let verificada = listar(json!({ "version": version, "tablero": ids }));
        assert_eq!(
            verificada["objetivos"][0]["tareas"][0]["estado"],
            "verificada"
        );
        assert!(verificada["tablero"][0]["avance"].is_null());
        assert_eq!(verificada["tablero"][0]["notas"][0]["texto"], nota);
        assert_eq!(verificada["tablero"][0]["notas"][0]["agente"], "claude");

        fs::remove_dir_all(data).unwrap();
    }
}
