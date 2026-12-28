//! Compuerta de integración de fases concurrentes (`confirmar_integracion`).
//!
//! Integra la rama `castor/fase/<run_id>` de una fase verificada en la rama actual del
//! repositorio. Es serial para todo el proceso: nunca hay dos integraciones a la vez. Como cada
//! integración mueve la base, un conflicto con una fase ya integrada se detecta aquí (el merge
//! falla y se aborta sin dejar rastro) y los manifiestos sin trabajo conservado (sin empezar,
//! cancelados o fallidos) se actualizan a la nueva base y se revalidan.

use std::path::Path;
use std::sync::Mutex;

use serde_json::Value;

use crate::mission::{validar_manifiesto, ManifiestoMision};
use crate::objetivos::{EstadoTarea, Objetivo, Tarea};
use crate::objetivos_store::{ObjetivosStore, StorePorOperacion};
use crate::safe_git::{
    archivos_seguidos_modificados, comprobar_bloqueo_host, git_seguro, git_seguro_bytes_con_indice,
    head_sha, merge_base,
};

static INTEGRACION: Mutex<()> = Mutex::new(());
const CAMBIOS_LOCALES: &str = "INTEGRACION_CAMBIOS_LOCALES:";
const DESTINO_CAMBIO: &str = "INTEGRACION_DESTINO_CAMBIO:";
const BLOQUEO_BASE_ANTIGUO: &str = "BLOQUEO: integre la rama de la dependencia con confirmar_integracion";

pub(crate) fn bloqueo_base_legado(motivo: &str) -> bool {
    motivo.starts_with(BLOQUEO_BASE_ANTIGUO)
        || motivo.starts_with("BLOQUEO: confirme una base Git que incluya las dependencias")
}

