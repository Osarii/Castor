//! Detección de espera por cuota agotada del proveedor, cálculo de hora de reinicio,
//! sustitución controlada de implementador y migración de tareas detenidas por cuota.

use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::evidence::EvidenciaCorrida;
use crate::objetivos::{EsperaCuota, EstadoTarea, Objetivo, Tarea};
use crate::proveedor_real::evento_terminal::{es_texto_cuota, extraer_objetos_json};

pub const MOTIVO_CUOTA_AGOTADA: &str = "CUOTA_AGOTADA";
pub const INTERVALO_REINTENTO_SECS: u64 = 15 * 60;

pub(crate) fn ahora_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub fn nombre_proveedor(agente: &str) -> String {
    match agente.trim().to_ascii_lowercase().as_str() {
        "codex" => "Codex".into(),
        "claude" => "Claude".into(),
        "agy" | "antigravity" => "Antigravity".into(),
        "gemini" => "Gemini".into(),
        "deepseek" => "DeepSeek".into(),
        "openrouter" => "OpenRouter".into(),
        otro => {
            let mut chars = otro.chars();
            match chars.next() {
                Some(c) => format!("{}{}", c.to_uppercase(), chars.as_str()),
                None => "Proveedor".into(),
            }
        }
    }
}

/// Formatea un timestamp Unix en hora local `H:MM` (ej. `6:18` o `18:30`).
pub fn formatear_hora_local(unix_secs: u64) -> String {
    #[cfg(unix)]
    {
        let t = unix_secs as libc::time_t;
        let mut tm: libc::tm = unsafe { std::mem::zeroed() };
        let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
        if ok {
            return format!("{}:{:02}", tm.tm_hour, tm.tm_min);
        }
    }
    let minutos_dia = (unix_secs / 60) % (24 * 60);
    format!("{}:{:02}", minutos_dia / 60, minutos_dia % 60)
}

/// Formatea un reinicio futuro en español neutro relativo a `ahora_secs`:
/// «Vuelve a las HH:MM», «Vuelve mañana · HH:MM» o «Vuelve el <día> · HH:MM».
pub fn formatear_reinicio_local(reinicio_unix: u64, ahora_secs: u64) -> String {
    #[cfg(unix)]
    {
        let r = reinicio_unix as libc::time_t;
        let a = ahora_secs as libc::time_t;
        let mut tm_r: libc::tm = unsafe { std::mem::zeroed() };
        let mut tm_a: libc::tm = unsafe { std::mem::zeroed() };
        let ok_r = unsafe { !libc::localtime_r(&r, &mut tm_r).is_null() };
        let ok_a = unsafe { !libc::localtime_r(&a, &mut tm_a).is_null() };
        if ok_r && ok_a {
            let hora = format!("{:02}:{:02}", tm_r.tm_hour, tm_r.tm_min);
            if tm_r.tm_year == tm_a.tm_year && tm_r.tm_yday == tm_a.tm_yday {
                return format!("Vuelve a las {hora}");
            }
            let manana_unix = (ahora_secs.saturating_add(86_400)) as libc::time_t;
            let mut tm_m: libc::tm = unsafe { std::mem::zeroed() };
            let ok_m = unsafe { !libc::localtime_r(&manana_unix, &mut tm_m).is_null() };
            if ok_m && tm_r.tm_year == tm_m.tm_year && tm_r.tm_yday == tm_m.tm_yday {
                return format!("Vuelve mañana · {hora}");
            }
            let dias = [
                "domingo", "lunes", "martes", "miércoles", "jueves", "viernes", "sábado",
            ];
            let dia = dias.get(tm_r.tm_wday as usize).copied().unwrap_or("pronto");
            return format!("Vuelve el {dia} · {hora}");
        }
    }
    format!("Vuelve a las {}", formatear_hora_local(reinicio_unix))
}

