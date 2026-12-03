//! Texto de misión: conserva los detalles completos y usa el espacio restante para el nombre.
use crate::mission::MAX_OBJECTIVE_CHARS;

pub fn componer(nombre: &str, detalle: &str) -> String {
    let nombre = nombre.trim();
    if nombre.is_empty() || detalle.contains(nombre) {
        return detalle.to_owned();
    }
    let espacio = MAX_OBJECTIVE_CHARS.saturating_sub(detalle.chars().count());
    let etiquetas = "Objetivo: \n\nDetalles: ";
    if espacio <= etiquetas.chars().count() {
        return detalle.to_owned();
    }
    let nombre: String = nombre.chars().take(espacio - etiquetas.chars().count()).collect();
    format!("Objetivo: {nombre}\n\nDetalles: {detalle}")
}

/// Se aplica solo a objetivos nuevos, después de calcular la firma de la solicitud.
pub fn completar(objetivo: &mut crate::objetivos::Objetivo) -> Result<(), String> {
    for tarea in &mut objetivo.tareas {
        for variante in &mut tarea.entrada.variantes {
            let mut m: crate::mission::ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| e.to_string())?;
            m.objective = componer(&objetivo.titulo, &m.objective);
            crate::mission::validar_manifiesto(&m)?;
            variante.manifiesto = serde_json::to_value(m).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entrada() -> crate::objetivos::NuevoObjetivo {
        serde_json::from_value(serde_json::json!({
            "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo": "Tienda de airpods",
            "tareas": [{"id":"principal", "criterio":"Animaciones smooth, React y pedidos", "variantes":[{
                "agente":"codex", "manifiesto": {
                    "schema":"orchestor.mission/v1", "objective":"Animaciones smooth, React y pedidos",
                    "project":{"id":"p", "repo":"/tmp/p", "base_commit":"a".repeat(40)},
                    "authorized_files":["src/a.rs"],
                    "assignments":[{"id":"a", "agent":"codex", "write_scope":["src/a.rs"]}]
                }
            }]}]
        })).unwrap()
    }

    #[test]
    fn nuevo_manifiesto_recibe_nombre_sin_cambiar_firma_y_heredado_se_lee_igual() {
        use crate::objetivos_store::{JsonObjetivosStore, ObjetivosStore};
        let entrada = entrada();
        let firma = crate::contracts::sha256_hex(&serde_json::to_string(&entrada).unwrap());
        let viejo = entrada.clone().construir();
        let mut nuevo = entrada.construir();
        completar(&mut nuevo).unwrap();
        assert_eq!(nuevo.firma_solicitud, firma);
        let m: crate::mission::ManifiestoMision = serde_json::from_value(nuevo.tareas[0].entrada.variantes[0].manifiesto.clone()).unwrap();
        assert!(m.objective.contains("airpods"));
        assert!(m.objective.contains("React y pedidos"));
        let data = std::env::temp_dir().join(format!("texto-objetivo-{}", uuid::Uuid::new_v4()));
        {
            let mut store = JsonObjetivosStore::abrir_escritura(&data).unwrap();
            store.crear(&viejo).unwrap();
        }
        let leido = JsonObjetivosStore::obtener_solo_lectura(&data, &viejo.id).unwrap();
        assert_eq!(leido, viejo);
        assert_eq!(leido.firma_solicitud, firma);
        assert!(!leido.tareas[0].entrada.variantes[0].manifiesto["objective"].as_str().unwrap().contains("airpods"));
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn nombre_y_detalle_sin_repetir() {
        let texto = componer("Tienda de airpods", "Animaciones smooth, React y pedidos");
        assert!(texto.contains("airpods"));
        assert!(texto.ends_with("Animaciones smooth, React y pedidos"));
        assert_eq!(componer("airpods", "airpods"), "airpods");
        assert_eq!(componer("airpods", "Vender airpods con pedidos"), "Vender airpods con pedidos");
    }

    #[test]
    fn limite_unicode_recorta_nombre_y_nunca_detalle() {
        for n in [0, 1175, 1180, 1199, 1200] {
            let detalle = "é".repeat(n);
            let texto = componer(&"🦫".repeat(200), &detalle);
            assert!(texto.chars().count() <= MAX_OBJECTIVE_CHARS);
            assert!(texto.ends_with(&detalle));
        }
        // Un detalle inválido se conserva para que el validador lo rechace, nunca se trunca.
        assert_eq!(componer("nombre", &"x".repeat(1201)), "x".repeat(1201));
    }
}
