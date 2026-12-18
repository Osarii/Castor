use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use fiber_rs::evidence::{EvidenciaCorrida, ReciboInvocacion};
use fiber_rs::mission::ManifiestoMision;
use fiber_rs::objetivos::*;
use fiber_rs::objetivos_store::{ObjetivosStore, StorePorOperacion};
use fiber_rs::runner::EjecutorMision;
use fiber_rs::safe_git::{git_seguro, head_sha, inicializar_repo_desechable};
use serde_json::json;
use uuid::Uuid;

pub const PROYECTO: &str = "proyecto-fases";

pub struct Entorno {
    pub data: PathBuf,
    pub repo: PathBuf,
    pub base: String,
}

impl Entorno {
    pub fn nuevo() -> Self {
        let raiz = std::env::temp_dir().join(format!("quimera-fases-{}", Uuid::new_v4()));
        let repo = raiz.join("repo");
        inicializar_repo_desechable(&repo).unwrap();
        std::fs::write(repo.join("LEEME.md"), "base\n").unwrap();
        git_seguro(&repo, &["add", "-A"]).unwrap();
        git_seguro(&repo, &["commit", "-m", "base con archivos"]).unwrap();
        let base = head_sha(&repo).unwrap();
        Self { data: raiz.join("data"), repo, base }
    }

    pub fn store(&self) -> StorePorOperacion { StorePorOperacion::nuevo(self.data.clone()) }

    pub fn manifiesto(&self, id: &str, alcance: &str) -> serde_json::Value {
        json!({
            "schema":"orchestor.mission/v1",
            "project":{"id":PROYECTO,"repo":self.repo.to_string_lossy(),"base_commit":self.base,"test_command":"true"},
            "objective":id,
            "assignments":[{"id":"a","agent":"codex","write_scope":[alcance]}],
            "authorized_files":[alcance],
            "budget":{"max_provider_invocations":3,"max_repairs":0}
        })
    }

    pub fn tarea(&self, id: &str, alcance: &str, depende_de: &[&str]) -> TareaInput {
        TareaInput {
            id: id.into(), criterio: id.into(), depende_de: depende_de.iter().map(|d| d.to_string()).collect(),
            revision_manual: false, archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto: self.manifiesto(id, alcance) }],
        }
    }

    /// Crea y autoriza un objetivo no supervisado con el límite de fases indicado.
    pub fn objetivo(&self, limite: u8, tareas: Vec<TareaInput>) -> String {
        let id = Uuid::new_v4().to_string();
        let o = NuevoObjetivo {
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, solicitud_id: id.clone(), titulo: "fases".into(),
            politica: Politica { modo: Modo::AutonomoControlado, concurrencia_maxima_fases: limite, max_invocaciones: Some(90), ..Default::default() },
            tareas,
        }.construir();
        let mut store = self.store();
        store.crear(&o).unwrap();
        store.cambiar(&o.id, "autorizar", &mut |obj| { obj.pausado = false; Ok(()) }).unwrap();
        o.id
    }

    pub fn rama_existe(&self, rama: &str) -> bool {
        git_seguro(&self.repo, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{rama}")]).is_ok()
    }

    pub fn tarea_de(&self, objetivo: &str, tid: &str) -> Tarea {
        self.store().obtener(objetivo).unwrap().tareas.into_iter().find(|t| t.entrada.id == tid).unwrap()
    }
}

/// Ejecutor falso: escribe el archivo autorizado dentro del repo que recibe (el worktree de la fase).
#[derive(Default)]
pub struct EjecutorFases {
    pub turnos: Mutex<Vec<(String, Vec<String>)>>,
    pub activos: AtomicUsize,
    pub maximo: AtomicUsize,
    pub repos: Mutex<Vec<String>>,
    /// Objetivos (texto) cuya misión espera a ser cancelada y termina como CANCELLED.
    pub esperar_cancelacion: Mutex<HashSet<String>>,
    /// Objetivos cuya misión espera a que `liberar` sea true.
    pub esperar_liberacion: Mutex<HashSet<String>>,
    pub liberar: AtomicBool,
    pub fallar: Mutex<HashSet<String>>,
    pub pausa_ms: u64,
    /// Cada misión espera (hasta 30 s) a que se alcance la cita de concurrencia.
    pub cita: usize,
}

