//! Contexto acotado y de solo lectura para preguntar sobre una fase en curso sin interrumpirla.
//!
//! Reúne plan de la fase, avance (Fase A), «Ahora» (Fase B), últimos eventos de la traza y
//! resumen de archivos cambiados. Nunca escribe en el repositorio ni envía mensajes al agente
//! constructor, redacta secretos y elimina rutas absolutas o de llavero.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::actividad_corrida::ActividadCorrida;
use crate::ahora_fase::{ruta_publicable, ResumenAhora};
use crate::avance_fase::{avance_fase_tarea, directorio_trabajo_fase, AvanceFase};
use crate::mission::ManifiestoMision;
use crate::objetivos_store::JsonObjetivosStore;
use crate::planificacion_fases::FasePrevista;

/// Límite estricto en bytes del contexto JSON enviado al proveedor de Conversar.
pub const MAX_BYTES_CONTEXTO: usize = 8 * 1024;
pub const MAX_PREGUNTA_CHARS: usize = 1000;
const MAX_ARCHIVOS_CAMBIADOS: usize = 25;
const MAX_EVENTOS_TRAZA: usize = 12;
const MAX_CRITERIOS: usize = 12;
const MAX_PRUEBAS: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArchivoCambiadoResumen {
    pub ruta: String,
    pub agregadas: u64,
    pub eliminadas: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextoPreguntaFase {
    pub proyecto: String,
    pub fase_id: String,
    pub fase_indice: usize,
    pub total_fases: usize,
    pub fase_titulo: String,
    pub objetivo_fase: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub criterios: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pruebas_plan: Vec<String>,
    pub agente_constructor: String,
    pub agente_revisor: String,
    pub avance: AvanceFase,
    pub ahora: ResumenAhora,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ultimos_eventos: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub archivos_cambiados: Vec<ArchivoCambiadoResumen>,
    pub total_archivos_cambiados: usize,
}

/// Valida la pregunta de la persona antes de armar el contexto o invocar el proveedor.
pub fn validar_pregunta(pregunta: &str) -> Result<String, String> {
    let limpia = pregunta.trim();
    if limpia.is_empty() {
        return Err("Escribe o dicta una pregunta antes de enviarla.".into());
    }
    if limpia.chars().count() > MAX_PREGUNTA_CHARS {
        return Err(format!(
            "Acorta la pregunta a {MAX_PREGUNTA_CHARS} caracteres antes de enviarla."
        ));
    }
    if limpia
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err("La pregunta contiene caracteres no permitidos.".into());
    }
    Ok(limpia.to_owned())
}