#[cfg(test)]
std::thread_local! {
    pub(crate) static ESPERA_INTEGRACION_US: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn pendiente_de_integrar(o: &Objetivo, tid: &str) -> bool {
    o.tareas.iter().any(|t| {
        t.entrada.id == tid && t.estado == EstadoTarea::Verificada && t.rama_fase.is_some() && t.integrada_en.is_none()
    })
}

/// `true` si `tarea` es una fase verificada con rama propia que espera su integración.
pub fn es_integracion_de_fase(store: &dyn ObjetivosStore, objetivo_id: &str, tid: &str) -> bool {
    store.obtener(objetivo_id).is_ok_and(|o| pendiente_de_integrar(&o, tid))
}

pub fn tiene_integracion_pendiente(o: &Objetivo) -> bool {
    o.tareas.iter().any(|t| pendiente_de_integrar(o, &t.entrada.id))
}

pub(crate) fn integrar_pendientes(store: &mut dyn ObjetivosStore, data: &Path, o: &Objetivo) -> Result<(), String> {
    if !o.ejecucion_automatica() || o.pausado || o.cancelado || o.vencido { return Ok(()); }
    for t in o.tareas.iter().filter(|t| pendiente_de_integrar(o, &t.entrada.id)) {
        let tid = &t.entrada.id;
        let Err(error) = integrar(store, data, &o.id, tid, None, true) else { continue };
        if error.starts_with("STORE_LOCKED:") { continue; }
        if error.starts_with("CONFLICTO_INTEGRACION:")
            && t.mision.as_deref().is_some_and(|run| crate::fase_silencio::retomada_con_base_atrasada(data, run)) {
            // Lo que ya se había rescatado una vez no se descarta solo: decide la persona.
            let aviso = format!("Fase '{tid}': terminó y se verificó, pero choca con cambios que el proyecto recibió mientras tanto. Su trabajo sigue en la rama {}. Únela a mano y reanuda el proyecto, o reejecuta la fase. {error}",
                t.rama_fase.as_deref().unwrap_or_default());
            store.cambiar(&o.id, "integracion_automatica_en_conflicto", &mut |obj| {
                if obj.cancelado || !pendiente_de_integrar(obj, tid) { return Ok(()); }
                obj.pausado = true;
                if obj.avisos.len() < 100 && !obj.avisos.contains(&aviso) { obj.avisos.push(aviso.clone()); }
                Ok(())
            })?;
            return Ok(());
        }
        let (motivo, bloqueada) = if error.starts_with("CONFLICTO_INTEGRACION:") {
            match reejecutar(store, data, &o.id, tid, Reejecucion::ConflictoAutomatico, None, None) {
                Ok(_) => continue,
                Err(e) => (format!("BLOQUEO: {e}. {error}"), true),
            }
        } else if [CAMBIOS_LOCALES, DESTINO_CAMBIO, "ORCH_GIT_HOST_LOCKED:"].iter().any(|prefijo| error.starts_with(prefijo)) {
            (error, false)
        } else {
            (format!("BLOQUEO: no se pudo integrar la fase. {error}"), true)
        };
        if t.motivo == motivo { continue; }
        store.cambiar(&o.id, "integracion_automatica_pendiente", &mut |obj| {
            if obj.pausado || obj.cancelado || obj.vencido || !obj.ejecucion_automatica()
                || !pendiente_de_integrar(obj, tid) { return Ok(()); }
            let tarea = obj.tareas.iter_mut().find(|t| &t.entrada.id == tid).ok_or("Tarea desconocida")?;
            tarea.motivo = motivo.clone();
            if bloqueada { tarea.estado = EstadoTarea::Bloqueada; }
            Ok(())
        })?;
    }
    Ok(())
}

/// Integra la rama de la fase `tid`. Devuelve el objetivo actualizado.
pub fn integrar_fase(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str) -> Result<Objetivo, String> {
    integrar_fase_revisada(store, data, objetivo_id, tid, None)
}

/// La aprobación humana solo vale para el candidato, base y resultados vistos.
pub(crate) fn integrar_fase_revisada(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str, aprobacion: Option<&Value>) -> Result<Objetivo, String> {
    integrar(store, data, objetivo_id, tid, aprobacion, false)
}

fn aviso_local(motivo: &str, rutas: &[String], automatico: bool, solucion: &str) -> String {
    let mensaje = format!("{motivo} ({}). {solucion}", rutas.join(", "));
    if automatico {
        format!("{CAMBIOS_LOCALES} {mensaje} La integración se reintentará automáticamente.")
    } else {
        mensaje
    }
}

/// Lo que regenera una herramienta fuera del `alcance` no impide fusionar: si la rama lo toca, Git se niega.
fn comprobar_cambios_seguidos(repo: &Path, automatico: bool, alcance: &[String]) -> Result<(), String> {
    let mut rutas = archivos_seguidos_modificados(repo)?;
    rutas.retain(|r| !crate::generados::omitible(repo, r, alcance));
    if rutas.is_empty() {
        return Ok(());
    }
    Err(aviso_local("Hay cambios sin confirmar en archivos con seguimiento", &rutas, automatico,
        "Guarda esos cambios para continuar."))
}

fn aviso_choque_con_sueltos(rutas: &[String], automatico: bool) -> String {
    aviso_local("La fase choca con archivos sin seguimiento", rutas, automatico,
        "Resuelve el choque con esas rutas para continuar.")
}

fn rutas_en_choque(repo: &Path, destino: &str, tip: &str) -> Result<Vec<String>, String> {
    // Sin exclusiones: Git también debe proteger las rutas ignoradas, incluidas las de herramientas.
    let sueltos = git_seguro_bytes_con_indice(repo, &["ls-files", "--others", "--directory", "--no-empty-directory", "-z"], None)?;
    if sueltos.is_empty() {
        return Ok(vec![]);
    }
    let base = merge_base(repo, destino, tip)?;
    let cambios = git_seguro_bytes_con_indice(repo, &[
        "diff", "--name-only", "--no-renames", "--diff-filter=d", "-z", &base, tip, "--",
    ], None)?;
    let sueltos: Vec<_> = sueltos.split(|&byte| byte == 0).filter(|ruta| !ruta.is_empty())
        .map(|ruta| ruta.strip_suffix(b"/").unwrap_or(ruta)).collect();
    let dentro = |ruta: &[u8], carpeta: &[u8]| {
        ruta.strip_prefix(carpeta).is_some_and(|resto| resto.starts_with(b"/"))
    };
    Ok(cambios.split(|&byte| byte == 0).filter(|ruta| !ruta.is_empty()).filter(|ruta| {
        sueltos.iter().any(|suelto| ruta == suelto || dentro(ruta, suelto) || dentro(suelto, ruta))
    }).map(|ruta| String::from_utf8_lossy(ruta).into_owned()).collect())
}

fn integrar(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str, aprobacion: Option<&Value>, automatico: bool) -> Result<Objetivo, String> {
    let _cerebro = crate::cerebro::ambito(Some(data));
    #[cfg(test)]
    let antes = std::time::Instant::now();
    let _turno = INTEGRACION.lock().unwrap_or_else(|e| e.into_inner());
    #[cfg(test)]
    ESPERA_INTEGRACION_US.set(antes.elapsed().as_micros() as u64);
    let o = store.obtener(objetivo_id)?;
    if o.cancelado || o.vencido {
        return Err("Objetivo cancelado o vencido".into());
    }
    if automatico && (o.pausado || !o.ejecucion_automatica()) {
        return Err("Integración automática detenida".into());
    }
    if !pendiente_de_integrar(&o, tid) {
        return Err(format!("La tarea '{tid}' no es una fase verificada pendiente de integrar"));
    }
    let tarea = o.tareas.iter().find(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
    let rama = tarea.rama_fase.clone().unwrap_or_default();
    let repo_txt = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| v.manifiesto.pointer("/project/repo")).and_then(Value::as_str)
        .ok_or("Falta repo en el manifiesto")?.to_string();
    let repo = Path::new(&repo_txt);
    let alcance: Vec<String> = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| serde_json::from_value(v.manifiesto["authorized_files"].clone()).ok())
        .unwrap_or_else(|| vec!["**".into()]);

    comprobar_bloqueo_host(repo)?;
    let destino = git_seguro(repo, &["symbolic-ref", "--quiet", "--short", "HEAD"])
        .map_err(|_| "El repositorio está en HEAD desacoplado; cambie a una rama antes de integrar".to_string())?;
    let base_destino = head_sha(repo)?;
    comprobar_cambios_seguidos(repo, automatico, &alcance)?;
    let tip = git_seguro(repo, &["rev-parse", "--verify", &format!("refs/heads/{rama}^{{commit}}")])
        .map_err(|_| format!("La rama {rama} de la fase ya no existe"))?;
    if automatico && tarea.commit_fase.is_none() {
        return Err(format!("La fase no tiene un commit verificado registrado para {rama}"));
    }
    if tarea.commit_fase.as_deref().is_some_and(|c| c != tip) {
        return Err(format!("La rama {rama} cambió después de verificarse; no se integra"));
    }
    if automatico {
        for anterior in o.tareas.iter().filter(|t| tarea.entrada.depende_de.contains(&t.entrada.id)) {
            if let Some(base) = anterior.integrada_en.as_deref() {
                if !crate::safe_git::es_ancestro(repo, base, &base_destino)? {
                    return Err(format!("La rama {destino} no contiene la integración de {}", anterior.entrada.id));
                }
            }
        }
    }

    let variante = tarea.entrada.variantes.get(tarea.variante).ok_or_else(|| {
        format!(
            "MODULOS_MANIFIESTO: variante {} no disponible para la tarea '{tid}'",
            tarea.variante
        )
    })?;
    let manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
        .map_err(|e| format!("MODULOS_MANIFIESTO: {e}"))?;
    let t = crate::contratos::motor::tarea(&manifiesto, repo, tid, vec![]);
    if let Some(aprobacion) = aprobacion {
        let informe = crate::cerebro::veredicto::evaluar(data, t, &tip, &o.id, o.revision_plan, &manifiesto.project.id)?;
        informe.validar(aprobacion)?;
        if head_sha(repo)? != informe.destino || crate::secretos::redactar(&git_seguro(repo, &["symbolic-ref", "--quiet", "HEAD"])?) != informe.rama_destino
            || git_seguro(repo, &["rev-parse", "--verify", &format!("refs/heads/{rama}^{{commit}}")])? != tip {
            return Err("CEREBRO_VEREDICTO_CAMBIO: la base o el candidato cambiaron durante la comprobación; vuelve a revisar.".into());
        }
    } else {
        let contexto = crate::contratos::motor::ContextoModulo {
            proyecto_id: Some(manifiesto.project.id.clone()), datos_dir: Some(data.into()),
        };
        crate::contratos::motor::con_contexto(Some(contexto), || {
            crate::contratos::motor::comprobar_integracion(t, &tip)
        })?;
    }

    comprobar_cambios_seguidos(repo, automatico, &alcance)?;
    let choques = rutas_en_choque(repo, &base_destino, &tip)?;
    if !choques.is_empty() {
        return Err(aviso_choque_con_sueltos(&choques, automatico));
    }
    if head_sha(repo)? != base_destino || git_seguro(repo, &["symbolic-ref", "--quiet", "--short", "HEAD"])? != destino {
        return Err(format!("{DESTINO_CAMBIO} La rama o el HEAD de destino cambiaron durante la comprobación de integración"));
    }
    if automatico {
        let actual = store.obtener(objetivo_id)?;
        if actual.pausado || actual.cancelado || actual.vencido || !actual.ejecucion_automatica()
            || !pendiente_de_integrar(&actual, tid) {
            return Err("Integración automática detenida".into());
        }
    }
    crate::live_projects::importacion::comprobar_rama(repo)?;
    if git_seguro(repo, &["rev-parse", "--verify", "MERGE_HEAD"]).is_ok() {
        return Err("El repositorio tiene una fusión pendiente. Termínala antes de integrar la fase.".into());
    }
    let mensaje = format!("Integra la fase {tid} ({rama})");
    let fusion = git_seguro(repo, &["-c", "user.name=Quimera Fiber", "-c", "user.email=fiber@local.invalid",
        "merge", "--no-ff", "--no-overwrite-ignore", "--no-autostash", "-m", &mensaje, &tip]);
    if let Err(e) = fusion {
        // Git escribe el conflicto en stdout: se anotan los archivos antes de abortar.
        let choques = git_seguro(repo, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
        let choques = choques.lines().collect::<Vec<_>>().join(", ");
        if git_seguro(repo, &["rev-parse", "--verify", "MERGE_HEAD"]).is_ok_and(|head| head == tip) {
            git_seguro(repo, &["merge", "--abort"]).map_err(|e| format!("No se pudo abortar la integración: {e}"))?;
        } else if !choques.is_empty() {
            return Err("La operación de fusión cambió mientras se comprobaba el conflicto".into());
        }
        if choques.is_empty() {
            let rutas: Vec<_> = [
                "untracked working tree files would be overwritten by merge:\n",
                "untracked working tree files would be removed by merge:\n",
                "Updating the following directories would lose untracked files in them:\n",
            ].into_iter().filter_map(|encabezado| e.split_once(encabezado).map(|(_, detalle)| detalle))
                .flat_map(|detalle| detalle.lines().map_while(|linea| linea.strip_prefix('\t')))
                .map(str::to_owned).collect();
            if !rutas.is_empty() {
                return Err(aviso_choque_con_sueltos(&rutas, automatico));
            }
            comprobar_cambios_seguidos(repo, automatico, &["**".into()])?;
            return Err(e);
        }
        let motivo = format!("CONFLICTO_INTEGRACION: la rama {rama} no se integra limpiamente: conflicto en {choques}");
        let m = motivo.clone();
        store.cambiar(objetivo_id, "conflicto_integracion", &mut |obj| {
            if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) { t.motivo = m.clone(); }
            Ok(())
        })?;
        return Err(motivo);
    }
    let nueva_base = head_sha(repo)?;

    let actualizado = store.cambiar(objetivo_id, "integracion_fase", &mut |obj| {
        let i = obj.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
        obj.tareas[i].integrada_en = Some(nueva_base.clone());
        obj.tareas[i].rama_integracion = Some(destino.clone());
        obj.tareas[i].rama_fase = None;
        obj.tareas[i].motivo = format!("Fase integrada; la base vigente es {nueva_base}");
        let integradas: Vec<String> = obj.tareas.iter().filter(|t| t.integrada_en.is_some() || (t.estado == EstadoTarea::Verificada && t.rama_fase.is_none())).map(|t| t.entrada.id.clone()).collect();
        // Todo lo que no conserva trabajo sobre la base vieja (sin empezar, cancelado o fallido) pasa a
        // la nueva: un reintento serial exige que la base sea el HEAD actual.
        let automatica = obj.ejecucion_automatica();
        for t in obj.tareas.iter_mut().filter(|t| t.checkpoint.is_none() && t.rama_fase.is_none()
            && matches!(t.estado, EstadoTarea::Pendiente | EstadoTarea::EsperandoAprobacion | EstadoTarea::Fallida))
        {
            let mismo_proyecto = |v: &crate::objetivos::Variante| {
                v.manifiesto.pointer("/project/repo").and_then(Value::as_str) == Some(repo_txt.as_str())
                    && v.manifiesto.pointer("/project/id").and_then(Value::as_str) == Some(manifiesto.project.id.as_str())
            };
            if !t.entrada.variantes.get(t.variante).is_some_and(&mismo_proyecto) { continue; }
            let mut invalido = None;
            for v in t.entrada.variantes.iter_mut().filter(|v| mismo_proyecto(v)) {
                v.manifiesto["project"]["base_commit"] = Value::String(nueva_base.clone());
                let valido = serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone())
                    .map_err(|e| e.to_string()).and_then(|m| validar_manifiesto(&m));
                if let Err(e) = valido { invalido = Some(e); }
            }
            if t.base_integrada.is_some() { t.base_integrada = Some(nueva_base.clone()); }
            if let Some(e) = invalido {
                if t.estado == EstadoTarea::Pendiente { t.estado = EstadoTarea::EsperandoAprobacion; }
                t.motivo = format!("BLOQUEO: el manifiesto no es válido contra la nueva base {nueva_base}: {e}");
            } else if !t.entrada.depende_de.is_empty()
                && t.entrada.depende_de.iter().all(|d| integradas.contains(d))
            {
                t.base_integrada = Some(nueva_base.clone());
                if automatica && t.estado == EstadoTarea::EsperandoAprobacion
                    && bloqueo_base_legado(&t.motivo) {
                    t.estado = EstadoTarea::Pendiente;
                }
                if t.estado == EstadoTarea::Pendiente {
                    t.motivo = format!("Base Git integrada por la compuerta: {nueva_base}");
                }
                t.intento_aprobado = false;
            }
        }
        obj.revision_plan += 1;
        Ok(())
    })?;

    match crate::fases_git::listar_fases(data).into_iter().find(|f| f.rama == rama) {
        Some(fase) => fase.eliminar_todo(data),
        None => { let _ = git_seguro(repo, &["branch", "-D", &rama]); }
    }
    Ok(actualizado)
}