impl EjecutorFases {
    pub fn con_pausa(ms: u64) -> Arc<Self> { Arc::new(Self { pausa_ms: ms, ..Default::default() }) }

    pub fn con_cita(n: usize) -> Arc<Self> { Arc::new(Self { cita: n, ..Default::default() }) }

    pub fn esperar_activos(&self, n: usize) {
        let limite = Instant::now() + Duration::from_secs(10);
        while self.activos.load(Ordering::SeqCst) < n {
            assert!(Instant::now() < limite, "las fases no llegaron a correr a la vez");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl EjecutorMision for EjecutorFases {
    fn ejecutar(&self, run_id: &str, project_id: &str, objetivo: &str, _c: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        Ok(evidencia(run_id, project_id, objetivo, "VERIFIED", &[]))
    }

    fn ejecutar_manifiesto(&self, m: &ManifiestoMision, run_id: &str, cancelado: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        self.turnos.lock().unwrap().push((m.objective.clone(), m.turno.notas.clone()));
        let ahora = self.activos.fetch_add(1, Ordering::SeqCst) + 1;
        self.maximo.fetch_max(ahora, Ordering::SeqCst);
        self.repos.lock().unwrap().push(m.project.repo.clone());
        let mut archivo = m.authorized_files[0].clone();
        if archivo.ends_with('/') { archivo.push_str("modulo.rs"); }
        let destino = Path::new(&m.project.repo).join(&archivo);
        std::fs::create_dir_all(destino.parent().unwrap()).unwrap();
        std::fs::write(&destino, format!("contenido de {}\n", m.objective)).unwrap();
        std::thread::sleep(Duration::from_millis(self.pausa_ms));
        let tope = Instant::now() + Duration::from_secs(30);
        while self.maximo.load(Ordering::SeqCst) < self.cita && Instant::now() < tope {
            std::thread::sleep(Duration::from_millis(10));
        }
        let cancelable = self.esperar_cancelacion.lock().unwrap().contains(&m.objective);
        let liberable = self.esperar_liberacion.lock().unwrap().contains(&m.objective);
        let mut cancelada = false;
        let limite = Instant::now() + Duration::from_secs(20);
        while (cancelable || (liberable && !self.liberar.load(Ordering::SeqCst))) && Instant::now() < limite {
            if cancelable && cancelado.load(Ordering::SeqCst) { cancelada = true; break; }
            std::thread::sleep(Duration::from_millis(10));
        }
        self.activos.fetch_sub(1, Ordering::SeqCst);
        let estado = if cancelada { "CANCELLED" } else if self.fallar.lock().unwrap().contains(&m.objective) { "FAILED" } else { "VERIFIED" };
        Ok(evidencia(run_id, &m.project.id, &m.objective, estado, &[archivo]))
    }
}

pub fn evidencia(run_id: &str, proyecto: &str, objetivo: &str, estado: &str, archivos: &[String]) -> EvidenciaCorrida {
    EvidenciaCorrida {
        file_diffs: vec![], before_capture_id: None, after_capture_id: None,
        run_id: run_id.into(), project_id: proyecto.into(), mode: "mission".into(), status: estado.into(),
        objective: objetivo.into(), changed_files: archivos.to_vec(), provider_invocations: 3,
        receipts: vec![ReciboInvocacion {
            rtk_tokens_ahorrados: None,
            contexto_codex: None,
            agent: "codex".into(), role: "implementer".into(), executable: "codex".into(), exit_code: 0,
            termination: "CONFIRMED".into(), start_ms: Some(0), end_ms: Some(1),
            uso: None, modelo: None, costo_api: None, fecha_ms: None,
        }],
        audit_verdict: Some(if estado == "VERIFIED" { "PASS" } else { "REPAIR" }.into()),
        error: None, reason: None, extra: json!({}),
    }
}
