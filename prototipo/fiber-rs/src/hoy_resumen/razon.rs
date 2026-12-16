//! Clasificación determinista de la causa concreta de una fase a partir de los datos guardados.

use serde_json::Value;

use crate::actividad_corrida::ActividadCorrida;
use crate::avance_fase::contar_pruebas_en_texto;
use crate::cuota_espera::{
    extraer_info_error, formatear_hora_local, nombre_proveedor, parsear_hora_reinicio,
};
use crate::evidence::EvidenciaCorrida;
use crate::objetivos::{Diagnostico, EsperaCuota, EstadoTarea, Tarea};

/// Respaldo exacto cuando la fase tiene un problema pero no existe detalle suficiente.
pub const RAZON_SIN_DATO: &str = "Revisá la fase para ver el detalle";

pub fn formatear_espera_cuota(espera: &EsperaCuota) -> String {
    let proveedor = nombre_proveedor(&espera.agente);
    if espera.hora_conocida && espera.hasta_unix > 0 {
        format!(
            "Pausado por cuota de {proveedor} · vuelve a las {}",
            formatear_hora_local(espera.hasta_unix)
        )
    } else {
        format!("Pausado por cuota de {proveedor} · reintento automático")
    }
}

/// Construye la frase corta con la causa real de una fase a partir de sus datos persistidos.
/// Si no hay datos concretos, devuelve `RAZON_SIN_DATO` («Revisá la fase para ver el detalle»).
pub fn razon_concreta_fase(
    tarea: &Tarea,
    evidencia: Option<&EvidenciaCorrida>,
    actividad: Option<&ActividadCorrida>,
    cierre_error: Option<&str>,
) -> String {
    if let Some(espera) = tarea.espera_cuota.as_ref() {
        return formatear_espera_cuota(espera);
    }

    let salida_pruebas = extraer_salida_pruebas(evidencia, actividad);
    let texto_completo = combinar_textos_diagnostico(tarea, evidencia, actividad, cierre_error);

    if tarea.estado == EstadoTarea::AuditoriaIncompleta
        || contiene_auditoria_incompleta(&texto_completo)
    {
        return razon_auditoria_incompleta(&texto_completo);
    }

    if let Some(cuota) = detectar_cuota_en_texto(&texto_completo) {
        return cuota;
    }

    if let Some(falladas) = contar_pruebas_fallidas(&salida_pruebas)
        .or_else(|| contar_pruebas_fallidas(&texto_completo))
    {
        return if falladas == 1 {
            "Falló 1 prueba en la fase".into()
        } else {
            format!("Fallaron {falladas} pruebas en la fase")
        };
    }

    if let Some(dep) = detectar_dependencias(&texto_completo) {
        return dep;
    }

    if detectar_error_compilacion(&salida_pruebas) || detectar_error_compilacion(&texto_completo) {
        return "No compiló: hay errores de compilación".into();
    }

    if let Some(causa) =
        razon_desde_texto_libre(&texto_completo, tarea.diagnostico.as_ref(), Some(&tarea.estado))
    {
        return causa;
    }

    RAZON_SIN_DATO.into()
}

pub(super) fn razon_concreta_si_hay_fallo(
    tarea: &Tarea,
    evidencia: Option<&EvidenciaCorrida>,
    actividad: Option<&ActividadCorrida>,
) -> Option<String> {
    let tiene_fallo = !tarea.motivo.trim().is_empty()
        || evidencia.is_some_and(|e| e.status.eq_ignore_ascii_case("FAILED") || e.error.is_some());
    if !tiene_fallo {
        return None;
    }
    let razon = razon_concreta_fase(tarea, evidencia, actividad, None);
    (razon != RAZON_SIN_DATO).then_some(razon)
}

/// Cuenta cuántas pruebas fallaron en salidas de cargo test, bun test, pytest, vitest, jest o go test.
pub fn contar_pruebas_fallidas(texto: &str) -> Option<usize> {
    if texto.trim().is_empty() {
        return None;
    }
    if let Some((_, fallan)) = contar_pruebas_en_texto(texto) {
        if fallan > 0 {
            return Some(fallan);
        }
    }
    let mut individual = 0usize;
    for linea in texto.lines() {
        let l = linea.trim();
        if (l.starts_with("test ") && l.ends_with("... FAILED"))
            || l.starts_with("FAILED ")
            || l.starts_with("(fail) ")
            || l.starts_with("✗ ")
            || l.starts_with("× ")
            || l.starts_with("--- FAIL:")
        {
            individual += 1;
        }
    }
    (individual > 0).then_some(individual)
}