/// Acciones de la compuerta que abren el almacén solo por operación: integrar tarda (merge y
/// limpieza) y las fases en curso deben poder guardar su resultado mientras tanto. Devuelve `None`
/// si la acción no es de una fase con rama (la atiende el flujo general).
pub fn comando_de_fase(data: &Path, accion: &str, datos: &Value) -> Option<Result<Value, String>> {
    if !matches!(accion, "confirmar_integracion" | "reejecutar_fase" | "reintentar_fase") {
        return None;
    }
    let mut store = StorePorOperacion::nuevo(data.to_path_buf());
    let (id, tid) = (datos.get("id").and_then(Value::as_str), datos.get("tarea").and_then(Value::as_str));
    let resultado = if accion != "confirmar_integracion" {
        match (id, tid) {
            _ if datos.get("confirmado") != Some(&Value::Bool(true)) =>
                Err("Continuar puede usar cuota. Empezar de cero descarta el trabajo guardado. Requiere \"confirmado\": true".into()),
            (Some(id), Some(tid)) if accion == "reintentar_fase" => {
                crate::objetivo_alcance::AjusteIntento::leer(datos).and_then(|ajuste| {
                    let tipo = if datos["empezar_de_cero"] == true { Reejecucion::Fallo } else { Reejecucion::FalloConCandidato };
                    reejecutar(&mut store, data, id, tid, tipo, ajuste, None)
                })
            },
            (Some(id), Some(tid)) => reejecutar_fase(&mut store, data, id, tid),
            _ => Err("Faltan los parámetros 'id' y 'tarea'".into()),
        }
    } else {
        let (id, tid) = (id?, tid?);
        if !es_integracion_de_fase(&store, id, tid) {
            return None;
        }
        integrar_fase(&mut store, data, id, tid)
    };
    Some(resultado.and_then(|o| serde_json::to_value(&o).map_err(|e| format!("Error serializando resultado: {e}"))))
}