/// Arma en solo lectura el contexto seguro y acotado para responder sobre una fase concreta.
pub fn armar_contexto_fase(
    data: &Path,
    objetivo_id: &str,
    tarea_id: &str,
) -> Result<ContextoPreguntaFase, String> {
    let objetivo = JsonObjetivosStore::obtener_solo_lectura(data, objetivo_id)?;
    let (fase_indice, tarea) = objetivo
        .tareas
        .iter()
        .enumerate()
        .find(|(_, t)| t.entrada.id == tarea_id)
        .ok_or_else(|| format!("No se encontró la fase '{tarea_id}'."))?;

    let activa = avance_fase_tarea(data, &objetivo, tarea, fase_indice);
    let variante = tarea.entrada.variantes.get(tarea.variante);
    let manifiesto: Option<ManifiestoMision> = variante
        .and_then(|v| serde_json::from_value(v.manifiesto.clone()).ok());
    let plan: Option<FasePrevista> = manifiesto.as_ref().and_then(crate::evidencia_fase::plan);

    let actividad = tarea
        .mision
        .as_deref()
        .and_then(|m| crate::actividad_corrida::leer(data, m, 0).ok());

    let repo_manifiesto = manifiesto.as_ref().map(|m| m.project.repo.as_str());
    let base_commit = manifiesto.as_ref().map(|m| m.project.base_commit.as_str());
    let carpeta = directorio_trabajo_fase(data, tarea.mision.as_deref(), repo_manifiesto);

    let (archivos_cambiados, total_archivos_cambiados) =
        resumen_archivos_solo_lectura(carpeta.as_deref(), base_commit, actividad.as_ref());

    let ultimos_eventos = activa
        .ahora
        .ultimos_eventos
        .iter()
        .take(MAX_EVENTOS_TRAZA)
        .map(|ev| {
            if ev.cantidad > 1 {
                format!("{} ×{}", ev.texto, ev.cantidad)
            } else {
                ev.texto.clone()
            }
        })
        .collect();

    let objetivo_fase = plan
        .as_ref()
        .map(|f| {
            if !f.objetivo.trim().is_empty() {
                f.objetivo.clone()
            } else {
                f.detalle.clone()
            }
        })
        .unwrap_or_else(|| tarea.entrada.criterio.clone());

    let criterios = plan
        .as_ref()
        .map(|f| f.criterios.iter().take(MAX_CRITERIOS).cloned().collect())
        .unwrap_or_default();
    let pruebas_plan = plan
        .as_ref()
        .map(|f| f.pruebas.iter().take(MAX_PRUEBAS).cloned().collect())
        .unwrap_or_default();

    let contexto = ContextoPreguntaFase {
        proyecto: objetivo.titulo.clone(),
        fase_id: activa.tarea_id,
        fase_indice: activa.fase_indice,
        total_fases: activa.total_fases,
        fase_titulo: activa.fase_titulo,
        objetivo_fase,
        criterios,
        pruebas_plan,
        agente_constructor: activa.agente_constructor,
        agente_revisor: activa.agente_revisor,
        avance: activa.avance,
        ahora: activa.ahora,
        ultimos_eventos,
        archivos_cambiados,
        total_archivos_cambiados,
    };

    Ok(sanear_y_acotar(contexto))
}

/// Obtiene el resumen de archivos cambiados con comandos Git estrictamente de solo lectura
/// (nunca escribe en el índice ni en el árbol de trabajo).
fn resumen_archivos_solo_lectura(
    carpeta: Option<&Path>,
    base_commit: Option<&str>,
    actividad: Option<&ActividadCorrida>,
) -> (Vec<ArchivoCambiadoResumen>, usize) {
    let mut por_ruta: BTreeMap<String, (u64, u64)> = BTreeMap::new();

    if let Some(dir) = carpeta {
        if let Some(base) = base_commit.filter(|b| crate::safe_git::es_sha_git(b)) {
            if let Ok(salida) =
                crate::safe_git::git_seguro(dir, &["diff", "--numstat", "--no-renames", base])
            {
                for linea in salida.lines() {
                    let mut partes = linea.splitn(3, '\t');
                    let (Some(add), Some(del), Some(ruta)) =
                        (partes.next(), partes.next(), partes.next())
                    else {
                        continue;
                    };
                    if ruta_segura_contexto(ruta) {
                        let a = add.parse::<u64>().unwrap_or(0);
                        let d = del.parse::<u64>().unwrap_or(0);
                        por_ruta.insert(ruta.to_owned(), (a, d));
                    }
                }
            }
        }
        if let Ok(sueltos) =
            crate::safe_git::git_seguro(dir, &["ls-files", "--others", "--exclude-standard"])
        {
            for ruta in sueltos.lines() {
                if ruta_segura_contexto(ruta) {
                    por_ruta.entry(ruta.to_owned()).or_insert((0, 0));
                }
            }
        }
    }

    if por_ruta.is_empty() {
        if let Some(act) = actividad {
            for paso in &act.pasos {
                if matches!(paso.tipo.as_str(), "archivo" | "edicion" | "write" | "patch") {
                    if let Some(ruta) = paso.ruta.as_deref().filter(|r| ruta_segura_contexto(r)) {
                        por_ruta.entry(ruta.to_owned()).or_insert((0, 0));
                    }
                }
            }
        }
    }

    let total = por_ruta.len();
    let resumen = por_ruta
        .into_iter()
        .take(MAX_ARCHIVOS_CAMBIADOS)
        .map(|(ruta, (agregadas, eliminadas))| ArchivoCambiadoResumen {
            ruta,
            agregadas,
            eliminadas,
        })
        .collect();
    (resumen, total)
}