pub(super) fn razon_desde_texto_libre(
    texto: &str,
    diagnostico: Option<&Diagnostico>,
    estado: Option<&EstadoTarea>,
) -> Option<String> {
    let upper = texto.to_ascii_uppercase();
    let lower = texto.to_ascii_lowercase();

    if let Some(cuota) = detectar_cuota_en_texto(texto) {
        return Some(cuota);
    }
    if let Some(dep) = detectar_dependencias(texto) {
        return Some(dep);
    }
    if detectar_error_compilacion(texto) {
        return Some("No compiló: hay errores de compilación".into());
    }
    if upper.contains("TESTS_COMMAND_EMPTY") {
        return Some("No hay comando de pruebas configurado".into());
    }
    if upper.contains("CANDIDATE_CHANGED_DURING_TESTS") {
        return Some("Las pruebas modificaron archivos del proyecto".into());
    }
    if upper.contains("TEST_SANDBOX_CANARY_FAILED") {
        return Some("No se pudo preparar el entorno seguro de pruebas".into());
    }
    if upper.contains("TESTS_REQUIRED_FOR_PASS") {
        return Some("Faltan pruebas aprobadas para verificar la fase".into());
    }
    if upper.contains("TESTS_EXEC_FAILED")
        || matches!(diagnostico, Some(Diagnostico::Pruebas))
        || lower.contains("assertionerror")
        || lower.contains("assertion failed")
    {
        return Some("Fallaron las pruebas de la fase".into());
    }
    if upper.contains("CLAUDE_AUTH_FAILED")
        || upper.contains("CLAUDE_PRIVATE_SESSION_REQUIRED")
        || lower.contains("not signed in")
        || lower.contains("401 unauthorized")
    {
        return Some("Falta iniciar sesión en el proveedor".into());
    }
    if upper.contains("CONFLICTO_INTEGRACION")
        || lower.contains("merge conflict")
        || texto.contains("CONFLICT (")
        || lower.contains("patch failed")
    {
        return Some("Conflicto de Git al integrar la fase".into());
    }
    if upper.contains("SCOPE_VIOLATION")
        || upper.contains("OUT_OF_SCOPE")
        || upper.contains("PROTECTED_PATH")
        || upper.contains("PATH_ESCAPE")
        || upper.contains("FINDING_OUT_OF_SCOPE")
    {
        return Some("Cambió archivos fuera del alcance autorizado".into());
    }
    if lower.contains("sandbox_apply")
        || lower.contains("sandbox-exec")
        || lower.contains("operation not permitted")
        || lower.contains("permission denied")
        || upper.contains("EACCES")
        || upper.contains("EPERM")
    {
        return Some("El sistema denegó un permiso durante la fase".into());
    }
    if upper.contains("ENETUNREACH")
        || upper.contains("ENOTFOUND")
        || upper.contains("EAI_AGAIN")
        || upper.contains("ECONNREFUSED")
        || lower.contains("network is unreachable")
        || lower.contains("sin conexión")
        || lower.contains("sin conexion")
    {
        return Some("Sin conexión de red durante la fase".into());
    }
    if upper.contains("SILENCIO")
        || upper.contains("ETIMEDOUT")
        || lower.contains("timed out")
        || lower.contains("tiempo agotado")
    {
        return Some("Se detuvo por falta de actividad o tiempo agotado".into());
    }
    if upper.contains("ARRANQUE_FALLIDO") || upper.contains("EADDRINUSE") {
        return Some("No pudo arrancar la app para verificar la fase".into());
    }
    if upper.contains("AUDITOR_BLOCK")
        || matches!(estado, Some(EstadoTarea::FallidaAuditoria))
        || matches!(diagnostico, Some(Diagnostico::Auditoria))
    {
        return Some("La revisión encontró problemas que corregir".into());
    }
    if upper.contains("IMPLEMENTER_NO_CHANGES")
        || upper.contains("NO_CHANGES")
        || upper.contains("REPAIR_NO_CHANGES")
    {
        return Some("El agente terminó sin guardar cambios".into());
    }
    if upper.contains("BUDGET_EXHAUSTED") || upper.contains("MAX_REPAIRS_EXCEEDED") {
        return Some("Se agotaron los intentos permitidos para la fase".into());
    }
    if upper.contains("INTERRUPTED")
        || upper.contains("CANCELLED")
        || lower.contains("interrumpida por reinicio")
        || lower.contains("cancelada por el operador")
    {
        return Some("La corrida se interrumpió antes de terminar".into());
    }
    None
}

