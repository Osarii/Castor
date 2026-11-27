use serde_json::{json, Value};

// Se leen campos individuales para que ningún error de deserialización repita el valor.
#[tauri::command]
pub async fn secretos(accion: String, datos: Value) -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let campo = |nombre: &str| datos.get(nombre).and_then(Value::as_str).ok_or_else(|| format!("Falta {nombre}"));
        match accion.as_str() {
            "guardar" => { fiber_rs::secretos::guardar(campo("nombre")?, campo("valor")?)?; Ok(json!({"ok":true})) }
            "listar" => { let (nombres, permisos) = fiber_rs::secretos::listar(); Ok(json!({"nombres":nombres,"permisos":permisos})) }
            "borrar" => { fiber_rs::secretos::borrar(campo("nombre")?); Ok(json!({"ok":true})) }
            "aprobar" => { fiber_rs::secretos::aprobar(campo("nombre")?, campo("objetivo")?, campo("tarea")?, campo("destino")?, datos.get("confirmado") == Some(&Value::Bool(true)))?; Ok(json!({"ok":true})) }
            "revocar" => { fiber_rs::secretos::revocar(campo("nombre")?, campo("objetivo")?, campo("tarea")?, campo("destino")?); Ok(json!({"ok":true})) }
            _ => Err("Acción de claves desconocida".into()),
        }
    }).await.map_err(|_| "Fallo interno al acceder a las claves".to_string())?
}