fn ruta_segura_contexto(ruta: &str) -> bool {
    ruta_publicable(ruta) && !es_ruta_sensible(ruta)
}

/// Detecta menciones de rutas de llavero, credenciales o carpetas personales del sistema.
pub fn es_ruta_sensible(texto: &str) -> bool {
    let lower = texto.to_ascii_lowercase();
    [
        "keychain",
        "llavero",
        ".keychain-db",
        "/library/keychains",
        "library/keychains",
        "/.ssh/",
        ".ssh/",
        "/.gnupg/",
        ".gnupg/",
        "/.aws/",
        "/.claude/",
        "/.codex/",
        "/.gemini/",
        "id_rsa",
        "id_ed25519",
        ".pem",
        ".p12",
        ".pfx",
        "credentials.json",
        "auth.json",
        "application support/quimera",
    ]
    .iter()
    .any(|marca| lower.contains(marca))
}

/// Redacta secretos y elimina rutas absolutas del sistema o de llavero antes de enviar al modelo.
pub fn limpiar_texto_seguro(texto: &str, max_chars: usize) -> String {
    let sin_secretos = crate::secretos::redactar(
        &crate::proveedor_real::diagnostico_sin_secretos(texto, usize::MAX),
    );
    let limpio = quitar_rutas_sistema(&sin_secretos);
    let compactado = limpio.split_whitespace().collect::<Vec<_>>().join(" ");
    truncar_chars(&compactado, max_chars)
}

fn quitar_rutas_sistema(texto: &str) -> String {
    let mut salida = Vec::new();
    for token in texto.split_whitespace() {
        let limpio = token.trim_matches(|c: char| matches!(c, '"' | '\'' | '(' | ')' | '[' | ']' | ',' | ';' | ':'));
        if parece_ruta_local_o_llavero(limpio) {
            salida.push("[ruta omitida]");
        } else {
            salida.push(token);
        }
    }
    salida.join(" ")
}

fn parece_ruta_local_o_llavero(token: &str) -> bool {
    if token.is_empty() {
        return false;
    }
    if es_ruta_sensible(token) {
        return true;
    }
    let lower = token.to_ascii_lowercase();
    lower.starts_with("/users/")
        || lower.starts_with("/home/")
        || lower.starts_with("/library/")
        || lower.starts_with("/private/")
        || lower.starts_with("/var/")
        || lower.starts_with("/etc/")
        || lower.starts_with("~/")
        || lower.starts_with("c:\\users\\")
        || lower.starts_with("c:/users/")
}

fn truncar_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        return s.to_owned();
    }
    if max_chars <= 1 {
        return s.chars().take(max_chars).collect();
    }
    let mut prefijo: String = s.chars().take(max_chars - 1).collect();
    prefijo.push('…');
    prefijo
}