fn extraer_salida_pruebas(
    evidencia: Option<&EvidenciaCorrida>,
    actividad: Option<&ActividadCorrida>,
) -> String {
    let mut partes = Vec::new();
    if let Some(ev) = evidencia {
        for clave in ["failed_test_output", "test_output", "tests_output"] {
            if let Some(txt) = ev.extra.get(clave).and_then(Value::as_str) {
                if !txt.trim().is_empty() {
                    partes.push(txt.trim().to_owned());
                }
            }
        }
    }
    if let Some(act) = actividad {
        for paso in act.pasos.iter().rev().filter(|p| p.fallo).take(4) {
            for campo in [
                paso.cuerpo.as_deref(),
                paso.subtitulo.as_deref(),
                Some(paso.titulo.as_str()),
            ]
            .into_iter()
            .flatten()
            {
                if !campo.trim().is_empty() {
                    partes.push(campo.trim().to_owned());
                }
            }
        }
    }
    partes.join("\n")
}

fn combinar_textos_diagnostico(
    tarea: &Tarea,
    evidencia: Option<&EvidenciaCorrida>,
    actividad: Option<&ActividadCorrida>,
    cierre_error: Option<&str>,
) -> String {
    let mut partes = Vec::new();
    if !tarea.motivo.trim().is_empty() {
        partes.push(tarea.motivo.trim().to_owned());
    }
    if let Some(firma) = tarea.firma_error.as_deref().filter(|s| !s.trim().is_empty()) {
        partes.push(firma.trim().to_owned());
    }
    if let Some(ev) = evidencia {
        for campo in [ev.error.as_deref(), ev.reason.as_deref()].into_iter().flatten() {
            if !campo.trim().is_empty() {
                partes.push(campo.trim().to_owned());
            }
        }
        for clave in ["failed_test_output", "test_output", "tests_output", "arranque_fase"] {
            if let Some(txt) = ev.extra.get(clave).and_then(Value::as_str) {
                if !txt.trim().is_empty() {
                    partes.push(txt.trim().to_owned());
                }
            }
        }
    }
    if let Some(act) = actividad {
        for paso in act.pasos.iter().rev().filter(|p| p.fallo).take(3) {
            for campo in [
                paso.comando.as_deref(),
                paso.subtitulo.as_deref(),
                paso.cuerpo.as_deref(),
            ]
            .into_iter()
            .flatten()
            {
                if !campo.trim().is_empty() {
                    partes.push(campo.trim().to_owned());
                }
            }
        }
    }
    if let Some(err) = cierre_error.filter(|s| !s.trim().is_empty()) {
        partes.push(err.trim().to_owned());
    }
    partes.join("\n")
}

fn contiene_auditoria_incompleta(texto: &str) -> bool {
    let upper = texto.to_ascii_uppercase();
    [
        "AUDIT_DIFF_TRUNCADO",
        "AUDIT_BUDGET_EXHAUSTED",
        "AUDIT_INCOMPLETE",
        "AUDITOR_VERDICT_INVALID",
        "AUDIT_UNPARSEABLE",
        "AUDITOR_DIFF_UNAVAILABLE",
    ]
    .iter()
    .any(|c| upper.contains(c))
}

