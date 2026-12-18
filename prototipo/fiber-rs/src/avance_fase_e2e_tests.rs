//! Pruebas de integración punta a punta del plan vivo sin agentes reales.
//!
//! Verifican el ciclo completo sobre una carpeta de trabajo real:
//! 1. Lectura de `.quimera/avance.json` y traza `actividad.jsonl`, actualización a mitad de la
//!    corrida, desaparición del archivo y JSON roto (vuelve a «sin reporte» sin fallar).
//! 2. Garantía de que `.quimera/avance.json` nunca entra al commit de la fase ni a la evidencia
//!    del auditor (`SnapshotAuditoria` + `FaseWorktree::confirmar_auditada`).

use std::fs;
use std::path::PathBuf;

use serde_json::json;
use uuid::Uuid;

use crate::actividad_corrida::{self, PasoActividad};
use crate::ahora_fase::EstadoActividadAhora;
use crate::avance_fase::{avance_fases_en_curso, EstadoPasoPlan, ARCHIVO_AVANCE};
use crate::evidence::SnapshotAuditoria;
use crate::fases_git::FaseWorktree;
use crate::mission::{AsignacionMision, ManifiestoMision, ProyectoManifiesto};
use crate::objetivos::{EstadoTarea, Modo, NuevoObjetivo, Politica, TareaInput, Variante};
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use crate::planificacion_fases::FasePrevista;
use crate::safe_git::{git_seguro, inicializar_repo_desechable};