/// Texto visible en la tarjeta de fase cuando espera cuota del proveedor.
pub fn mensaje_espera(espera: &EsperaCuota) -> String {
    let nombre = nombre_proveedor(&espera.agente);
    if espera.hora_conocida {
        format!("Esperando cuota de {nombre} · vuelve a las {}", formatear_hora_local(espera.hasta_unix))
    } else {
        format!("Esperando cuota de {nombre} · reintento automático")
    }
}

/// Extrae una hora de reinicio del texto libre del proveedor (Codex: «try again at 6:18 AM»,
/// Claude: «resets 3pm», «resets at 6:18 AM», «resets 14:00») y devuelve el próximo timestamp
/// Unix en hora local (si la hora de hoy ya pasó, usa el día siguiente).
pub fn extraer_hora_reinicio_texto(texto: &str, ahora: u64) -> Option<u64> {
    let (hora, minuto) = parsear_hora_reinicio(texto)?;
    proximo_reinicio_local(ahora, hora, minuto)
}

pub(crate) fn parsear_hora_reinicio(texto: &str) -> Option<(u8, u8)> {
    let lower = texto.to_ascii_lowercase();
    for marca in ["try again at ", "resets at ", "resets ", "vuelve a las "] {
        let mut inicio = 0;
        while let Some(pos) = lower[inicio..].find(marca) {
            let resto = lower[inicio + pos + marca.len()..].trim_start();
            if let Some(hm) = parsear_reloj_inicio(resto) {
                return Some(hm);
            }
            inicio += pos + marca.len();
        }
    }
    None
}

fn parsear_reloj_inicio(s: &str) -> Option<(u8, u8)> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i > 2 {
        return None;
    }
    let hora_raw: u8 = s[..i].parse().ok()?;
    let mut minuto: u8 = 0;
    if i < bytes.len() && bytes[i] == b':' {
        i += 1;
        let inicio_min = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i - inicio_min != 2 {
            return None;
        }
        minuto = s[inicio_min..i].parse().ok()?;
    }
    if minuto >= 60 {
        return None;
    }
    let despues = s[i..].trim_start();
    let sufijo = if despues.starts_with("am") && !despues[2..].starts_with(|c: char| c.is_ascii_alphanumeric()) {
        Some(false)
    } else if despues.starts_with("pm") && !despues[2..].starts_with(|c: char| c.is_ascii_alphanumeric()) {
        Some(true)
    } else {
        None
    };
    let hora_24 = match sufijo {
        Some(es_pm) => {
            if hora_raw == 0 || hora_raw > 12 {
                return None;
            }
            match (hora_raw, es_pm) {
                (12, false) => 0,
                (12, true) => 12,
                (h, false) => h,
                (h, true) => h + 12,
            }
        }
        None => {
            if hora_raw >= 24 {
                return None;
            }
            // Sin AM/PM exigimos al menos `:MM` para no confundir un número cualquiera («resets 5 hours»).
            if !s.as_bytes().get(if hora_raw >= 10 { 2 } else { 1 }).is_some_and(|b| *b == b':') {
                return None;
            }
            hora_raw
        }
    };
    Some((hora_24, minuto))
}

#[cfg(unix)]
pub(crate) fn proximo_reinicio_local(ahora: u64, hora: u8, minuto: u8) -> Option<u64> {
    let t = ahora as libc::time_t;
    let mut local: libc::tm = unsafe { std::mem::zeroed() };
    if unsafe { libc::localtime_r(&t, &mut local).is_null() } {
        return None;
    }
    let mut cand = local;
    cand.tm_hour = i32::from(hora);
    cand.tm_min = i32::from(minuto);
    cand.tm_sec = 0;
    cand.tm_isdst = -1;
    let ts_hoy = unsafe { libc::mktime(&mut cand) };
    if ts_hoy > t {
        return u64::try_from(ts_hoy).ok();
    }
    let mut manana = local;
    manana.tm_mday += 1;
    manana.tm_hour = i32::from(hora);
    manana.tm_min = i32::from(minuto);
    manana.tm_sec = 0;
    manana.tm_isdst = -1;
    let ts_manana = unsafe { libc::mktime(&mut manana) };
    if ts_manana > t {
        u64::try_from(ts_manana).ok()
    } else {
        None
    }
}