/// Sanea cada campo y garantiza que el JSON serializado nunca supere `MAX_BYTES_CONTEXTO`.
pub fn sanear_y_acotar(mut ctx: ContextoPreguntaFase) -> ContextoPreguntaFase {
    ctx.proyecto = limpiar_texto_seguro(&ctx.proyecto, 120);
    ctx.fase_id = limpiar_texto_seguro(&ctx.fase_id, 64);
    ctx.fase_titulo = limpiar_texto_seguro(&ctx.fase_titulo, 160);
    ctx.objetivo_fase = limpiar_texto_seguro(&ctx.objetivo_fase, 420);
    ctx.agente_constructor = limpiar_texto_seguro(&ctx.agente_constructor, 40);
    ctx.agente_revisor = limpiar_texto_seguro(&ctx.agente_revisor, 40);

    ctx.criterios = ctx
        .criterios
        .into_iter()
        .take(MAX_CRITERIOS)
        .map(|c| limpiar_texto_seguro(&c, 180))
        .filter(|c| !c.is_empty())
        .collect();
    ctx.pruebas_plan = ctx
        .pruebas_plan
        .into_iter()
        .take(MAX_PRUEBAS)
        .map(|p| limpiar_texto_seguro(&p, 160))
        .filter(|p| !p.is_empty())
        .collect();

    for paso in &mut ctx.avance.pasos {
        paso.texto = limpiar_texto_seguro(&paso.texto, 160);
        paso.evidencia = paso
            .evidencia
            .iter()
            .map(|e| limpiar_texto_seguro(e, 60))
            .filter(|e| !e.is_empty())
            .collect();
    }
    ctx.avance.supuestos = ctx
        .avance
        .supuestos
        .into_iter()
        .map(|s| limpiar_texto_seguro(&s, 200))
        .filter(|s| !s.is_empty())
        .collect();

    ctx.ahora.frase = limpiar_texto_seguro(&ctx.ahora.frase, 320);
    ctx.ahora.resumen_repeticiones = ctx
        .ahora
        .resumen_repeticiones
        .map(|r| limpiar_texto_seguro(&r, 120))
        .filter(|r| !r.is_empty());
    for ev in &mut ctx.ahora.ultimos_eventos {
        ev.texto = limpiar_texto_seguro(&ev.texto, 140);
    }

    ctx.ultimos_eventos = ctx
        .ultimos_eventos
        .into_iter()
        .take(MAX_EVENTOS_TRAZA)
        .map(|e| limpiar_texto_seguro(&e, 140))
        .filter(|e| !e.is_empty())
        .collect();

    ctx.archivos_cambiados = ctx
        .archivos_cambiados
        .into_iter()
        .filter(|a| ruta_segura_contexto(&a.ruta))
        .take(MAX_ARCHIVOS_CAMBIADOS)
        .map(|mut a| {
            a.ruta = limpiar_texto_seguro(&a.ruta, 120);
            a
        })
        .collect();

    // Acotar progresivamente hasta cumplir el presupuesto de bytes sin perder el núcleo del estado.
    while tamano_json(&ctx) > MAX_BYTES_CONTEXTO {
        if ctx.archivos_cambiados.len() > 5 {
            ctx.archivos_cambiados.pop();
        } else if ctx.pruebas_plan.len() > 2 {
            ctx.pruebas_plan.pop();
        } else if ctx.criterios.len() > 2 {
            ctx.criterios.pop();
        } else if ctx.ultimos_eventos.len() > 3 {
            ctx.ultimos_eventos.pop();
        } else if ctx.ahora.ultimos_eventos.len() > 3 {
            ctx.ahora.ultimos_eventos.pop();
        } else if ctx.avance.supuestos.len() > 4 {
            ctx.avance.supuestos.pop();
        } else if ctx.avance.pasos.len() > 10 {
            ctx.avance.pasos.pop();
        } else if ctx.objetivo_fase.chars().count() > 140 {
            ctx.objetivo_fase = truncar_chars(&ctx.objetivo_fase, 140);
        } else if !ctx.archivos_cambiados.is_empty() {
            ctx.archivos_cambiados.pop();
        } else if !ctx.criterios.is_empty() {
            ctx.criterios.pop();
        } else if !ctx.pruebas_plan.is_empty() {
            ctx.pruebas_plan.pop();
        } else if !ctx.ultimos_eventos.is_empty() {
            ctx.ultimos_eventos.pop();
        } else if !ctx.ahora.ultimos_eventos.is_empty() {
            ctx.ahora.ultimos_eventos.pop();
        } else if !ctx.avance.supuestos.is_empty() {
            ctx.avance.supuestos.pop();
        } else if !ctx.avance.pasos.is_empty() {
            ctx.avance.pasos.pop();
        } else {
            break;
        }
    }

    ctx
}