fn dir_temporal(prefijo: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("{prefijo}-{}", Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn evento_actividad(id: &str, tipo: &str, titulo: &str, ts: u64) -> PasoActividad {
    PasoActividad {
        id: id.into(),
        tipo: tipo.into(),
        titulo: titulo.into(),
        subtitulo: None,
        ruta: None,
        duracion_ms: Some(150),
        fallo: false,
        en_curso: false,
        cuerpo_tipo: None,
        cuerpo: None,
        comando: None,
        codigo_salida: None,
        rol: Some("implementer".into()),
        agente: Some("codex".into()),
        ts: Some(ts),
        truncado: false,
    }
}

#[test]
fn punta_a_punta_avance_actualizacion_desaparicion_y_json_roto() {
    let data = dir_temporal("plan-vivo-e2e-data");
    let repo = dir_temporal("plan-vivo-e2e-repo");
    let base = inicializar_repo_desechable(&repo).unwrap();
    let run_id = Uuid::new_v4().to_string();

    let wt = FaseWorktree::crear(&data, &repo, &run_id, &base).unwrap();
    fs::create_dir_all(wt.ruta().join(".quimera")).unwrap();

    // Reporte inicial del agente: 2 hechos, 1 en curso, 1 pendiente y 1 supuesto.
    fs::write(
        wt.ruta().join(ARCHIVO_AVANCE),
        r#"{
            "paso_actual": 2,
            "terminados": [0, 1],
            "supuestos": ["Dejé 5 capítulos base con guardado automático al cambiar de escena."]
        }"#,
    )
    .unwrap();

    let plan_fase = FasePrevista {
        id: "fase-7".into(),
        titulo: "Modo historia".into(),
        area: "frontend".into(),
        detalle: "Implementar modo historia".into(),
        archivos: vec!["src/mapa.ts".into()],
        objetivo: "Completar el modo historia".into(),
        pasos: vec![
            "Crear pantalla inicial de capítulos".into(),
            "Agregar pruebas unitarias de guardado".into(),
            "Conectar el mapa narrativo con el guardado".into(),
            "Pulir transiciones finales".into(),
        ],
        criterios: vec!["Guarda y carga progreso".into()],
        pruebas: vec!["bun test".into()],
        ruta_captura: Some("/".into()),
        ..Default::default()
    };

    let manifiesto = ManifiestoMision {
        turno: Default::default(),
        schema: crate::mission::MISSION_SCHEMA.into(),
        name: Some("La última vigilia".into()),
        project: ProyectoManifiesto {
            id: "proy-vigilia".into(),
            repo: repo.to_string_lossy().into_owned(),
            base_commit: base,
            test_command: Some("bun test".into()),
        },
        objective: "Construir modo historia".into(),
        plantilla: None,
        datos_proyecto: Some(json!({ "plan_fase": plan_fase })),
        assignments: vec![AsignacionMision {
            id: "codex-1".into(),
            agent: "codex".into(),
            write_scope: vec!["src/mapa.ts".into()],
            config: None,
        }],
        authorized_files: vec!["src/mapa.ts".into()],
        budget: None,
        supervisor: Some("claude".into()),
        auditor: Some("claude".into()),
        supervisor_config: None,
        auditor_config: None,
    };

    let nuevo = NuevoObjetivo {
        cuenta_codex: None,
        cuenta_claude: None,
        cuenta_agy: None,
        solicitud_id: Uuid::new_v4().to_string(),
        titulo: "La última vigilia".into(),
        politica: Politica {
            modo: Modo::Supervisado,
            ..Default::default()
        },
        tareas: vec![TareaInput {
            id: "fase-7".into(),
            criterio: "Modo historia".into(),
            depende_de: vec![],
            variantes: vec![Variante {
                agente: "codex".into(),
                manifiesto: serde_json::to_value(&manifiesto).unwrap(),
            }],
            revision_manual: false,
            archivos_aceptacion: vec![],
            prueba_aceptacion: None,
            cuenta: None,
        }],
    };

    let mut objetivo = nuevo.construir();
    objetivo.tareas[0].estado = EstadoTarea::EnCurso;
    objetivo.tareas[0].mision = Some(run_id.clone());
    objetivo.tareas[0].intentos = 2;

    let mut store = StorePorOperacion::nuevo(data.clone());
    store.crear(&objetivo).unwrap();

    // Traza inicial con captura, pruebas previas, edición, fallo de prueba y reintento.
    let mut captura = evento_actividad("1", "captura_despues", "Captura de pantalla", 1000);
    captura.agente = None;
    let mut pruebas_ok = evento_actividad("2", "comando", "Pruebas de guardado", 2000);
    pruebas_ok.comando = Some("bun test".into());
    pruebas_ok.codigo_salida = Some(0);
    pruebas_ok.cuerpo = Some("6 pass\n0 fail".into());
    let mut edicion = evento_actividad("3", "archivo", "Archivo", 3000);
    edicion.ruta = Some("src/mapa.ts".into());
    let mut prueba_fallida = evento_actividad("4", "comando", "Pruebas del mapa", 4000);
    prueba_fallida.comando = Some("bun test".into());
    prueba_fallida.fallo = true;
    prueba_fallida.codigo_salida = Some(1);
    prueba_fallida.cuerpo = Some("5 pass\n1 fail".into());
    let mut reintento = evento_actividad("5", "invocacion_inicio", "codex · reparación", 5000);
    reintento.rol = Some("reparación".into());

    actividad_corrida::agregar_eventos(
        &data,
        &run_id,
        &[captura, pruebas_ok, edicion, prueba_fallida, reintento],
    )
    .unwrap();

    // 1) Lectura inicial completa.
    let activas = avance_fases_en_curso(&data).unwrap();
    assert_eq!(activas.len(), 1);
    let fase = &activas[0];
    assert_eq!(fase.objetivo_titulo, "La última vigilia");
    assert_eq!(fase.fase_titulo, "Modo historia");
    assert!(fase.avance.tiene_reporte);
    assert_eq!(fase.avance.paso_actual, Some(2));
    assert_eq!(fase.avance.pasos_hechos, 2);
    assert_eq!(fase.avance.total_pasos, 4);
    assert_eq!(fase.avance.pasos[0].estado, EstadoPasoPlan::Hecho);
    assert_eq!(fase.avance.pasos[0].evidencia, vec!["captura"]);
    assert_eq!(fase.avance.pasos[1].estado, EstadoPasoPlan::Hecho);
    assert_eq!(fase.avance.pasos[1].evidencia, vec!["6 pruebas"]);
    assert_eq!(fase.avance.pasos[2].estado, EstadoPasoPlan::EnCurso);
    assert_eq!(fase.avance.pasos[3].estado, EstadoPasoPlan::Pendiente);
    assert_eq!(
        fase.avance.supuestos,
        vec!["Dejé 5 capítulos base con guardado automático al cambiar de escena."]
    );
    assert_eq!(fase.ahora.estado, EstadoActividadAhora::Reintentando);
    assert_eq!(
        fase.ahora.frase,
        "Conectar el mapa narrativo con el guardado. Una prueba falló y la está corrigiendo."
    );
    assert!(fase
        .ahora
        .resumen_repeticiones
        .as_deref()
        .unwrap_or("")
        .contains("1 reintento"));

    // 2) El agente actualiza .quimera/avance.json y la traza a mitad de la corrida.
    fs::write(
        wt.ruta().join(ARCHIVO_AVANCE),
        r#"{
            "paso_actual": 3,
            "terminados": [0, 1, 2],
            "supuestos": [
                "Dejé 5 capítulos base con guardado automático al cambiar de escena.",
                "Mantuve los diálogos en JSON estático para carga instantánea."
            ]
        }"#,
    )
    .unwrap();
    let mut pruebas_nuevas = evento_actividad("6", "comando", "Pruebas finales", 6000);
    pruebas_nuevas.comando = Some("bun test".into());
    pruebas_nuevas.codigo_salida = Some(0);
    pruebas_nuevas.cuerpo = Some("8 pass\n0 fail".into());
    actividad_corrida::agregar_eventos(&data, &run_id, &[pruebas_nuevas]).unwrap();

    let actualizadas = avance_fases_en_curso(&data).unwrap();
    let fase2 = &actualizadas[0];
    assert!(fase2.avance.tiene_reporte);
    assert_eq!(fase2.avance.paso_actual, Some(3));
    assert_eq!(fase2.avance.pasos_hechos, 3);
    assert_eq!(fase2.avance.pasos[2].estado, EstadoPasoPlan::Hecho);
    assert_eq!(fase2.avance.pasos[3].estado, EstadoPasoPlan::EnCurso);
    assert_eq!(fase2.avance.pruebas_pasadas, Some(8));
    assert_eq!(fase2.avance.supuestos.len(), 2);
    assert!(fase2.ahora.frase.starts_with("Pulir transiciones finales."));

    // 3) El archivo desaparece: nunca falla y vuelve a «sin reporte».
    fs::remove_file(wt.ruta().join(ARCHIVO_AVANCE)).unwrap();
    let sin_archivo = avance_fases_en_curso(&data).unwrap();
    let fase3 = &sin_archivo[0];
    assert!(!fase3.avance.tiene_reporte);
    assert_eq!(fase3.avance.paso_actual, None);
    assert_eq!(fase3.avance.pasos_hechos, 0);
    assert_eq!(fase3.avance.total_pasos, 4);
    assert!(fase3
        .avance
        .pasos
        .iter()
        .all(|p| p.estado == EstadoPasoPlan::Pendiente));
    assert!(fase3.avance.supuestos.is_empty());
    assert!(!fase3.ahora.frase.is_empty());

    // 4) JSON roto: no rompe la respuesta y se comporta igual que «sin reporte».
    fs::write(wt.ruta().join(ARCHIVO_AVANCE), "{ \"paso_actual\": 2, roto").unwrap();
    let json_roto = avance_fases_en_curso(&data).unwrap();
    let fase4 = &json_roto[0];
    assert!(!fase4.avance.tiene_reporte);
    assert_eq!(fase4.avance.paso_actual, None);
    assert_eq!(fase4.avance.pasos_hechos, 0);
    assert!(fase4
        .avance
        .pasos
        .iter()
        .all(|p| p.estado == EstadoPasoPlan::Pendiente));
    assert!(fase4.avance.supuestos.is_empty());
    assert!(!fase4.ahora.frase.is_empty());

    wt.eliminar_todo(&data);
    let _ = fs::remove_dir_all(data);
    let _ = fs::remove_dir_all(repo);
}

