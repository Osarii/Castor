use fiber_rs::{evidence::EvidenciaCorrida, objetivos::EstadoTarea, objetivos_store::{JsonObjetivosStore, ObjetivosStore}};
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}};
use tauri::Manager;

#[derive(Serialize)]
pub struct FilaConsumo {
    run_id: String,
    objetivo_id: Option<String>,
    objetivo_titulo: Option<String>,
    fase: Option<String>,
    fecha: Option<u64>,
    en_curso: bool,
    invocaciones: u32,
    recibos: Vec<fiber_rs::evidence::ReciboInvocacion>,
}

#[derive(Serialize)]
pub struct ListadoConsumo { filas: Vec<FilaConsumo>, ilegibles: usize }

fn leer_dir(dir: &Path, origen: &str, mapa: &HashMap<String, (String, String, String, bool)>, vistos: &mut HashSet<String>, filas: &mut Vec<FilaConsumo>, ilegibles: &mut usize) {
    let Ok(raiz) = std::fs::canonicalize(dir) else { return };
    let Ok(carpeta) = std::fs::canonicalize(dir.join(origen)) else { return };
    if !carpeta.starts_with(&raiz) { return }
    let Ok(entradas) = std::fs::read_dir(carpeta) else { return };
    for entrada in entradas.flatten() {
        let Ok(tipo) = entrada.file_type() else { *ilegibles += 1; continue };
        if !tipo.is_file() { continue }
        let ruta = entrada.path();
        if ruta.extension().and_then(|x| x.to_str()) != Some("json") { continue }
        let Some(id) = ruta.file_stem().and_then(|x| x.to_str()) else { *ilegibles += 1; continue };
        if uuid::Uuid::parse_str(id).is_err() { *ilegibles += 1; continue }
        let Ok(bytes) = std::fs::read(&ruta) else { *ilegibles += 1; continue };
        let Ok(ev) = serde_json::from_slice::<EvidenciaCorrida>(&bytes) else { *ilegibles += 1; continue };
        if ev.run_id != id || !vistos.insert(id.to_owned()) { continue }
        let relacion = mapa.get(id);
        let fecha = entrada.metadata().ok().and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs());
        filas.push(FilaConsumo {
            run_id: id.into(), objetivo_id: relacion.map(|r| r.0.clone()),
            objetivo_titulo: relacion.map(|r| r.1.clone()), fase: relacion.map(|r| r.2.clone()),
            fecha, en_curso: false, invocaciones: ev.provider_invocations, recibos: ev.receipts,
        });
    }
}

fn listar(dir: &Path) -> Result<ListadoConsumo, String> {
    let mut ilegibles = 0;
    // El almacén se suelta antes de leer las evidencias, que pueden ser grandes.
    let leidos = {
        let _turno = crate::objetivos::CERROJO.lock().unwrap_or_else(|e| e.into_inner());
        JsonObjetivosStore::abrir(dir).and_then(|store| store.listar())
    };
    let objetivos = match leidos {
        Ok(objetivos) => objetivos,
        Err(e) if e.starts_with("STORE_LOCKED:") => return Err(e),
        Err(_) => { ilegibles += 1; Vec::new() }
    };
    let mut mapa = HashMap::new();
    for objetivo in objetivos {
        for tarea in objetivo.tareas {
            for id in tarea.historial_misiones.iter().chain(tarea.uso_intentos.iter().map(|u| &u.mision)).chain(tarea.mision.iter()) {
                mapa.insert(id.clone(), (objetivo.id.clone(), objetivo.titulo.clone(), tarea.entrada.id.clone(), tarea.estado == EstadoTarea::EnCurso && tarea.mision.as_ref() == Some(id)));
            }
        }
    }
    let mut filas = Vec::new();
    let mut vistos = HashSet::new();
    leer_dir(dir, "objetivos-resultados", &mapa, &mut vistos, &mut filas, &mut ilegibles);
    leer_dir(dir, "evidence", &mapa, &mut vistos, &mut filas, &mut ilegibles);
    for (id, (objetivo_id, objetivo_titulo, fase, en_curso)) in mapa {
        if !vistos.contains(&id) {
            filas.push(FilaConsumo { run_id: id, objetivo_id: Some(objetivo_id), objetivo_titulo: Some(objetivo_titulo), fase: Some(fase), fecha: None, en_curso, invocaciones: 0, recibos: Vec::new() });
        }
    }
    filas.sort_by_key(|f| std::cmp::Reverse(f.fecha.unwrap_or(0)));
    Ok(ListadoConsumo { filas, ilegibles })
}

#[tauri::command]
pub async fn listar_consumo(app: tauri::AppHandle) -> Result<ListadoConsumo, String> {
    let dir = std::env::var_os("ORCHESTOR_DATA_DIR").map(PathBuf::from)
        .or_else(|| std::env::var_os("CASTOR_DATA_DIR").map(PathBuf::from))
        .unwrap_or(app.path().app_data_dir().map_err(|e| e.to_string())?.join("fiber"));
    tauri::async_runtime::spawn_blocking(move || {
        for _ in 0..20 {
            match listar(&dir) {
                Err(e) if e.starts_with("STORE_LOCKED:") => std::thread::sleep(std::time::Duration::from_millis(20)),
                resultado => return resultado,
            }
        }
        listar(&dir)
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archivos_corruptos_y_enlaces_no_tumban_listado() {
        let dir = std::env::temp_dir().join(format!("consumo-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("evidence")).unwrap();
        std::fs::write(dir.join("evidence").join(format!("{}.json", uuid::Uuid::new_v4())), "{").unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink("/etc/passwd", dir.join("evidence").join(format!("{}.json", uuid::Uuid::new_v4()))).unwrap();
        let mut filas = Vec::new();
        let mut vistos = HashSet::new();
        let mut ilegibles = 0;
        leer_dir(&dir, "evidence", &HashMap::new(), &mut vistos, &mut filas, &mut ilegibles);
        assert_eq!(ilegibles, 1);
        assert!(filas.is_empty());
        std::fs::write(dir.join("objetivos.json"), "{").unwrap();
        assert_eq!(listar(&dir).unwrap().ilegibles, 2);
        let _ = std::fs::remove_dir_all(dir);
    }
}