fn razon_auditoria_incompleta(texto: &str) -> String {
    let upper = texto.to_ascii_uppercase();
    if upper.contains("AUDIT_DIFF_TRUNCADO") {
        if let Some(n) = extraer_numero_antes_de(texto, "archivo") {
            return format!("Auditoría incompleta: el cambio ({n} archivos) es demasiado grande");
        }
        return "Auditoría incompleta: el cambio es demasiado grande".into();
    }
    if upper.contains("AUDIT_BUDGET_EXHAUSTED") {
        return "Auditoría incompleta: se agotó el presupuesto de revisión".into();
    }
    if upper.contains("AUDITOR_VERDICT_INVALID") || upper.contains("AUDIT_UNPARSEABLE") {
        return "Auditoría incompleta: la revisión no dio un veredicto válido".into();
    }
    if upper.contains("AUDITOR_DIFF_UNAVAILABLE") {
        return "Auditoría incompleta: no se pudieron leer los cambios".into();
    }
    "Auditoría incompleta: volvé a auditar la fase".into()
}

fn detectar_cuota_en_texto(texto: &str) -> Option<String> {
    if texto.trim().is_empty() {
        return None;
    }
    let lower = texto.to_ascii_lowercase();
    let es_cuota = texto.contains("CEREBRO_CUPOS_ESPERA")
        || texto.contains("CUOTA_AGOTADA")
        || lower.contains("rate limit")
        || lower.contains("usage limit")
        || lower.contains("quota exceeded")
        || lower.contains("429 too many requests")
        || lower.contains("sin cuota")
        || lower.contains("límite de uso")
        || lower.contains("limite de uso")
        || (lower.contains("hit your ") && lower.contains("limit"));
    if !es_cuota {
        return None;
    }
    let proveedor = detectar_proveedor_texto(&lower);
    if let Some(unix) = extraer_unix_reinicio(texto) {
        let hora = formatear_hora_local(unix);
        return Some(match proveedor {
            Some(p) => format!("Pausado por cuota de {p} · vuelve a las {hora}"),
            None => format!("Pausado por cuota · vuelve a las {hora}"),
        });
    }
    if let Some((h, m)) = parsear_hora_reinicio(texto) {
        return Some(match proveedor {
            Some(p) => format!("Pausado por cuota de {p} · vuelve a las {h}:{m:02}"),
            None => format!("Pausado por cuota · vuelve a las {h}:{m:02}"),
        });
    }
    if let Some((agente, Some(unix))) = extraer_info_error(texto) {
        let hora = formatear_hora_local(unix);
        let p = proveedor.unwrap_or_else(|| nombre_proveedor(&agente));
        return Some(format!("Pausado por cuota de {p} · vuelve a las {hora}"));
    }
    Some(match proveedor {
        Some(p) => format!("Pausado por cuota de {p}"),
        None => "Pausado por cuota del proveedor".into(),
    })
}

fn detectar_proveedor_texto(lower: &str) -> Option<String> {
    for (clave, nombre) in [
        ("codex", "Codex"),
        ("claude", "Claude"),
        ("antigravity", "Antigravity"),
        ("gravity", "Gravity"),
        ("gemini", "Gemini"),
    ] {
        if contiene_palabra_ascii(lower, clave) {
            return Some(nombre.to_owned());
        }
    }
    None
}

fn extraer_unix_reinicio(texto: &str) -> Option<u64> {
    let lower = texto.to_ascii_lowercase();
    let idx = lower.find("reinicio en unix ")?;
    let resto = &texto[idx + "reinicio en unix ".len()..];
    let digitos: String = resto.chars().take_while(|c| c.is_ascii_digit()).collect();
    digitos.parse::<u64>().ok().filter(|&n| n > 0)
}

fn detectar_dependencias(texto: &str) -> Option<String> {
    let upper = texto.to_ascii_uppercase();
    if upper.contains("PREPARACION_SIN_APROBAR") {
        return Some("Falta aprobar la instalación de dependencias".into());
    }
    if upper.contains("PREPARACION_FALLIDA")
        || upper.contains("PREPARACION_INTEGRIDAD")
        || upper.contains("PREPARACION_INVALIDA")
    {
        return Some("Falló la instalación de dependencias".into());
    }
    let lower = texto.to_ascii_lowercase();
    if let Some(pkg) = extraer_paquete_faltante(texto) {
        return Some(format!("Dependencias sin instalar: falta {pkg}"));
    }
    if let Some(cmd) = extraer_comando_no_encontrado(texto) {
        return Some(format!("Dependencias sin instalar: falta {cmd}"));
    }
    if lower.contains("err_module_not_found")
        || lower.contains("module_not_found")
        || lower.contains("modulenotfounderror")
        || lower.contains("cannot find module")
        || lower.contains("cannot find package")
        || lower.contains("no module named")
        || lower.contains("command not found")
        || lower.contains("exit code 127")
        || lower.contains("exit_code=127")
        || lower.contains("código 127")
        || lower.contains("codigo 127")
    {
        return Some("Dependencias sin instalar en el proyecto".into());
    }
    None
}

