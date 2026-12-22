//! Adaptador de lectura: misma consulta y vínculo de proyecto que `objetivos`.
use serde_json::{Value, json};
use std::{collections::BTreeMap, path::Path};

pub(super) fn leer(datos: &Path) -> Result<BTreeMap<String, Value>, String> {
    let objetivos = fiber_rs::objetivos_store::JsonObjetivosStore::listar_solo_lectura(datos)?;
    let mut fases = BTreeMap::new();
    for o in objetivos {
        for t in &o.tareas {
            let proyecto = t
                .entrada
                .variantes
                .get(t.variante)
                .and_then(|v| v.manifiesto.pointer("/project/id"))
                .and_then(Value::as_str)
                .unwrap_or(&o.id);
            let mut estado = serde_json::to_value(&t.estado).map_err(|e| e.to_string())?;
            if estado == "fallida_auditoria" {
                estado = json!("fallida");
            }
            fases.insert(
                format!("{}/{}", o.id, t.entrada.id),
                json!({
                    "proyecto_id": proyecto, "objetivo_id": o.id, "id": t.entrada.id,
                    "titulo": t.entrada.criterio, "estado": estado, "intentos": t.intentos,
                }),
            );
        }
    }
    Ok(fases)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use fiber_rs::{
        objetivos::{EstadoTarea, NuevoObjetivo},
        objetivos_store::{ObjetivosStore, StorePorOperacion},
    };
    #[test]
    fn lee_estado_real_y_proyecto_del_manifiesto_sin_ejecutar_fases() {
        let datos = std::env::temp_dir().join(format!("quimera-fases-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&datos).unwrap();
        let entrada: NuevoObjetivo = serde_json::from_value(json!({
            "solicitud_id": uuid::Uuid::new_v4().to_string(), "titulo":"Lectura",
            "politica":{"modo":"supervisado","intentos_por_agente":1,"intentos_totales":2,"sustituciones":0,"estancamiento":1},
            "tareas":[{"id":"fase", "criterio":"Revisar", "variantes":[{"agente":"codex", "manifiesto":{"project":{"id":"proyecto"}}}]}]
        })).unwrap();
        let mut o = entrada.construir();
        o.tareas[0].estado = EstadoTarea::Verificada;
        StorePorOperacion::nuevo(datos.clone()).crear(&o).unwrap();
        let fases = leer(&datos).unwrap();
        let f = &fases[&format!("{}/fase", o.id)];
        assert_eq!(f["proyecto_id"], "proyecto");
        assert_eq!(f["estado"], "verificada");
        assert_eq!(f["titulo"], "Revisar");
        std::fs::remove_dir_all(datos).unwrap();
    }
}