/// Salida de un conflicto de integración: descarta la rama de la fase y la deja pendiente para
/// ejecutarse de nuevo sobre el HEAD actual del repositorio. Respeta los límites de intentos.
pub fn reejecutar_fase(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str) -> Result<Objetivo, String> {
    let o = store.obtener(objetivo_id)?;
    if o.tareas.iter().any(|t| t.entrada.id == tid && admite_reintento(&o, t)) {
        reejecutar(store, data, objetivo_id, tid, Reejecucion::FalloConCandidato, None, None)
    } else {
        reejecutar(store, data, objetivo_id, tid, Reejecucion::ConflictoManual, None, None)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reejecucion { ConflictoAutomatico, ConflictoManual, Fallo, FalloConCandidato }

pub(crate) fn admite_reintento(o: &Objetivo, t: &Tarea) -> bool {
    if t.integrada_en.is_some() || crate::cerebro::preguntas::esperando(t) { return false; }
    match t.estado {
        EstadoTarea::Fallida | EstadoTarea::Parcial | EstadoTarea::FallidaAuditoria => true,
        EstadoTarea::Bloqueada | EstadoTarea::EsperandoAprobacion => {
            let sin_sustituto = t.variante >= o.politica.sustituciones || t.variante + 1 >= t.entrada.variantes.len();
            let agotados = t.intentos >= o.politica.intentos_totales
                || t.intento_concedido == Some(t.intentos)
                || (t.intentos_agente >= o.politica.intentos_por_agente && sin_sustituto)
                || t.motivo.contains("No quedan intentos autorizados para esta fase")
                || t.motivo.starts_with("Intentos del agente agotados");
            agotados || t.estado == EstadoTarea::EsperandoAprobacion && (
                ["CEREBRO_CUPOS_ESPERA:", "Corrida interrumpida", "Misión cancelada por el operador", "SILENCIO:"]
                    .iter().any(|p| t.motivo.starts_with(p))
                || t.checkpoint.is_some() || t.motivo.starts_with("BLOQUEO: no se pudo guardar el punto de control:")
            )
        }
        _ => false,
    }
}

fn reejecutar(store: &mut dyn ObjetivosStore, data: &Path, objetivo_id: &str, tid: &str, tipo: Reejecucion, ajuste: Option<crate::objetivo_alcance::AjusteIntento>, intervencion: Option<(crate::destrabador::Historial, &Objetivo)>) -> Result<Objetivo, String> {
    let automatico = tipo == Reejecucion::ConflictoAutomatico;
    let reintento = matches!(tipo, Reejecucion::Fallo | Reejecucion::FalloConCandidato);
    let conservar = tipo == Reejecucion::FalloConCandidato;
    let _turno = INTEGRACION.lock().unwrap_or_else(|e| e.into_inner());
    let o = store.obtener(objetivo_id)?;
    let ahora = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    if o.cancelado || o.vencido || o.vencio(ahora) {
        return Err("Objetivo cancelado o vencido".into());
    }
    let i = o.tareas.iter().position(|t| t.entrada.id == tid).ok_or("Tarea desconocida")?;
    let tarea = &o.tareas[i];
    if let Some((_, esperado)) = &intervencion {
        if o.politica != esperado.politica || o.tareas != esperado.tareas {
            return Err("El objetivo cambió antes del reintento del destrabador".into());
        }
    }
    if reintento {
        if !admite_reintento(&o, tarea) && !(intervencion.is_some() && matches!(tarea.estado, EstadoTarea::EsperandoAprobacion | EstadoTarea::Bloqueada | EstadoTarea::Parcial) && tarea.integrada_en.is_none() && !crate::cerebro::preguntas::esperando(tarea)) { return Err("Esta fase no está disponible para reintentar".into()); }
    } else if !pendiente_de_integrar(&o, tid) || !tarea.motivo.starts_with("CONFLICTO_INTEGRACION") {
        return Err(format!("La tarea '{tid}' no tiene un conflicto de integración pendiente"));
    }
    let agotados = tarea.intentos >= o.politica.intentos_totales || tarea.intentos_agente >= o.politica.intentos_por_agente
        || tarea.intento_concedido == Some(tarea.intentos);
    if agotados && !reintento { return Err("No quedan intentos autorizados para esta fase".into()); }
    let concesion = if agotados && tarea.intento_concedido.is_none_or(|n| n <= tarea.intentos) {
        Some(tarea.intentos.checked_add(1).ok_or("No se puede registrar otro intento")?)
    } else { None };
    let nuevo_tope = if !o.permite_intento(i) {
        if !reintento || !o.presupuesto_agotado() {
            return Err("Presupuesto de invocaciones no disponible".into());
        }
        Some(o.invocaciones_reservadas.checked_add(o.costo_intento(i))
            .ok_or("No se puede ampliar el presupuesto de invocaciones")?)
    } else { None };
    let repo_txt = tarea.entrada.variantes.get(tarea.variante)
        .and_then(|v| v.manifiesto.pointer("/project/repo")).and_then(Value::as_str)
        .ok_or("Falta repo en el manifiesto")?.to_string();
    let repo = Path::new(&repo_txt);
    let checkpoint = if conservar {
        match &tarea.checkpoint {
            Some(c) => Some(c.clone()),
            None => {
                let m: ManifiestoMision = serde_json::from_value(tarea.entrada.variantes[tarea.variante].manifiesto.clone()).map_err(|e| e.to_string())?;
                match tarea.mision.as_ref() {
                    Some(run) => crate::fase_silencio::recuperar(data, &m, run)?,
                    None => None,
                }
            }
        }
    } else { None };
    if let Some(ajuste) = &ajuste {
        let mut recuperada = tarea.clone();
        recuperada.checkpoint.clone_from(&checkpoint);
        ajuste.validar(&recuperada)?;
    }
    let base = match &checkpoint { Some(c) => c.base_commit.clone(), None => head_sha(repo)? };
    let mut variantes = tarea.entrada.variantes.clone();
    for v in &mut variantes {
        if v.manifiesto.pointer("/project/repo").and_then(Value::as_str) != Some(repo_txt.as_str()) {
            return Err("Las variantes de la fase no comparten repositorio".into());
        }
        v.manifiesto["project"]["base_commit"] = Value::String(base.clone());
        let m: ManifiestoMision = serde_json::from_value(v.manifiesto.clone()).map_err(|e| e.to_string())?;
        validar_manifiesto(&m)?;
    }

    let evento = if intervencion.is_some() { "destrabador_reintento" } else if concesion.is_some() || nuevo_tope.is_some() { "intento_concedido_usuario" }
        else if reintento { "reintentar_fase" } else { "reejecutar_fase" };
    let mut detalle = Value::Null;
    if concesion.is_some() || nuevo_tope.is_some() {
        detalle = serde_json::json!({
            "fase": tid, "intento": concesion, "concedido_por": if intervencion.is_some() { "destrabador" } else { "usuario" }
        });
        if let Some(tope) = nuevo_tope {
            detalle["tope_anterior"] = serde_json::json!(o.politica.max_invocaciones);
            detalle["nuevo_tope"] = serde_json::json!(tope);
        }
    }
    if let Some(ajuste) = &ajuste {
        detalle["ajuste_proximo_intento"] = ajuste.detalle(tid);
    }
    let actualizado = store.cambiar_con_detalle(objetivo_id, evento, detalle, &mut |obj| {
        if automatico && (obj.pausado || obj.cancelado || obj.vencido || !obj.ejecucion_automatica()) {
            return Err("Reejecución automática detenida".into());
        }
        if obj.cancelado || obj.vencido || obj.politica != o.politica || obj.tareas.get(i) != Some(tarea)
            || intervencion.is_some() && obj.tareas != o.tareas {
            return Err("La fase cambió antes de reejecutarla".into());
        }
        if let Some(tope) = nuevo_tope {
            if obj.invocaciones_reservadas != o.invocaciones_reservadas {
                return Err("El uso del proyecto cambió antes de ampliar el presupuesto".into());
            }
            obj.politica.max_invocaciones = Some(tope);
        } else if !obj.permite_intento(i) {
            return Err("Presupuesto de invocaciones agotado".into());
        }
        let es_plan_automatico = obj.ejecucion_automatica();
        let t = &mut obj.tareas[i];
        t.entrada.variantes = variantes.clone();
        t.estado = EstadoTarea::Pendiente;
        t.rama_fase = None;
        t.commit_fase = None;
        t.intento_aprobado = !automatico;
        if let Some(n) = concesion { t.intento_concedido = Some(n); }
        if !t.entrada.depende_de.is_empty() {
            t.base_integrada = if reintento && es_plan_automatico && checkpoint.is_none() { None } else { Some(base.clone()) };
        }
        if reintento {
            t.checkpoint = checkpoint.clone();
            if let Some((historial, _)) = &intervencion { t.destrabador = historial.clone(); }
            else { t.destrabador.recursos.clear(); t.destrabador.ajuste_en_cola = false; }
            if let Some(ajuste) = &ajuste {
                t.ajuste_proximo_intento = Some(ajuste.clone());
            }
            if !conservar {
                t.ajuste_proximo_intento = None;
                t.relevo_descartado = t.historial_misiones.last().or(t.mision.as_ref()).cloned();
            }
            t.mision = None;
            t.firma_error = None;
            t.repetidos = 0;
            t.diagnostico = None;
            t.arranque_reserva = None;
            t.motivo = if conservar { "En cola para continuar desde el punto de control guardado." }
                else if nuevo_tope.is_some() { "Presupuesto ampliado por el usuario. En cola para iniciar desde cero." }
                else if concesion.is_some() { "Intento adicional concedido por el usuario. En cola para iniciar desde cero." }
                else { "En cola para iniciar desde cero." }.into();
            obj.desbloquear_plan_automatico();
        } else {
            t.motivo = format!("Reejecución tras conflicto, sobre la base {base}");
        }
        obj.pausado = false;
        obj.fases_verificadas_corrida = 0;
        obj.revision_plan += 1;
        Ok(())
    })?;

    // La copia anterior se borra solo cuando el almacén ya no la referencia.
    let avisos = if conservar { vec![] } else { crate::autonomia::limpiar_fase_descartada(data, tarea) };
    if avisos.is_empty() { return Ok(actualizado); }
    store.cambiar(objetivo_id, "limpieza_fase_incompleta", &mut |o| {
        o.avisos.extend(avisos.iter().map(|aviso| format!("Fase '{tid}'. {aviso}")));
        Ok(())
    })
}

pub(crate) fn reintentar_destrabador(store: &mut dyn ObjetivosStore, data: &Path, id: &str, tid: &str,
    ajuste: crate::objetivo_alcance::AjusteIntento, historial: crate::destrabador::Historial, esperado: &Objetivo) -> Result<Objetivo, String> {
    reejecutar(store, data, id, tid, Reejecucion::FalloConCandidato, Some(ajuste), Some((historial, esperado)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preparar_repo() -> (std::path::PathBuf, String, String) {
        let repo = std::env::temp_dir().join(format!("integracion-choque-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&repo).unwrap();
        let git = |args: &[&str]| git_seguro(&repo, args).unwrap();
        git(&["init", "-b", "main"]);
        git(&["config", "user.name", "Prueba"]);
        git(&["config", "user.email", "prueba@local.invalid"]);
        std::fs::write(repo.join(".gitignore"), "dir/ignorado.txt\n").unwrap();
        git(&["add", ".gitignore"]);
        git(&["commit", "-m", "base"]);
        let base = head_sha(&repo).unwrap();
        git(&["checkout", "-b", "fase"]);
        std::fs::create_dir_all(repo.join("dir/sub")).unwrap();
        std::fs::write(repo.join("dir/sub/nuevo.txt"), "fase").unwrap();
        std::fs::write(repo.join("suelto.txt"), "fase").unwrap();
        git(&["add", "dir/sub/nuevo.txt", "suelto.txt"]);
        git(&["commit", "-m", "fase"]);
        let tip = head_sha(&repo).unwrap();
        git(&["checkout", "main"]);
        (repo, base, tip)
    }

    #[test]
    fn carpetas_vacias_no_frenan_y_archivos_sueltos_o_ignorados_si() {
        let (repo, base, tip) = preparar_repo();

        // Carpeta vacía y anidada vacía no son choque
        std::fs::create_dir_all(repo.join("dir/sub")).unwrap();
        assert!(rutas_en_choque(&repo, &base, &tip).unwrap().is_empty());

        // Carpeta con archivo ignorado en la ruta frena
        std::fs::write(repo.join("dir/ignorado.txt"), "local").unwrap();
        let choques = rutas_en_choque(&repo, &base, &tip).unwrap();
        assert_eq!(choques, vec!["dir/sub/nuevo.txt"]);

        // Archivo suelto en la ruta frena
        std::fs::remove_file(repo.join("dir/ignorado.txt")).unwrap();
        std::fs::write(repo.join("suelto.txt"), "local").unwrap();
        let choques = rutas_en_choque(&repo, &base, &tip).unwrap();
        assert_eq!(choques, vec!["suelto.txt"]);

        let _ = std::fs::remove_dir_all(&repo);
    }
}