fn extraer_paquete_faltante(texto: &str) -> Option<String> {
    let lower = texto.to_ascii_lowercase();
    for patron in ["cannot find module ", "cannot find package ", "no module named "] {
        if let Some(pos) = lower.find(patron) {
            let resto = texto[pos + patron.len()..].trim_start();
            let limpio = resto
                .trim_start_matches(['\'', '"', '`'])
                .split(['\'', '"', '`', '\n', ' ', ':'])
                .next()
                .unwrap_or("")
                .trim();
            if let Some(nombre) = nombre_paquete_seguro(limpio) {
                return Some(nombre);
            }
        }
    }
    None
}

fn extraer_comando_no_encontrado(texto: &str) -> Option<String> {
    for linea in texto.lines() {
        let lower = linea.to_ascii_lowercase();
        if let Some(pos) = lower.find("command not found:") {
            let candidato = linea[pos + "command not found:".len()..]
                .split_whitespace()
                .next()
                .unwrap_or("");
            if let Some(nombre) = nombre_paquete_seguro(candidato) {
                return Some(nombre);
            }
        }
        if let Some(pos) = lower.find(": command not found") {
            let antes = linea[..pos].trim();
            let candidato = antes.rsplit([':', ' ', '/']).next().unwrap_or("");
            if let Some(nombre) = nombre_paquete_seguro(candidato) {
                return Some(nombre);
            }
        }
    }
    None
}

fn nombre_paquete_seguro(crudo: &str) -> Option<String> {
    let sin_scope = crudo.rsplit('/').next().unwrap_or(crudo).trim();
    if sin_scope.is_empty()
        || sin_scope.len() > 40
        || matches!(sin_scope.to_ascii_lowercase().as_str(), "rtk" | "sh" | "zsh")
        || !sin_scope.chars().any(|c| c.is_ascii_alphabetic())
        || !sin_scope
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return None;
    }
    Some(sin_scope.to_owned())
}

fn detectar_error_compilacion(texto: &str) -> bool {
    if texto.trim().is_empty() {
        return false;
    }
    let lower = texto.to_ascii_lowercase();
    texto.contains("error[E")
        || lower.contains("could not compile")
        || lower.contains("aborting due to")
        || lower.contains("error ts")
        || lower.contains("ts23")
        || lower.contains("ts25")
        || lower.contains("ts10")
        || lower.contains("syntaxerror")
        || lower.contains("build failed")
        || lower.contains("compilation failed")
        || lower.contains("failed to compile")
        || lower.contains("rolluperror")
        || lower.contains("failed to resolve import")
        || lower.contains("unexpected token")
        || lower.contains("svelte-check found")
        || lower.contains("no compiló")
        || lower.contains("error de compilación")
}

fn extraer_numero_antes_de(texto: &str, palabra: &str) -> Option<usize> {
    let tokens: Vec<&str> = texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect();
    for par in tokens.windows(2) {
        if par[1].to_ascii_lowercase().starts_with(palabra) {
            if let Ok(n) = par[0].parse::<usize>() {
                if n > 0 {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn contiene_palabra_ascii(texto: &str, palabra: &str) -> bool {
    let bytes = texto.as_bytes();
    let plen = palabra.len();
    let mut inicio = 0;
    while let Some(pos) = texto[inicio..].find(palabra) {
        let abs = inicio + pos;
        let izq = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let der = abs + plen == bytes.len() || !bytes[abs + plen].is_ascii_alphanumeric();
        if izq && der {
            return true;
        }
        inicio = abs + plen;
    }
    false
}