#[cfg(not(unix))]
pub(crate) fn proximo_reinicio_local(ahora: u64, hora: u8, minuto: u8) -> Option<u64> {
    let dia = ahora / 86400;
    let objetivo = dia * 86400 + u64::from(hora) * 3600 + u64::from(minuto) * 60;
    Some(if objetivo > ahora { objetivo } else { objetivo + 86400 })
}

pub fn formatear_error(agente: &str, hasta: Option<u64>, motivo: &str) -> String {
    let detalle: String = motivo.trim().chars().take(240).collect();
    match hasta {
        Some(ts) => format!("{MOTIVO_CUOTA_AGOTADA}: {agente}; reinicio en Unix {ts}; {detalle}"),
        None => format!("{MOTIVO_CUOTA_AGOTADA}: {agente}; {detalle}"),
    }
}

pub fn es_error(err: &str) -> bool {
    err.starts_with("CUOTA_AGOTADA:")
}

pub fn es_evidencia(ev: &EvidenciaCorrida) -> bool {
    ev.reason.as_deref() == Some(MOTIVO_CUOTA_AGOTADA)
        || ev.error.as_deref().is_some_and(es_error)
}

pub fn extraer_info_error(texto: &str) -> Option<(String, Option<u64>)> {
    let resto = texto.strip_prefix("CUOTA_AGOTADA:")?.trim();
    let mut partes = resto.split(';').map(str::trim);
    let agente = partes.next().filter(|s| !s.is_empty())?.to_string();
    let hasta = partes.find_map(|p| p.strip_prefix("reinicio en Unix ")?.trim().parse::<u64>().ok());
    Some((agente, hasta))
}

/// Concilia una evidencia de cuota agotada: sustituye si hay otro implementador permitido,
/// o deja la tarea en espera por cuota sin pausar el objetivo ni gastar un intento.
pub(crate) fn conciliar(o: &mut Objetivo, i: usize, ev: &EvidenciaCorrida) -> bool {
    conciliar_en(o, i, ev, ahora_secs())
}

pub(crate) fn conciliar_en(o: &mut Objetivo, i: usize, ev: &EvidenciaCorrida, ahora: u64) -> bool {
    if !es_evidencia(ev) {
        return false;
    }
    let Some(t) = o.tareas.get(i) else { return false };
    if o.cancelado || t.estado != EstadoTarea::EnCurso || t.mision.as_deref() != Some(ev.run_id.as_str()) {
        return false;
    }
    let (agente, hasta) = ev
        .error
        .as_deref()
        .and_then(extraer_info_error)
        .unwrap_or_else(|| {
            let ag = t
                .entrada
                .variantes
                .get(t.variante)
                .map(|v| v.agente.clone())
                .unwrap_or_else(|| "codex".into());
            (ag, None)
        });

    o.liquidar_intento(i, ev, None);
    let t = &mut o.tareas[i];
    t.intento_aprobado = false;
    t.intentos = t.intentos.saturating_sub(1);
    t.intentos_agente = t.intentos_agente.saturating_sub(1);


    let sustituto = (t.variante + 1..t.entrada.variantes.len())
        .find(|&idx| idx <= o.politica.sustituciones && t.entrada.variantes[idx].agente != agente);

    if let Some(next_idx) = sustituto {
        let nuevo = t.entrada.variantes[next_idx].agente.clone();
        t.variante = next_idx;
        t.intentos_agente = 0;
        t.espera_cuota = None;
        t.estado = EstadoTarea::Pendiente;
        t.motivo = format!(
            "Cuota de {} agotada; sustituido por {}",
            nombre_proveedor(&agente),
            nombre_proveedor(&nuevo)
        );
    } else {
        let (hasta_unix, hora_conocida) = match hasta {
            Some(ts) if ts > ahora => (ts, true),
            _ => (ahora.saturating_add(INTERVALO_REINTENTO_SECS), false),
        };
        let espera = EsperaCuota { agente, hasta_unix, hora_conocida };
        t.motivo = mensaje_espera(&espera);
        t.espera_cuota = Some(espera);
        t.estado = EstadoTarea::Pendiente;
    }
    true
}

