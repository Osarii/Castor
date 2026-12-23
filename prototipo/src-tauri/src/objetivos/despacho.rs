//! Despacho y reanudación de objetivos persistentes desde Tauri.
use fiber_rs::autonomia::paso_objetivo;
use fiber_rs::evidence::EvidenciaCorrida;
use fiber_rs::misiones_activas::MisionesActivas;
use fiber_rs::mission::ManifiestoMision;
use fiber_rs::objetivos_store::{ObjetivosStore, StorePorOperacion};
use fiber_rs::runner::EjecutorMision;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};

static MISIONES: OnceLock<Arc<MisionesActivas>> = OnceLock::new();
static OBJETIVOS_ACTIVOS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

pub(crate) fn misiones() -> &'static MisionesActivas {
    MISIONES.get_or_init(|| Arc::new(MisionesActivas::nueva(1))).as_ref()
}

fn activos() -> &'static Mutex<HashSet<String>> {
    OBJETIVOS_ACTIVOS.get_or_init(|| Mutex::new(HashSet::new()))
}

pub(crate) fn fijar_concurrencia_global(maximo: usize) { misiones().fijar_limite(maximo); }

pub(crate) struct EjecutorPorManifiesto {
    data_dir: PathBuf,
}

impl EjecutorPorManifiesto {
    pub(crate) fn nuevo(data_dir: PathBuf) -> Self { Self { data_dir } }

    pub(crate) fn entorno(&self) -> HashMap<String, String> {
        fiber_rs::despacho_real::entorno_base(&self.data_dir, false)
    }
}

impl EjecutorMision for EjecutorPorManifiesto {
    fn destrabador_disponible(&self) -> bool { !crate::prueba_ui::activa() }
    fn diagnosticar_bloqueo(&self, m: &ManifiestoMision, config: &fiber_rs::destrabador::Configuracion,
        entrada: &Value, run: &str, cuentas: &[Option<String>; 3]) -> Result<fiber_rs::destrabador::Propuesta, String> {
        let mut entorno = self.entorno();
        fiber_rs::despacho_real::aplicar_cuentas(&mut entorno, cuentas.each_ref().map(|c| c.as_deref()));
        fiber_rs::agents::diagnosticar_bloqueo(m, config, entrada, &entorno, &self.data_dir, run)
    }

    fn ejecutar_manifiesto_con_cuenta(&self, manifiesto: &ManifiestoMision, run_id: &str, cancelar: &Arc<AtomicBool>, cuentas: [Option<&str>; 3], _: &Path) -> Result<EvidenciaCorrida, String> {
        if crate::prueba_ui::activa() {
            return Err("El despacho de fases está desactivado en el modo de prueba de interfaz".into());
        }
        let mut entorno = self.entorno();
        fiber_rs::despacho_real::aplicar_cuentas(&mut entorno, cuentas);
        crate::dependencias::pruebas::ejecutar_fase(manifiesto, run_id, cancelar, &entorno, &self.data_dir)
    }

    fn ejecutar(&self, _: &str, _: &str, _: &str, _: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        Err("El despacho persistente requiere manifiesto validado".into())
    }

    fn ejecutar_manifiesto(&self, manifiesto: &ManifiestoMision, run_id: &str, cancelar: &Arc<AtomicBool>) -> Result<EvidenciaCorrida, String> {
        self.ejecutar_manifiesto_con_cuenta(manifiesto, run_id, cancelar, [None; 3], &self.data_dir)
    }
}

/// Activa un trabajador por objetivo; también se usa tras la recuperación al arrancar.
pub fn despertar(data: PathBuf, id: String) -> Result<(), String> {
    if crate::prueba_ui::activa() {
        return Err("El trabajador de objetivos está desactivado en el modo de prueba de interfaz".into());
    }
    {
        let mut activos = activos().lock().unwrap_or_else(|e| e.into_inner());
        if !activos.insert(id.clone()) {
            return Ok(());
        }
    }
    let id_hilo = id.clone();
    let lanzamiento = std::thread::Builder::new().name("quimera-objetivo-autorizado".into()).spawn(move || {
        con_rescate(&data, &id_hilo, || trabajar(&data, &id_hilo));
    });
    if let Err(e) = lanzamiento {
        activos().lock().unwrap_or_else(|p| p.into_inner()).remove(&id);
        return Err(format!("No se pudo iniciar trabajador autorizado: {e}"));
    }
    Ok(())
}