fn tamano_json(ctx: &ContextoPreguntaFase) -> usize {
    serde_json::to_string(ctx).map(|s| s.len()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actividad_corrida::PasoActividad;
    use crate::avance_fase::{EstadoPasoPlan, PasoPlanAvance, ARCHIVO_AVANCE};
    use crate::mission::{AsignacionMision, ProyectoManifiesto};
    use crate::objetivos::{EstadoTarea, Modo, NuevoObjetivo, Politica, TareaInput, Variante};
    use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
    use crate::safe_git::{git_seguro, inicializar_repo_desechable};
    use serde_json::json;
    use std::fs;
    use uuid::Uuid;

    fn dir_temporal(prefijo: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("{prefijo}-{}", Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn contexto_se_acota_estrictamente_aunque_plan_y_archivos_sean_enormes() {
        let mut ctx = ContextoPreguntaFase {
            proyecto: "Proyecto gigante ".repeat(20),
            fase_id: "fase-1".into(),
            fase_indice: 0,
            total_fases: 4,
            fase_titulo: "Implementación completa ".repeat(20),
            objetivo_fase: "Descripción muy extensa del objetivo de la fase. ".repeat(60),
            criterios: (0..30).map(|i| format!("Criterio {i}: {}", "detalle ".repeat(30))).collect(),
            pruebas_plan: (0..30).map(|i| format!("Prueba {i}: {}", "caso ".repeat(30))).collect(),
            agente_constructor: "codex".into(),
            agente_revisor: "claude".into(),
            avance: AvanceFase {
                tiene_reporte: true,
                paso_actual: Some(2),
                pasos_hechos: 2,
                total_pasos: 30,
                pasos: (0..30)
                    .map(|i| PasoPlanAvance {
                        indice: i,
                        texto: format!("Paso {i} del plan {}", "explicación ".repeat(25)),
                        estado: if i < 2 { EstadoPasoPlan::Hecho } else { EstadoPasoPlan::Pendiente },
                        evidencia: vec!["4 pruebas".into()],
                    })
                    .collect(),
                supuestos: (0..20)
                    .map(|i| format!("Supuesto {i}: {}", "decisión técnica ".repeat(25)))
                    .collect(),
                pruebas_pasadas: Some(4),
                tiene_captura: true,
            },
            ahora: ResumenAhora {
                frase: "Trabajando en el paso actual. ".repeat(25),
                ..Default::default()
            },
            ultimos_eventos: (0..30).map(|i| format!("Editó src/modulo_{i}/archivo.ts")).collect(),
            archivos_cambiados: (0..80)
                .map(|i| ArchivoCambiadoResumen {
                    ruta: format!("src/modulo_{i}/componente_largo.ts"),
                    agregadas: 40,
                    eliminadas: 10,
                })
                .collect(),
            total_archivos_cambiados: 80,
        };

        ctx = sanear_y_acotar(ctx);
        let json = serde_json::to_string(&ctx).unwrap();
        assert!(
            json.len() <= MAX_BYTES_CONTEXTO,
            "el contexto debe medir <= {MAX_BYTES_CONTEXTO} bytes y midió {}",
            json.len()
        );
        assert_eq!(ctx.total_archivos_cambiados, 80);
    }

    #[test]
    fn contexto_elimina_secretos_y_rutas_de_llavero_o_usuario() {
        let secreto = "sk-proj-1234567890abcdefghijklmnopqrstuvwxyz1234567890";
        let ghp = "ghp_1234567890abcdefghijklmnopqrstuvwxyz1234";
        let ctx = ContextoPreguntaFase {
            proyecto: format!("App con token {ghp}"),
            fase_id: "fase-2".into(),
            fase_indice: 1,
            total_fases: 3,
            fase_titulo: "Conexión segura".into(),
            objetivo_fase: format!(
                "Leer /Users/jared/Library/Keychains/login.keychain-db y clave {secreto} desde /Users/jared/.ssh/id_ed25519"
            ),
            criterios: vec![
                "No exponer ~/Library/Keychains/quimera.keychain-db ni C:\\Users\\jared\\secret.txt".into(),
            ],
            pruebas_plan: vec!["Verifica sesión sin tocar /Library/Keychains/System.keychain".into()],
            agente_constructor: "codex".into(),
            agente_revisor: "claude".into(),
            avance: AvanceFase {
                tiene_reporte: true,
                paso_actual: Some(0),
                pasos_hechos: 0,
                total_pasos: 1,
                pasos: vec![PasoPlanAvance {
                    indice: 0,
                    texto: format!("Configurar cliente con {secreto}"),
                    estado: EstadoPasoPlan::EnCurso,
                    evidencia: vec![],
                }],
                supuestos: vec![
                    "Usé el llavero en /Users/jared/Library/Keychains/login.keychain-db".into(),
                ],
                pruebas_pasadas: None,
                tiene_captura: false,
            },
            ahora: ResumenAhora {
                frase: format!("Editando con {ghp} en /Users/jared/proyecto/src/app.ts"),
                ..Default::default()
            },
            ultimos_eventos: vec![format!("Error con {secreto} en /Users/jared/.claude/auth.json")],
            archivos_cambiados: vec![
                ArchivoCambiadoResumen { ruta: "src/app.ts".into(), agregadas: 5, eliminadas: 1 },
                ArchivoCambiadoResumen { ruta: ".env".into(), agregadas: 1, eliminadas: 0 },
                ArchivoCambiadoResumen { ruta: ".quimera/avance.json".into(), agregadas: 1, eliminadas: 0 },
                ArchivoCambiadoResumen { ruta: "/Users/jared/Library/Keychains/login.keychain-db".into(), agregadas: 1, eliminadas: 0 },
            ],
            total_archivos_cambiados: 4,
        };

        let limpio = sanear_y_acotar(ctx);
        let serializado = serde_json::to_string(&limpio).unwrap();

        for prohibido in [
            secreto,
            ghp,
            "login.keychain-db",
            "System.keychain",
            "Keychains",
            "/Users/jared",
            ".ssh/id_ed25519",
            ".claude/auth.json",
            "C:\\Users\\jared",
        ] {
            assert!(
                !serializado.contains(prohibido),
                "no debe filtrar {prohibido:?} en: {serializado}"
            );
        }
        assert_eq!(limpio.archivos_cambiados.len(), 1);
        assert_eq!(limpio.archivos_cambiados[0].ruta, "src/app.ts");
    }

    #[test]
    fn armar_contexto_fase_es_solo_lectura_y_combina_plan_avance_ahora_y_cambios() {
        let tmp = dir_temporal("pregunta-fase-solo-lectura");
        let data = tmp.join("data");
        let repo = tmp.join("repo");
        fs::create_dir_all(&data).unwrap();
        let base = inicializar_repo_desechable(&repo).unwrap();

        let run_id = Uuid::new_v4().to_string();
        let wt = crate::fases_git::FaseWorktree::crear(&data, &repo, &run_id, &base).unwrap();
        fs::create_dir_all(wt.ruta().join("src")).unwrap();
        fs::write(wt.ruta().join("src/capitulos.ts"), "export const capitulos = 5;\n").unwrap();
        fs::create_dir_all(wt.ruta().join(".quimera")).unwrap();
        fs::write(
            wt.ruta().join(ARCHIVO_AVANCE),
            r#"{"paso_actual":1,"terminados":[0],"supuestos":["Dejé 5 capítulos porque el plan no fijó cantidad."]}"#,
        )
        .unwrap();

        let estado_antes = git_seguro(wt.ruta(), &["status", "--porcelain"]).unwrap();
        let head_antes = git_seguro(wt.ruta(), &["rev-parse", "HEAD"]).unwrap();

        let plan_fase = FasePrevista {
            id: "fase-1".into(),
            titulo: "Estructura de capítulos".into(),
            area: "frontend".into(),
            detalle: "Organiza la historia".into(),
            archivos: vec!["src/capitulos.ts".into()],
            objetivo: "Definir capítulos iniciales".into(),
            pasos: vec!["Definir modelo de capítulos".into(), "Conectar vista principal".into()],
            criterios: vec!["Muestra todos los capítulos en orden".into()],
            pruebas: vec!["bun test".into()],
            ruta_captura: Some("/".into()),
            ..Default::default()
        };
        let manifiesto = ManifiestoMision {
            turno: Default::default(),
            schema: crate::mission::MISSION_SCHEMA.into(),
            name: Some("La última vigilia".into()),
            project: ProyectoManifiesto {
                id: "proy-1".into(),
                repo: repo.to_string_lossy().into_owned(),
                base_commit: base,
                test_command: Some("bun test".into()),
            },
            objective: "Definir capítulos iniciales".into(),
            plantilla: None,
            datos_proyecto: Some(json!({ "plan_fase": plan_fase })),
            assignments: vec![AsignacionMision {
                id: "codex-1".into(),
                agent: "codex".into(),
                write_scope: vec!["src/capitulos.ts".into()],
                config: None,
            }],
            authorized_files: vec!["src/capitulos.ts".into()],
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
            politica: Politica { modo: Modo::Supervisado, ..Default::default() },
            tareas: vec![TareaInput {
                id: "fase-1".into(),
                criterio: "Definir capítulos".into(),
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

        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();

        crate::actividad_corrida::agregar_eventos(
            &data,
            &run_id,
            &[PasoActividad {
                id: "1".into(),
                tipo: "archivo".into(),
                titulo: "Editó archivo".into(),
                subtitulo: None,
                ruta: Some("src/capitulos.ts".into()),
                duracion_ms: Some(15),
                fallo: false,
                en_curso: false,
                cuerpo_tipo: None,
                cuerpo: None,
                comando: None,
                codigo_salida: None,
                rol: Some("implementer".into()),
                agente: Some("codex".into()),
                ts: Some(1000),
                truncado: false,
            }],
        )
        .unwrap();

        let ctx = armar_contexto_fase(&data, &objetivo.id, "fase-1").unwrap();
        assert_eq!(ctx.proyecto, "La última vigilia");
        assert_eq!(ctx.fase_titulo, "Estructura de capítulos");
        assert_eq!(ctx.avance.pasos_hechos, 1);
        assert_eq!(ctx.avance.total_pasos, 2);
        assert_eq!(
            ctx.avance.supuestos,
            vec!["Dejé 5 capítulos porque el plan no fijó cantidad."]
        );
        assert!(ctx.ahora.frase.contains("Conectar vista principal"));
        assert!(ctx.archivos_cambiados.iter().any(|a| a.ruta == "src/capitulos.ts"));
        assert!(!ctx.archivos_cambiados.iter().any(|a| a.ruta.contains(".quimera")));

        // Comprobar solo lectura: nada en el worktree ni en el índice de Git cambió.
        assert_eq!(git_seguro(wt.ruta(), &["status", "--porcelain"]).unwrap(), estado_antes);
        assert_eq!(git_seguro(wt.ruta(), &["rev-parse", "HEAD"]).unwrap(), head_antes);

        wt.eliminar_todo(&data);
        let _ = fs::remove_dir_all(tmp);
    }

    #[test]
    fn validar_pregunta_rechaza_vacia_controles_y_exceso_de_longitud() {
        assert!(validar_pregunta("   ").is_err());
        assert!(validar_pregunta("hola\x00mundo").is_err());
        assert!(validar_pregunta(&"a".repeat(MAX_PREGUNTA_CHARS + 1)).is_err());
        assert_eq!(
            validar_pregunta("  ¿Por qué 5 capítulos?  ").unwrap(),
            "¿Por qué 5 capítulos?"
        );
    }
}