pub(crate) fn es_aprobacion_implementador_uno(t: &Tarea) -> bool {
    t.estado == EstadoTarea::EsperandoAprobacion
        && (t.motivo.contains("IMPLEMENTER_NONZERO_EXIT")
            || (t.motivo.contains("Implementador ") && t.motivo.contains("salió con 1")))
}

fn extraer_agente_de_motivo(motivo: &str) -> Option<String> {
    let resto = motivo.split("Implementador ").nth(1)?;
    let ag = resto.split_whitespace().next()?.trim();
    (!ag.is_empty()).then(|| ag.to_string())
}

/// Migra tareas ya detenidas en `esperando_aprobacion` con motivo «Implementador … salió con 1»
/// cuya actividad muestra agotamiento de cuota, pasándolas a espera por cuota.
pub fn migrar_cuota_agotada(o: &mut Objetivo, dir_datos: &Path) -> bool {
    migrar_cuota_agotada_en(o, dir_datos, ahora_secs())
}

pub(crate) fn migrar_cuota_agotada_en(o: &mut Objetivo, dir_datos: &Path, ahora: u64) -> bool {
    if o.cancelado || o.vencido {
        return false;
    }
    let mut migrado = false;
    for t in &mut o.tareas {
        if !es_aprobacion_implementador_uno(t) {
            continue;
        }
        let Some(mision_id) = t
            .mision
            .as_deref()
            .or_else(|| t.historial_misiones.last().map(String::as_str))
        else {
            continue;
        };
        let Ok(actividad) = crate::actividad_corrida::leer(dir_datos, mision_id, 0) else {
            continue;
        };
        let hallazgo = actividad.pasos.iter().rev().find_map(|paso| {
            let cuerpo = paso.cuerpo.as_deref()?;
            if !es_texto_cuota(cuerpo) {
                return None;
            }
            let ref_ts = paso
                .ts
                .map(|ts| if ts > 10_000_000_000 { ts / 1000 } else { ts })
                .unwrap_or(ahora);
            let hasta = extraer_objetos_json(cuerpo)
                .into_iter()
                .rev()
                .find_map(|v| {
                    ["resetsAt", "reset_at", "resets_at"]
                        .iter()
                        .find_map(|k| v[*k].as_u64().or_else(|| v.get("error").and_then(|e| e[*k].as_u64())))
                })
                .or_else(|| extraer_hora_reinicio_texto(cuerpo, ref_ts));
            let agente = paso
                .agente
                .clone()
                .or_else(|| extraer_agente_de_motivo(&t.motivo))
                .or_else(|| t.entrada.variantes.get(t.variante).map(|v| v.agente.clone()))
                .unwrap_or_else(|| "codex".into());
            Some((agente, hasta, ref_ts))
        });
        let Some((agente, hasta, ref_ts)) = hallazgo else {
            continue;
        };
        let (hasta_unix, hora_conocida) = match hasta {
            Some(ts) => (ts, true),
            None => (ref_ts.saturating_add(INTERVALO_REINTENTO_SECS), false),
        };
        let espera = EsperaCuota { agente, hasta_unix, hora_conocida };
        t.estado = EstadoTarea::Pendiente;
        t.intento_aprobado = false;
        t.intentos = t.intentos.saturating_sub(1);
        t.intentos_agente = t.intentos_agente.saturating_sub(1);
        t.motivo = mensaje_espera(&espera);
        t.espera_cuota = Some(espera);
        migrado = true;
    }
    if migrado {
        o.pausado = false;
    }
    migrado
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_horas_de_codex_y_claude() {
        assert_eq!(parsear_hora_reinicio("You've hit your usage limit. Try again at 6:18 AM."), Some((6, 18)));
        assert_eq!(parsear_hora_reinicio("try again at 10:06 PM."), Some((22, 6)));
        assert_eq!(parsear_hora_reinicio("Limit reached · resets 3pm"), Some((15, 0)));
        assert_eq!(parsear_hora_reinicio("Limit reached, resets at 12:00 AM"), Some((0, 0)));
        assert_eq!(parsear_hora_reinicio("resets at 12:30 PM"), Some((12, 30)));
        assert_eq!(parsear_hora_reinicio("resets 18:45"), Some((18, 45)));
        assert_eq!(parsear_hora_reinicio("resets in 5 hours"), None);
    }

    #[test]
    fn proximo_reinicio_local_siempre_es_posterior_y_dentro_de_24h() {
        let ahora = 1_750_000_000u64;
        let ts = proximo_reinicio_local(ahora, 6, 18).unwrap();
        assert!(ts > ahora);
        assert!(ts - ahora <= 24 * 3600 + 3600); // tolerancia DST
        assert_eq!(formatear_hora_local(ts), "6:18");
    }

    #[test]
    fn mensaje_espera_formato_exacto() {
        let ahora = 1_750_000_000u64;
        let ts = proximo_reinicio_local(ahora, 6, 18).unwrap();
        let espera = EsperaCuota { agente: "codex".into(), hasta_unix: ts, hora_conocida: true };
        assert_eq!(mensaje_espera(&espera), "Esperando cuota de Codex · vuelve a las 6:18");
        let sin_hora = EsperaCuota { agente: "claude".into(), hasta_unix: ahora + 900, hora_conocida: false };
        assert_eq!(mensaje_espera(&sin_hora), "Esperando cuota de Claude · reintento automático");
    }

    fn objetivo_prueba(sustituciones: usize, variantes: Vec<&str>) -> Objetivo {
        use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
        use serde_json::json;
        let vars = variantes
            .into_iter()
            .map(|ag| Variante {
                agente: ag.into(),
                manifiesto: json!({
                    "schema": "orchestor.mission/v1",
                    "project": { "id": "p1", "repo": "/tmp/repo", "base_commit": "a".repeat(40), "test_command": "true" },
                    "objective": "Conectar frontend",
                    "assignments": [{ "id": "impl", "agent": ag, "write_scope": ["frontend/src/main.tsx"] }],
                    "authorized_files": ["frontend/src/main.tsx"],
                    "budget": { "max_provider_invocations": 3, "max_repairs": 0 }
                }),
            })
            .collect();
        let mut o = NuevoObjetivo {
            cuenta_codex: None,
            cuenta_claude: None,
            cuenta_agy: None,
            solicitud_id: uuid::Uuid::new_v4().to_string(),
            titulo: "Generador de publicidad".into(),
            politica: Politica {
                permisos: Some(crate::permisos::ModoPermisos::Medio),
                modo: Modo::AutonomoControlado,
                intentos_por_agente: 3,
                intentos_totales: 6,
                sustituciones,
                estancamiento: 2,
                ..Politica::default()
            },
            tareas: vec![TareaInput {
                id: "fase-4".into(),
                criterio: "Conectar React con FastAPI".into(),
                depende_de: vec![],
                variantes: vars,
                revision_manual: false,
                archivos_aceptacion: vec![],
                prueba_aceptacion: None,
                cuenta: None,
            }],
        }
        .construir();
        o.pausado = false;
        o
    }

    #[test]
    fn salida_usage_limit_deja_espera_por_cuota_sin_pausa_ni_intento_y_despacha_al_llegar_hora() {
        use crate::isolation::SalidaAislada;
        use crate::objetivos::{CheckpointTarea, UsoIntento};
        use crate::proveedor_real::evento_terminal::{analizar_con_ahora, EstadoTerminal};

        let ahora = 1_750_000_000u64;
        let salida = SalidaAislada {
            exit_code: 1,
            stdout: String::new(),
            stderr: "ERROR: You've hit your usage limit. Visit settings or try again at 6:18 AM.".into(),
        };
        let terminal = analizar_con_ahora("codex", &salida, ahora);
        let (motivo, hasta) = match terminal {
            EstadoTerminal::Cuota { motivo, hasta } => (motivo, hasta),
            otro => panic!("Se esperaba Cuota, llegó {otro:?}"),
        };
        let hasta_ts = hasta.expect("Debe extraer la hora de reinicio 6:18 AM");
        assert_eq!(formatear_hora_local(hasta_ts), "6:18");

        let mut o = objetivo_prueba(0, vec!["codex"]);
        let run_id = uuid::Uuid::new_v4().to_string();
        o.invocaciones_reservadas = 3;
        let t = &mut o.tareas[0];
        t.estado = EstadoTarea::EnCurso;
        t.mision = Some(run_id.clone());
        t.intentos = 1;
        t.intentos_agente = 1;
        t.checkpoint = Some(CheckpointTarea {
            run_id: run_id.clone(),
            archivos_tocados: vec!["frontend/src/main.tsx".into()],
            base_commit: "a".repeat(40),
            base_rama: Some(format!("refs/heads/castor/fase/{run_id}")),
        });
        t.uso_intentos.push(UsoIntento {
            mision: run_id.clone(),
            agente: "codex".into(),
            reservadas: 3,
            reservadas_por_proveedor: Default::default(),
            uso_observado: None,
        });

        let ev = EvidenciaCorrida {
            run_id,
            project_id: "p1".into(),
            mode: "mission".into(),
            status: "FAILED".into(),
            objective: "Conectar frontend".into(),
            changed_files: vec![],
            provider_invocations: 1,
            receipts: vec![],
            audit_verdict: None,
            reason: Some(MOTIVO_CUOTA_AGOTADA.into()),
            error: Some(formatear_error("codex", hasta, &motivo)),
            extra: serde_json::json!({}),
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
        };

        assert!(conciliar_en(&mut o, 0, &ev, ahora));
        assert!(!o.pausado, "No debe pausar el objetivo");
        let t = &o.tareas[0];
        assert_eq!(t.estado, EstadoTarea::Pendiente);
        assert_eq!(t.intentos, 0, "No debe gastar un intento");
        assert_eq!(t.intentos_agente, 0);
        assert!(t.checkpoint.is_some(), "Debe conservar el checkpoint");
        assert_eq!(t.motivo, "Esperando cuota de Codex · vuelve a las 6:18");
        let espera = t.espera_cuota.as_ref().expect("Debe registrar espera_cuota");
        assert_eq!(espera.agente, "codex");
        assert_eq!(espera.hasta_unix, hasta_ts);
        assert!(espera.hora_conocida);

        // Antes de la hora no se despacha; al llegar la hora queda lista para despachar sola
        assert!(!o.lista_en(0, hasta_ts - 1));
        assert!(o.lista_en(0, hasta_ts));
    }

    #[test]
    fn con_sustituto_disponible_y_permitido_sustituye_sin_pausar() {
        let ahora = 1_750_000_000u64;
        let mut o = objetivo_prueba(1, vec!["codex", "claude"]);
        let run_id = uuid::Uuid::new_v4().to_string();
        let t = &mut o.tareas[0];
        t.estado = EstadoTarea::EnCurso;
        t.mision = Some(run_id.clone());
        t.intentos = 1;
        t.intentos_agente = 1;

        let ev = EvidenciaCorrida {
            run_id,
            project_id: "p1".into(),
            mode: "mission".into(),
            status: "FAILED".into(),
            objective: "Conectar frontend".into(),
            changed_files: vec![],
            provider_invocations: 1,
            receipts: vec![],
            audit_verdict: None,
            reason: Some(MOTIVO_CUOTA_AGOTADA.into()),
            error: Some(formatear_error("codex", Some(ahora + 3600), "usage limit")),
            extra: serde_json::json!({}),
            file_diffs: vec![],
            before_capture_id: None,
            after_capture_id: None,
        };

        assert!(conciliar_en(&mut o, 0, &ev, ahora));
        assert!(!o.pausado);
        let t = &o.tareas[0];
        assert_eq!(t.estado, EstadoTarea::Pendiente);
        assert_eq!(t.variante, 1, "Debe sustituir al segundo implementador (claude)");
        assert!(t.espera_cuota.is_none());
        assert_eq!(t.intentos, 0);
        assert!(o.lista_en(0, ahora), "Debe despachar inmediatamente con el sustituto");
    }

    #[test]
    fn migra_tarea_real_en_esperando_aprobacion_por_cuota_en_actividad() {
        use crate::actividad_corrida::{agregar_eventos, PasoActividad};
        use crate::objetivos::CheckpointTarea;
        use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};

        let dir = std::env::temp_dir().join(format!("migrar-cuota-{}", uuid::Uuid::new_v4()));
        let mut store = JsonObjetivosStore::abrir(&dir).unwrap();
        let mut o = objetivo_prueba(0, vec!["codex"]);
        let run_id = "141dead7-1d68-45f3-be9a-695725ec4cf8".to_string();
        o.pausado = true;
        o.tareas[0].estado = EstadoTarea::EsperandoAprobacion;
        o.tareas[0].mision = Some(run_id.clone());
        o.tareas[0].historial_misiones.push(run_id.clone());
        o.tareas[0].intentos = 1;
        o.tareas[0].intentos_agente = 1;
        o.tareas[0].motivo = "FAILED: IMPLEMENTER_NONZERO_EXIT: Implementador codex salió con 1".into();
        o.tareas[0].checkpoint = Some(CheckpointTarea {
            run_id: run_id.clone(),
            archivos_tocados: vec!["frontend/src/main.tsx".into()],
            base_commit: "a".repeat(40),
            base_rama: Some(format!("refs/heads/castor/fase/{run_id}")),
        });
        store.crear(&o).unwrap();

        agregar_eventos(&dir, &run_id, &[PasoActividad {
            id: "1".into(),
            tipo: "salida".into(),
            titulo: "codex · implementer".into(),
            subtitulo: None,
            ruta: None,
            duracion_ms: None,
            fallo: false,
            en_curso: false,
            cuerpo_tipo: Some("texto".into()),
            cuerpo: Some("You've hit your usage limit. Upgrade or try again at 6:18 AM.".into()),
            comando: None,
            codigo_salida: None,
            rol: Some("implementer".into()),
            agente: Some("codex".into()),
            ts: Some(1_750_000_000_000),
            truncado: false,
        }]).unwrap();

        crate::objetivo_reinicio::recuperar(&mut store, &dir).unwrap();
        let tras = store.obtener(&o.id).unwrap();
        assert!(!tras.pausado, "Debe reactivar el objetivo al migrar cuota");
        let t = &tras.tareas[0];
        assert_eq!(t.estado, EstadoTarea::Pendiente);
        assert_eq!(t.intentos, 0);
        assert!(t.checkpoint.is_some());
        assert_eq!(t.motivo, "Esperando cuota de Codex · vuelve a las 6:18");
        let espera = t.espera_cuota.as_ref().expect("Debe quedar en espera por cuota");
        assert_eq!(espera.agente, "codex");
        assert!(espera.hora_conocida);
        assert_eq!(formatear_hora_local(espera.hasta_unix), "6:18");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