/// Un error interno del trabajador no puede dejar el proyecto «trabajando» hasta reiniciar la app.
fn con_rescate(data: &Path, id: &str, trabajo: impl FnOnce()) {
    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(trabajo)).is_ok() { return; }
    let _turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = StorePorOperacion::nuevo(data.to_owned());
    detener_por_error(&mut store, data, id, "error interno del motor. El trabajo guardado se conserva");
}

/// Recupera lo que quedó en curso, pausa el objetivo con el motivo y suelta al trabajador.
fn detener_por_error(store: &mut dyn ObjetivosStore, data: &Path, id: &str, error: &str) {
    if let Err(e) = fiber_rs::objetivo_reinicio::recuperar_objetivo(store, data, id)
        .and_then(|()| fiber_rs::fases_reconciliar::reconciliar_objetivo(store, data, id)) {
        log::warn!("No se pudo recuperar el objetivo {id}: {e}");
    }
    pausar_sin_despacho(store, id, Some(&format!("Despacho detenido: {error}")));
    activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
}

fn trabajar(data: &Path, id: &str) {
    let misiones = misiones();
    let mut store = crate::dependencias::fases::Store::nuevo(data.to_owned());
    let ejecutor = EjecutorPorManifiesto::nuevo(data.to_owned());
    if let Ok(objetivo) = store.obtener(id) {
        if !objetivo.pausado && !objetivo.cancelado && !objetivo.vencido {
            if let Err(e) = crate::dependencias::fases::despues_de_integrar(&mut store, data, &objetivo, true) {
                pausar_sin_despacho(&mut store, id, Some(&e));
            }
        }
    }
    let mut hubo_despacho = false;
    let mut pasos = 0;
    while pasos < 100 {
        if let Err(e) = fiber_rs::destrabador::procesar(&mut store, &ejecutor, data, misiones, id) {
            log::warn!("Destrabador: {e}");
        }
        let turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        let objetivo = match store.obtener(id) {
            Ok(o) => o,
            Err(_) => {
                activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
                return;
            }
        };
        if objetivo.estado() == fiber_rs::objetivos::EstadoObjetivo::Verificado {
            drop(turno);
            if cerrar_proyecto(data, misiones, &objetivo) { pasos += 1; continue; }
            activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
            return;
        }
        if objetivo.pausado || objetivo.cancelado || objetivo.vencido {
            activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
            return;
        }
        if let Err(e) = crate::dependencias::fases::comprobar_herramientas(data, &objetivo) {
            pausar_sin_despacho(&mut store, id, Some(&e));
            activos().lock().unwrap_or_else(|p| p.into_inner()).remove(id);
            return;
        }
        drop(turno);
        match paso_objetivo(&mut store, &ejecutor, data, misiones, id) {
            Ok(true) => {
                hubo_despacho = true;
                pasos += 1;
            }
            Ok(false) => {
                if fiber_rs::destrabador::procesar(&mut store, &ejecutor, data, misiones, id).unwrap_or(false) {
                    pasos += 1;
                    continue;
                }
                let turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
                let actual = store.obtener(id);
                if actual.as_ref().is_ok_and(|o| o.estado() == fiber_rs::objetivos::EstadoObjetivo::Verificado) {
                    drop(turno);
                    if actual.is_ok_and(|o| cerrar_proyecto(data, misiones, &o)) { pasos += 1; continue; }
                    activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
                    return;
                }
                // Una respuesta llegada durante el último paso no puede perder su despertar.
                if actual.as_ref().is_ok_and(|o| o.tareas.iter().zip(&objetivo.tareas)
                    .any(|(a, b)| a.estado != b.estado && a.estado == fiber_rs::objetivos::EstadoTarea::Pendiente)) { continue; }
                if actual.as_ref().is_ok_and(|o| !o.pausado && !o.cancelado && !o.vencido
                    && o.ejecucion_automatica()
                    && (fiber_rs::fases_integracion::tiene_integracion_pendiente(o)
                        || (!o.tareas.iter().any(|t| t.estado == fiber_rs::objetivos::EstadoTarea::Bloqueada)
                            && (0..o.tareas.len()).any(|i| o.lista(i))))) {
                    drop(turno);
                    std::thread::sleep(std::time::Duration::from_secs(2));
                    continue;
                }
                let aviso = if let Some(aviso) = actual.as_ref().ok().and_then(aviso_auditoria_incompleta) {
                    Some(aviso)
                } else if objetivo.ejecucion_automatica() {
                    Some("El despacho se detuvo. Consulta el motivo de las fases pendientes o bloqueadas.")
                } else { aviso_sin_despacho(hubo_despacho) };
                if !actual.is_ok_and(|o| o.fallo_por_presupuesto()
                    || o.tareas.iter().any(|t| t.agoto_por_pruebas() || t.esperando_cuota())) {
                    pausar_sin_despacho(&mut store, id, aviso);
                }
                activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
                return;
            }
            Err(e) => {
                let _turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
                detener_por_error(&mut store, data, id, &e);
                return;
            }
        }
    }
    let _turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
    pausar_sin_despacho(&mut store, id, Some("Despacho detenido tras alcanzar el límite de 100 tareas por autorización."));
    activos().lock().unwrap_or_else(|e| e.into_inner()).remove(id);
}