#[test]
fn avance_json_nunca_entra_al_commit_de_fase_ni_a_la_evidencia_del_auditor() {
    let data = dir_temporal("plan-vivo-reserva-data");
    let repo = dir_temporal("plan-vivo-reserva-repo");
    let base = inicializar_repo_desechable(&repo).unwrap();
    let run_id = Uuid::new_v4().to_string();

    let wt = FaseWorktree::crear(&data, &repo, &run_id, &base).unwrap();
    fs::create_dir_all(wt.ruta().join("src")).unwrap();
    fs::write(wt.ruta().join("src/mapa.ts"), "export const capitulos = 5;\n").unwrap();
    fs::create_dir_all(wt.ruta().join(".quimera")).unwrap();
    fs::write(
        wt.ruta().join(ARCHIVO_AVANCE),
        r#"{"paso_actual":1,"terminados":[0],"supuestos":["Dejé 5 capítulos."]}"#,
    )
    .unwrap();

    fs::write(wt.ruta().join(crate::relevo_fase::ARCHIVO), "Relevo privado").unwrap();

    // La evidencia del auditor ignora .quimera/avance.json y solo captura src/mapa.ts.
    let alcance = vec!["src/mapa.ts".into()];
    let (snapshot, diffs) = SnapshotAuditoria::capturar(wt.ruta(), &base, &alcance)
        .expect(".quimera/avance.json no debe violar el alcance del auditor");
    assert_eq!(diffs.len(), 1);
    assert_eq!(diffs[0].path, "src/mapa.ts");
    assert!(
        !diffs
            .iter()
            .any(|d| d.path.contains(".quimera") || d.path.contains("avance.json")),
        "la evidencia del auditor jamás debe incluir .quimera/avance.json"
    );

    // Actualizar .quimera/avance.json después de la captura no altera el snapshot auditado.
    fs::write(
        wt.ruta().join(ARCHIVO_AVANCE),
        r#"{"paso_actual":2,"terminados":[0,1],"supuestos":["Actualizado"]}"#,
    )
    .unwrap();
    let diffs_exigidos = snapshot
        .exigir(wt.ruta(), &alcance)
        .expect("actualizar .quimera/avance.json no debe invalidar la auditoría");
    assert_eq!(diffs_exigidos.len(), 1);
    assert_eq!(diffs_exigidos[0].path, "src/mapa.ts");

    // El commit auditado de la fase tampoco incluye .quimera/avance.json.
    let commit_sha = wt
        .confirmar_auditada("Fase de prueba con avance vivo", &snapshot.arbol)
        .expect("debe confirmar el árbol auditado excluyendo .quimera/avance.json");
    let archivos_commit = git_seguro(
        wt.ruta(),
        &["show", "--pretty=", "--name-only", &commit_sha],
    )
    .unwrap();
    let lista_commit: Vec<&str> = archivos_commit
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    assert_eq!(lista_commit, vec!["src/mapa.ts"]);

    let arbol_commit = git_seguro(
        wt.ruta(),
        &["ls-tree", "-r", "--name-only", &commit_sha],
    )
    .unwrap();
    assert!(
        !arbol_commit
            .lines()
            .any(|ruta| ruta.contains(".quimera") || ruta.contains("avance.json")),
        "el árbol del commit de la fase nunca debe contener .quimera/avance.json: {arbol_commit}"
    );

    wt.eliminar_todo(&data);
    let _ = fs::remove_dir_all(data);
    let _ = fs::remove_dir_all(repo);
}
