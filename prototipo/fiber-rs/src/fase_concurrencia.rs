//! Reglas para decidir qué tareas del mismo plan pueden compartir una corrida.
use crate::mission::ManifiestoMision;
use crate::objetivos::{EstadoTarea, Objetivo};

/// Límite global local de fases a la vez (`concurrencia_fases.json`, el mismo ajuste de la app).
/// Sin archivo, o con un valor ilegible o fuera de 1..=4, no hay concurrencia.
pub fn limite_global(data: &std::path::Path) -> usize {
    std::fs::read(data.join("concurrencia_fases.json")).ok()
        .and_then(|b| serde_json::from_slice::<u8>(&b).ok())
        .filter(|n| (1..=4).contains(n))
        .map_or(1, usize::from)
}

pub fn write_scopes_disjuntos(a: &ManifiestoMision, b: &ManifiestoMision) -> bool {
    let cubre = |patron: &str, ruta: &str| {
        let patron = patron.trim_end_matches('*');
        if patron.is_empty() { true }
        else if patron.ends_with('/') { ruta.starts_with(patron) }
        else { ruta == patron || ruta.starts_with(&format!("{patron}/")) }
    };
    !a.assignments.iter().flat_map(|x| &x.write_scope).any(|x|
        b.assignments.iter().flat_map(|y| &y.write_scope).any(|y| cubre(x, y) || cubre(y, x)))
}

fn depende_de(objetivo: &Objetivo, desde: &str, buscada: &str, vistos: &mut Vec<String>) -> bool {
    if !vistos.iter().any(|v| v == desde) { vistos.push(desde.to_string()); }
    objetivo.tareas.iter().find(|t| t.entrada.id == desde).is_some_and(|t|
        t.entrada.depende_de.iter().any(|d| d == buscada || (!vistos.contains(d) && depende_de(objetivo, d, buscada, vistos))))
}

pub fn independientes(objetivo: &Objetivo, a: usize, b: usize) -> bool {
    let (Some(ta), Some(tb)) = (objetivo.tareas.get(a), objetivo.tareas.get(b)) else { return false };
    if depende_de(objetivo, &ta.entrada.id, &tb.entrada.id, &mut vec![])
        || depende_de(objetivo, &tb.entrada.id, &ta.entrada.id, &mut vec![]) { return false; }
    let (Some(va), Some(vb)) = (
        ta.entrada.variantes.get(ta.variante),
        tb.entrada.variantes.get(tb.variante),
    ) else {
        return false;
    };
    let (Ok(ma), Ok(mb)) = (
        serde_json::from_value::<ManifiestoMision>(va.manifiesto.clone()),
        serde_json::from_value::<ManifiestoMision>(vb.manifiesto.clone()),
    ) else { return false };
    ma.project.id == mb.project.id && write_scopes_disjuntos(&ma, &mb)
}

/// Dos tareas pueden correr a la vez si no hay dependencia transitiva entre ellas y, de ser
/// del mismo proyecto, sus alcances de escritura son disjuntos (tareas de otro proyecto no chocan).
pub fn concurrentes(objetivo: &Objetivo, a: usize, b: usize) -> bool {
    let (Some(ta), Some(tb)) = (objetivo.tareas.get(a), objetivo.tareas.get(b)) else { return false };
    if depende_de(objetivo, &ta.entrada.id, &tb.entrada.id, &mut vec![])
        || depende_de(objetivo, &tb.entrada.id, &ta.entrada.id, &mut vec![]) { return false; }
    let manifiesto = |t: &crate::objetivos::Tarea| t.entrada.variantes.get(t.variante)
        .and_then(|v| serde_json::from_value::<ManifiestoMision>(v.manifiesto.clone()).ok());
    let (Some(ma), Some(mb)) = (manifiesto(ta), manifiesto(tb)) else { return false };
    ma.project.id != mb.project.id || write_scopes_disjuntos(&ma, &mb)
}

/// La tarea `indice` es compatible con todas las que ya están en curso en el objetivo.
pub fn elegible_concurrente(objetivo: &Objetivo, indice: usize) -> bool {
    objetivo.tareas.iter().enumerate().all(|(otro, tarea)|
        otro == indice || tarea.estado != EstadoTarea::EnCurso || concurrentes(objetivo, indice, otro))
}

pub fn elegibles(objetivo: &Objetivo, indice: usize) -> bool {
    objetivo.tareas.iter().enumerate().all(|(otro, tarea)|
        otro == indice || tarea.estado != EstadoTarea::EnCurso || independientes(objetivo, indice, otro))
}

pub fn cuenta_para_tarea(objetivo: &Objetivo, indice: usize) -> [Option<String>; 3] {
    let tarea = &objetivo.tareas[indice];
    let agente = tarea
        .entrada
        .variantes
        .get(tarea.variante)
        .map(|v| v.agente.as_str())
        .unwrap_or("");
    let mut cuentas = [objetivo.cuenta_codex.clone(), objetivo.cuenta_claude.clone(), objetivo.cuenta_agy.clone()];
    if let Some(id) = &tarea.cuenta {
        let i = match agente { "codex" => 0, "claude" => 1, "agy" | "antigravity" => 2, _ => return cuentas };
        cuentas[i] = Some(id.clone());
    }
    cuentas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objetivos::{Modo, NuevoObjetivo, Politica, TareaInput, Variante};
    use serde_json::json;

    fn plan(scopes: [&str; 2], deps: Vec<String>) -> Objetivo {
        let tarea = |id: &str, scope: &str, depende_de: Vec<String>| TareaInput {
            id: id.into(), criterio: id.into(), depende_de, revision_manual: false, archivos_aceptacion: vec![],
            prueba_aceptacion: None, cuenta: None,
            variantes: vec![Variante { agente: "codex".into(), manifiesto: json!({
                "schema":"orchestor.mission/v1", "project":{"id":"p","repo":"/tmp/p","base_commit":"0123456789abcdef0123456789abcdef01234567","test_command":"true"},
                "objective":id, "assignments":[{"id":"a","agent":"codex","write_scope":[scope]}], "authorized_files":[scope], "budget":{"max_provider_invocations":1,"max_repairs":0}
            }) }],
        };
        NuevoObjetivo { cuenta_codex:None, cuenta_claude:None, cuenta_agy:None, solicitud_id:uuid::Uuid::new_v4().to_string(), titulo:"plan".into(), politica:Politica{modo:Modo::AutonomoControlado,..Default::default()}, tareas:vec![tarea("a",scopes[0],vec![]), tarea("b",scopes[1],deps)] }.construir()
    }

    #[test]
    fn dependencias_y_alcances_deciden_si_dos_fases_pueden_concurrir() {
        let total = plan(["**", "index.html"], vec![]);
        assert!(!concurrentes(&total, 0, 1));
        let mut p = plan(["src/a.rs", "src/b.rs"], vec![]);
        p.tareas[0].estado = EstadoTarea::EnCurso;
        assert!(elegibles(&p, 1));
        let mut d = plan(["src/a.rs", "src/b.rs"], vec!["a".into()]);
        d.tareas[0].estado = EstadoTarea::EnCurso;
        assert!(!elegibles(&d, 1));
        let mut s = plan(["src/shared/", "src/shared/file.rs"], vec![]);
        s.tareas[0].estado = EstadoTarea::EnCurso;
        assert!(!elegibles(&s, 1));
    }
}