fn cerrar_proyecto(data: &Path, misiones: &MisionesActivas, o: &fiber_rs::objetivos::Objetivo) -> bool {
    use fiber_rs::cierre_proyecto as cierre;
    if !cierre::pendiente(data, o) { return false; }
    let proyecto = o.tareas.first().and_then(|t| t.entrada.variantes.get(t.variante))
        .and_then(|v| v.manifiesto.pointer("/project/id")).and_then(Value::as_str).unwrap_or(&o.id);
    let run = uuid::Uuid::new_v4().to_string();
    let Ok(reserva) = misiones.reservar_en_almacen(proyecto, data, &run) else { return false; };
    if let Err(error) = cierre::ejecutar_verificado(data, o, &run, &reserva.cancelar, |proyecto, pasos, progreso| {
        crate::cierre_proyecto::tomar_recorrido(data, proyecto, pasos, &reserva.cancelar, progreso)
    }) {
        log::warn!("No se pudo guardar el cierre del objetivo {}: {error}", o.id);
    }
    let Ok(Some(c)) = cierre::leer(data, &o.id) else { return false; };
    let invocaciones = c.invocaciones();
    if invocaciones <= o.invocaciones_cierre && c.error_recorrido.is_none() { return false; }
    let _turno = super::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
    let mut store = StorePorOperacion::nuevo(data.to_owned());
    let mut agregada = false;
    if let Err(error) = super::reintentar_si_bloqueado(|| store.cambiar(&o.id, "resultado_cierre", &mut |actual| {
        actual.conciliar_uso_cierre(invocaciones.max(actual.invocaciones_cierre));
        if let (Some(error), Some(commit)) = (&c.error_recorrido, &c.commit) {
            agregada = cierre::agregar_reparacion(actual, commit, error)?;
        }
        Ok(())
    })) {
        log::warn!("No se pudo guardar el resultado del cierre {}: {error}", o.id);
    }
    agregada
}

pub(super) fn despertar_cierre(data: &Path, id: &str) {
    use fiber_rs::objetivos_store::JsonObjetivosStore;
    if JsonObjetivosStore::obtener_solo_lectura(data, id).is_ok_and(|o| fiber_rs::cierre_proyecto::pendiente(data, &o)) {
        if let Err(error) = despertar(data.to_owned(), id.to_owned()) {
            log::warn!("No se pudo iniciar el cierre del objetivo {id}: {error}");
        }
    }
}

fn aviso_sin_despacho(hubo_despacho: bool) -> Option<&'static str> {
    (!hubo_despacho).then_some("No había una tarea despachable o el proyecto estaba ocupado; confirme de nuevo tras revisar el estado.")
}

fn aviso_auditoria_incompleta(objetivo: &fiber_rs::objetivos::Objetivo) -> Option<&'static str> {
    objetivo.tareas.iter().any(|t| t.estado == fiber_rs::objetivos::EstadoTarea::AuditoriaIncompleta)
        .then_some("Hay una fase con auditoría incompleta. Pulsa «Volver a auditar» en esa fase para continuar.")
}

fn pausar_sin_despacho(store: &mut dyn ObjetivosStore, id: &str, motivo: Option<&str>) {
    let _ = store.cambiar(id, "despacho_detenido", &mut |objetivo| {
        if !objetivo.cancelado && !objetivo.pausado {
            objetivo.pausado = true;
            if let Some(motivo) = motivo.filter(|m| objetivo.avisos.len() < 100 && !objetivo.avisos.iter().any(|a| a == m)) {
                objetivo.avisos.push(motivo.to_string());
            }
        }
        Ok(())
    });
}

/// Selecciona objetivos con ejecución o integración pendiente tras recuperar el almacén.
pub(super) fn pendiente_al_arrancar(o: &fiber_rs::objetivos::Objetivo) -> bool {
    if o.pausado || o.cancelado || o.vencido { return false; }
    let mut candidato = o.clone();
    candidato.desbloquear_plan_automatico();
    (0..candidato.tareas.len()).any(|i| candidato.lista(i))
        || (o.ejecucion_automatica() && fiber_rs::fases_integracion::tiene_integracion_pendiente(o))
}

pub struct VigilanteCuotas(std::sync::mpsc::Sender<()>);
impl Drop for VigilanteCuotas {
    fn drop(&mut self) { let _ = self.0.send(()); }
}

/// Revisa periódicamente las fases en espera por cuota y las despacha al llegar su hora.
pub fn iniciar_vigilante_cuotas(data_dir: PathBuf) -> std::io::Result<VigilanteCuotas> {
    let (fin, esperar) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("quimera-cuotas-timer".into())
        .stack_size(256 * 1024)
        .spawn(move || {
            while matches!(
                esperar.recv_timeout(std::time::Duration::from_secs(15)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                let Ok(objetivos) = fiber_rs::objetivos_store::JsonObjetivosStore::listar_solo_lectura(&data_dir) else {
                    continue;
                };
                for o in objetivos {
                    if fiber_rs::cierre_proyecto::pendiente(&data_dir, &o) {
                        let _ = despertar(data_dir.clone(), o.id.clone());
                        continue;
                    }
                    if o.pausado || o.cancelado || o.vencido || trabajando(&o.id) {
                        continue;
                    }
                    let lista_por_cuota = o.tareas.iter().enumerate().any(|(i, t)| t.esperando_cuota() && o.lista(i));
                    if lista_por_cuota {
                        if let Err(e) = despertar(data_dir.clone(), o.id.clone()) {
                            log::warn!("No se pudo despertar el objetivo {} tras espera de cuota: {e}", o.id);
                        }
                    }
                }
            }
        })?;
    Ok(VigilanteCuotas(fin))
}

/// Indica si el objetivo tiene un trabajador vivo en este proceso.
pub fn trabajando(id: &str) -> bool {
    activos().lock().unwrap_or_else(|e| e.into_inner()).contains(id)
}

/// Devuelve a espera de decisión las fases marcadas en curso que no tienen trabajador vivo.
pub fn recuperar_interrumpida(data: &Path, id: &str) -> Result<(), String> {
    if trabajando(id) { return Err("La fase sigue trabajando; no hace falta recuperarla.".into()); }
    let mut store = StorePorOperacion::nuevo(data.to_path_buf());
    recuperar_con_reservas(misiones(), data, &mut store, id)
}

/// Comprueba el ejecutor real antes de cambiar `pausado`; no ejecuta agentes.
#[cfg(test)]
pub fn prevalidar(data: &Path, id: &str) -> Result<(), String> {
    prevalidar_inicio(data, id, false)
}

pub fn prevalidar_inicio(data: &Path, id: &str, plan_aprobado: bool) -> Result<(), String> {
    let mut store = StorePorOperacion::nuevo(data.to_path_buf());
    let mut objetivo = store.obtener(id)?;
    if !trabajando(id) && objetivo.tareas.iter().any(|t| t.estado == fiber_rs::objetivos::EstadoTarea::EnCurso) {
        recuperar_con_reservas(misiones(), data, &mut store, id)?;
        objetivo = store.obtener(id)?;
    }
    if objetivo.tareas.iter().any(|t| t.estado == fiber_rs::objetivos::EstadoTarea::Bloqueada)
        && !(objetivo.ejecucion_automatica() && fiber_rs::fases_integracion::tiene_integracion_pendiente(&objetivo)) {
        return Err("La ejecución anterior quedó incierta; revisa el estado de la fase antes de reanudar.".into());
    }
    objetivo = crate::dependencias::fases::despues_de_integrar(&mut store, data, &objetivo, false)?;
    let repos: std::collections::BTreeSet<_> = objetivo.tareas.iter()
        .filter_map(|t| t.entrada.variantes.get(t.variante)?.manifiesto.pointer("/project/repo")?.as_str().map(str::to_owned)).collect();
    for repo in repos {
        objetivo = crate::dependencias::fases::actualizar_base(&mut store, data, &objetivo, Path::new(&repo))?;
    }
    let mut entorno = EjecutorPorManifiesto::nuevo(data.to_path_buf()).entorno();
    fiber_rs::despacho_real::aplicar_cuentas(&mut entorno, [objetivo.cuenta_codex.as_deref(), objetivo.cuenta_claude.as_deref(), objetivo.cuenta_agy.as_deref()]);
    let mut candidato = objetivo.clone();
    if plan_aprobado { candidato.autorizar_plan_inicial()?; }
    fiber_rs::objetivo_reinicio::migrar_fallos_pruebas(&mut candidato);
    candidato.desbloquear_plan_automatico();
    candidato.pausado = false;

    let en_copias = fiber_rs::autonomia::usa_copias_de_fase(&candidato, misiones());
    for (i, tarea) in candidato.tareas.iter().enumerate() {
        if candidato.lista(i) {
            let variante = tarea.entrada.variantes.get(tarea.variante)
                .ok_or("Variante de misión inválida")?;
            let mut manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido: {e}"))?;
            manifiesto.turno.preparacion_automatica = objetivo.ejecucion_automatica();
            fiber_rs::mission::validar_manifiesto(&manifiesto)?;
            crate::dependencias::pruebas::plan_aprobado(Path::new(&manifiesto.project.repo), &manifiesto.project.base_commit, data)?;
            if en_copias && tarea.checkpoint.is_some() {
                fiber_rs::agents::prevalidar_fase_guardada(manifiesto, &entorno)?;
            } else {
                fiber_rs::agents::ejecutor_desde_env(manifiesto, &entorno)?;
            }
        }
    }
    if !(0..candidato.tareas.len()).any(|i| candidato.lista(i)) {
        if !(objetivo.ejecucion_automatica() && fiber_rs::fases_integracion::tiene_integracion_pendiente(&candidato)) {
            if let Some(aviso) = aviso_auditoria_incompleta(&candidato) { return Err(aviso.into()); }
        }
        if !objetivo.ejecucion_automatica() {
            return Err("No hay una tarea lista para despachar; revise aprobaciones, dependencias y horario antes de continuar.".into());
        }
    }
    Ok(())
}

fn recuperar_con_reservas(misiones: &MisionesActivas, data: &Path, store: &mut StorePorOperacion, id: &str) -> Result<(), String> {
    let objetivo = store.obtener(id)?;
    let mut proyectos = std::collections::BTreeSet::new();
    for tarea in &objetivo.tareas {
        let variante = tarea.entrada.variantes.get(tarea.variante).ok_or("Variante de misión inválida")?;
        let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
            .map_err(|e| format!("Manifiesto inválido: {e}"))?;
        fiber_rs::mission::validar_manifiesto(&manifiesto)?;
        proyectos.insert(manifiesto.project.id);
    }
    for proyecto in proyectos {
        let _reserva = misiones.reservar_recuperacion_en_almacen(&proyecto, data, &uuid::Uuid::new_v4().to_string())
            .map_err(|e| format!("No se puede continuar: otra misión o un bloqueo pendiente impide recuperación segura ({e})"))?;
        fiber_rs::objetivo_reinicio::recuperar_proyecto(store, data, id, &proyecto)?;
    }
    fiber_rs::fases_reconciliar::reconciliar_objetivo(store, data, id)
}

/// Cancela solo la fase `tarea` del objetivo `id`: señala su token y el despacho elimina su worktree.
pub fn cancelar_fase(data: &Path, datos: &Value) -> Result<Value, String> {
    cancelar_fase_en(misiones(), data, datos)
}

fn cancelar_fase_en(misiones: &MisionesActivas, data: &Path, datos: &Value) -> Result<Value, String> {
    let id = datos.get("id").and_then(Value::as_str).ok_or("Falta parámetro 'id'")?;
    let tid = datos.get("tarea").and_then(Value::as_str).ok_or("Falta parámetro 'tarea'")?;
    if datos.get("reanudar") == Some(&Value::Bool(true)) {
        if datos.get("confirmado") != Some(&Value::Bool(true)) { return Err("Reanudar requiere confirmación explícita".into()); }
        return fiber_rs::despacho_real::solicitar_reanudacion(misiones, data, id, tid);
    }
    fiber_rs::despacho_real::cancelar_fase_activa(misiones, data, id, tid)
}

pub fn cancelar_misiones_del_objetivo(objetivo: &Value) {
    let misiones = misiones();
    if let Some(tareas) = objetivo.get("tareas").and_then(Value::as_array) {
        for tarea in tareas {
            if let Some(id) = tarea.get("mision").and_then(Value::as_str) {
                misiones.cancelar(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fiber_rs::objetivos::{Modo, NuevoObjetivo, Politica};

    #[test]
    fn un_error_interno_del_trabajador_pausa_el_proyecto_y_lo_suelta() {
        let data = std::env::temp_dir().join(format!("quimera-rescate-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&data).unwrap();
        let mut objetivo = NuevoObjetivo { solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "prueba".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, politica: Politica::default(), tareas: vec![] }.construir();
        objetivo.pausado = false;
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();
        activos().lock().unwrap_or_else(|e| e.into_inner()).insert(objetivo.id.clone());
        let (carpeta, id) = (data.clone(), objetivo.id.clone());
        let _ = std::thread::spawn(move || con_rescate(&carpeta, &id, || panic!("fallo simulado"))).join();
        assert!(!trabajando(&objetivo.id));
        let guardado = store.obtener(&objetivo.id).unwrap();
        assert!(guardado.pausado && guardado.avisos.iter().any(|a| a.contains("error interno")), "{:?}", guardado.avisos);
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn recuperacion_reserva_el_proyecto_real_y_no_un_centinela_global() {
        use fiber_rs::objetivos::{TareaInput, Variante};
        let data = std::env::temp_dir().join(format!("quimera-reserva-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&data).unwrap();
        let manifiesto = serde_json::json!({
            "schema":"orchestor.mission/v1", "project":{"id":"b", "repo":data.join("repo"), "base_commit":"a".repeat(40), "test_command":"true"},
            "objective":"prueba", "assignments":[{"id":"a", "agent":"codex", "write_scope":["src/a.rs"]}],
            "authorized_files":["src/a.rs"], "budget":{"max_provider_invocations":3,"max_repairs":0}
        });
        let tarea = TareaInput { id: "t".into(), criterio: "prueba".into(), depende_de: vec![], revision_manual: false,
            archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto }] };
        let objetivo = NuevoObjetivo { solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "prueba".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, politica: Politica::default(),
            tareas: vec![tarea.clone(), TareaInput { id: "t2".into(), ..tarea }] }.construir();
        let misiones = MisionesActivas::nueva(2);
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();
        let _a = misiones.reservar_en_almacen("a", &data, "run-a").unwrap();
        recuperar_con_reservas(&misiones, &data, &mut store, &objetivo.id).unwrap();
        // También con concurrencia 1 ocupada por otro proyecto, recuperar "b" no debe bloquearse.
        let misiones_uno = MisionesActivas::nueva(1);
        let _a1 = misiones_uno.reservar_en_almacen("a-uno", &data, "run-a1").unwrap();
        recuperar_con_reservas(&misiones_uno, &data, &mut store, &objetivo.id).unwrap();
        drop(_a1);
        let otra_instancia = MisionesActivas::nueva(2);
        let b = otra_instancia.reservar_en_almacen("b", &data, "run-b").unwrap();
        assert!(recuperar_con_reservas(&misiones, &data, &mut store, &objetivo.id).is_err());
        assert!(misiones.disponible("b"));
        drop(b);
        assert!(recuperar_con_reservas(&misiones, &data, &mut store, &objetivo.id).is_ok());
        drop(_a);
        store.cambiar(&objetivo.id, "otro_proyecto", &mut |o| {
            o.tareas[1].entrada.variantes[0].manifiesto["project"]["id"] = "c".into();
            for tarea in &mut o.tareas { tarea.estado = fiber_rs::objetivos::EstadoTarea::EnCurso; }
            Ok(())
        }).unwrap();
        let c = otra_instancia.reservar_en_almacen("c", &data, "run-c").unwrap();
        assert!(recuperar_con_reservas(&MisionesActivas::nueva(1), &data, &mut store, &objetivo.id).is_err());
        let parcial = store.obtener(&objetivo.id).unwrap();
        assert_eq!(parcial.tareas[0].estado, fiber_rs::objetivos::EstadoTarea::EsperandoAprobacion);
        assert_eq!(parcial.tareas[1].estado, fiber_rs::objetivos::EstadoTarea::EnCurso);
        drop(c);
        recuperar_con_reservas(&MisionesActivas::nueva(1), &data, &mut store, &objetivo.id).unwrap();
        assert!(store.obtener(&objetivo.id).unwrap().tareas.iter()
            .all(|t| t.estado == fiber_rs::objetivos::EstadoTarea::EsperandoAprobacion));
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn preflight_no_arranca_y_sin_despacho_vuelve_a_pausa() {
        let data = std::env::temp_dir().join(format!("quimera-despacho-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let objetivo = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: id.clone(), titulo: "Prueba sin agente".into(),
            politica: Politica {
                permisos: None,
                modo: Modo::Supervisado, intentos_por_agente: 1, intentos_totales: 1,
                sustituciones: 0, estancamiento: 1, ventanas_utc: vec![],
                vence_en: None, max_invocaciones: Some(1), max_fases_por_corrida: None, concurrencia_maxima_fases: 1, repartir_cuentas: false, destrabador: Default::default(),
            },
            tareas: vec![],
        }.construir();
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&objetivo).unwrap();
        assert!(prevalidar(&data, &id).is_err());
        assert!(store.obtener(&id).unwrap().pausado);
        store.cambiar(&id, "continuar_prueba", &mut |o| { o.pausado = false; Ok(()) }).unwrap();
        despertar(data.clone(), id.clone()).unwrap();
        for _ in 0..50 {
            if store.obtener(&id).unwrap().pausado { break; }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let final_obj = store.obtener(&id).unwrap();
        assert!(final_obj.pausado);
        assert!(final_obj.avisos.iter().any(|a| a.contains("No había una tarea despachable")));
        store.cambiar(&id, "continuar_prueba", &mut |o| { o.pausado = false; o.avisos.clear(); Ok(()) }).unwrap();
        pausar_sin_despacho(&mut store, &id, aviso_sin_despacho(true));
        let final_obj = store.obtener(&id).unwrap();
        assert!(final_obj.pausado);
        assert!(final_obj.avisos.is_empty());
        let _ = std::fs::remove_dir_all(data);
    }

    #[test]
    fn la_comprobacion_previa_no_frena_trabajo_guardado_porque_main_avanzo() {
        use fiber_rs::{objetivos::CheckpointTarea, permisos::ModoPermisos, safe_git::{git_seguro, inicializar_repo_desechable}};
        let raiz = std::env::temp_dir().join(format!("quimera-previa-{}", uuid::Uuid::new_v4()));
        let (repo, data) = (raiz.join("repo"), raiz.join("data"));
        let base = inicializar_repo_desechable(&repo).unwrap();
        let entrada: NuevoObjetivo = serde_json::from_value(serde_json::json!({"solicitud_id":uuid::Uuid::new_v4(),"titulo":"App",
            "politica":Politica { permisos: Some(ModoPermisos::Completo), modo: Modo::AutonomoControlado, ..Default::default() },
            "tareas":[{"id":"fase","criterio":"fase","variantes":[{"agente":"codex","manifiesto":{"schema":"orchestor.mission/v1",
                "objective":"fase","project":{"id":"p","repo":repo,"base_commit":base},"authorized_files":["a.txt"],
                "assignments":[{"id":"a","agent":"codex","write_scope":["a.txt"]}],
                "datos_proyecto":{"plan_fase":{"id":"fase","titulo":"fase","area":"otro","archivos":["a.txt"],"pruebas":["Comprueba"]}}}}]}]})).unwrap();
        let mut o = entrada.construir();
        o.tareas[0].checkpoint = Some(CheckpointTarea { run_id: uuid::Uuid::new_v4().to_string(), base_commit: base,
            base_rama: None, archivos_tocados: vec!["a.txt".into()] });
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&o).unwrap();
        // El resultado depende de los agentes instalados en esta máquina; aquí solo importa la base.
        let error = |data: &Path| prevalidar(data, &o.id).err().unwrap_or_default();
        git_seguro(&repo, &["commit", "--allow-empty", "-m", "avance"]).unwrap();
        let adelantado = error(&data);
        assert!(!adelantado.contains("cambió"), "{adelantado}");
        git_seguro(&repo, &["checkout", "--orphan", "otra"]).unwrap();
        git_seguro(&repo, &["commit", "--allow-empty", "-m", "aparte"]).unwrap();
        assert!(error(&data).contains("La base cambió"));
        store.cambiar(&o.id, "sin_checkpoint", &mut |o| { o.tareas[0].checkpoint = None; Ok(()) }).unwrap();
        assert!(error(&data).contains("El repositorio cambió"));
        std::fs::remove_dir_all(raiz).unwrap();
    }

    #[test]
    fn auditoria_incompleta_indica_reauditar_y_el_despacho_no_repite_avisos() {
        use fiber_rs::objetivos::{EstadoTarea, TareaInput};
        let data = std::env::temp_dir().join(format!("quimera-aviso-{}", uuid::Uuid::new_v4()));
        let mut o = NuevoObjetivo {
            solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Auditoría incompleta".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
            politica: Politica { permisos: Some(fiber_rs::permisos::ModoPermisos::Estricto), ..Default::default() },
            tareas: vec![TareaInput {
                id: "fase-1".into(), criterio: "Archivo verificado".into(), depende_de: vec![],
                variantes: vec![], revision_manual: true, archivos_aceptacion: vec![],
                prueba_aceptacion: None, cuenta: None,
            }],
        }.construir();
        o.tareas[0].estado = EstadoTarea::AuditoriaIncompleta;
        let mut store = StorePorOperacion::nuevo(data.clone());
        store.crear(&o).unwrap();
        let aviso = prevalidar(&data, &o.id).unwrap_err();
        assert!(aviso.contains("«Volver a auditar»"), "{aviso}");
        for _ in 0..3 {
            store.cambiar(&o.id, "continuar_prueba", &mut |actual| { actual.pausado = false; Ok(()) }).unwrap();
            pausar_sin_despacho(&mut store, &o.id, Some(&aviso));
        }
        assert_eq!(store.obtener(&o.id).unwrap().avisos, vec![aviso]);
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn al_arrancar_selecciona_integracion_pendiente_aunque_no_haya_fases_para_despachar() {
        use fiber_rs::objetivos::{EstadoTarea, TareaInput};
        use fiber_rs::permisos::ModoPermisos;
        let mut o = NuevoObjetivo {
            solicitud_id: uuid::Uuid::new_v4().to_string(), titulo: "Integración pendiente".into(),
            cuenta_codex: None, cuenta_claude: None, cuenta_agy: None,
            politica: Politica { permisos: Some(ModoPermisos::Estricto), ..Default::default() },
            tareas: vec![TareaInput {
                id: "fase-1".into(), criterio: "Archivo verificado".into(), depende_de: vec![],
                variantes: vec![], revision_manual: true, archivos_aceptacion: vec![],
                prueba_aceptacion: None, cuenta: None,
            }],
        }.construir();
        o.tareas[0].estado = EstadoTarea::Verificada;
        o.tareas[0].rama_fase = Some("castor/fase/candidata".into());
        assert!(!pendiente_al_arrancar(&o));
        o.pausado = false;
        assert!(!o.lista(0));
        assert!(pendiente_al_arrancar(&o));
        o.tareas[0].rama_fase = None;
        assert!(!pendiente_al_arrancar(&o));
    }

    #[test]
    fn cancelar_fase_senala_solo_el_token_de_esa_fase() {
        use fiber_rs::objetivos::{EstadoTarea, TareaInput, Variante};
        let data = std::env::temp_dir().join(format!("quimera-cancelar-fase-{}", uuid::Uuid::new_v4()));
        let id = uuid::Uuid::new_v4().to_string();
        let tarea = |tid: &str| TareaInput { id: tid.into(), criterio: tid.into(), depende_de: vec![], revision_manual: false,
            archivos_aceptacion: vec![], prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto: Value::Null }] };
        let mut objetivo = NuevoObjetivo { cuenta_codex: None, cuenta_claude: None, cuenta_agy: None, solicitud_id: id.clone(),
            titulo: "dos fases".into(), politica: Politica::default(), tareas: vec![tarea("a"), tarea("b")] }.construir();
        let (run_a, run_b) = (uuid::Uuid::new_v4().to_string(), uuid::Uuid::new_v4().to_string());
        for (t, run) in objetivo.tareas.iter_mut().zip([&run_a, &run_b]) { t.estado = EstadoTarea::EnCurso; t.mision = Some(run.clone()); }
        StorePorOperacion::nuevo(data.clone()).crear(&objetivo).unwrap();
        let misiones = MisionesActivas::nueva(4);
        let (ra, rb) = (misiones.reservar_fase("p", &run_a).unwrap(), misiones.reservar_fase("p", &run_b).unwrap());
        let r = cancelar_fase_en(&misiones, &data, &serde_json::json!({"id": id, "tarea": "a"})).unwrap();
        assert_eq!(r["cancelada"], true);
        assert!(ra.cancelar.load(std::sync::atomic::Ordering::SeqCst));
        assert!(!rb.cancelar.load(std::sync::atomic::Ordering::SeqCst));
        assert!(cancelar_fase_en(&misiones, &data, &serde_json::json!({"id": id, "tarea": "zzz"})).is_err());
        drop((ra, rb));
        let _ = std::fs::remove_dir_all(data);
    }
}
