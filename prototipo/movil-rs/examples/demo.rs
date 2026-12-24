//! Puerta con proyectos de mentira, en localhost, para probar la app en el simulador sin tocar Quimera.
//! Muestra el código por pantalla y aprueba sola a los dos segundos.
use movil_rs::{Consulta, Futuro, Motor, PUERTO, Pedido, Puerta, Rechazo, Respuesta};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

struct Demo(Mutex<Vec<Value>>);

fn proyectos() -> Vec<Value> {
    let fases = |estados: &[&str]| -> Vec<Value> {
        estados.iter().enumerate().map(|(i, e)| json!({ "id": format!("fase-{}", i + 1), "titulo": format!("Parte {} de la aplicación", i + 1), "estado": e })).collect()
    };
    vec![
        json!({ "id": "c", "titulo": "Cenit", "estado": "pausado", "fase_actual": 2, "fases": fases(&["verificada", "verificada", "pendiente", "pendiente"]), "acciones": [{ "accion": "continuar", "usa_cuota": true }] }),
        json!({ "id": "n", "titulo": "NetRadar", "estado": "atencion", "fase_actual": 1, "fases": fases(&["verificada", "atencion", "pendiente", "pendiente"]),
            "aviso": { "fase": "fase-2", "titulo": "Hay una pregunta por responder", "detalle": "Quimera necesita una respuesta tuya para seguir. Se responde en la Mac.",
                "pregunta": { "mision": "m-1", "texto": "¿Cómo querés ver los equipos de la red?\n1. Un mapa con la distancia aproximada.\n2. Una lista ordenada por señal.\n3. Las dos vistas, con un botón para cambiar." } },
            "acciones": [] }),
        json!({ "id": "b", "titulo": "Brújula Tica", "estado": "atencion", "fase_actual": 1, "fases": fases(&["verificada", "atencion", "pendiente", "pendiente", "pendiente"]),
            "aviso": { "fase": "fase-2", "titulo": "La revisión quedó incompleta", "detalle": "El cambio es muy grande y el revisor no pudo leerlo completo. Al volver a auditar se revisa por partes.", "revisor": "Claude" },
            "acciones": [{ "accion": "volver_a_auditar", "fase": "fase-2", "usa_cuota": true }] }),
        json!({ "id": "v", "titulo": "Vigilia de libros", "estado": "trabajando", "fase_actual": 2, "ahora": "Ejecutando las pruebas del reproductor.", "agente": "Codex",
            "fases": fases(&["verificada", "verificada", "en_curso", "pendiente", "pendiente", "pendiente"]),
            "acciones": [{ "accion": "pausar", "usa_cuota": false }, { "accion": "cancelar_fase", "fase": "fase-3", "usa_cuota": false }] }),
    ]
}

impl Motor for Demo {
    fn listar(&self) -> Futuro<Result<Value, String>> { let v = json!(*self.0.lock().unwrap()); Box::pin(async { Ok(v) }) }
    fn detalle(&self, id: String) -> Futuro<Result<Option<Value>, String>> {
        let v = self.0.lock().unwrap().iter().find(|p| p["id"] == id).cloned().map(|mut p| {
            let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
            p["inicio_ms"] = json!(ahora - ahora % 1_800_000);
            p["pasos"] = json!([{ "texto": "Crear la base", "estado": "hecho" }, { "texto": "Pulir", "estado": "en_curso" }]);
            p["eventos"] = json!([{ "texto": "Editó src/lib/reproductor.ts", "cantidad": 2, "fallo": false }, { "texto": "Pasaron 48 pruebas", "cantidad": 1, "fallo": false }]);
            p["pruebas_pasadas"] = json!(48);
            p["archivos_cambiados"] = json!(23);
            p
        });
        Box::pin(async { Ok(v) })
    }
    fn fase(&self, id: String, fase: String) -> Futuro<Result<Option<Value>, String>> {
        let v = self.0.lock().unwrap().iter().find(|p| p["id"] == id).and_then(|p| {
            let fases = p["fases"].as_array()?;
            let i = fases.iter().position(|f| f["id"] == fase)?;
            let mut f = fases[i].clone();
            let lista = f["estado"] == "verificada";
            f["posicion"] = json!(i + 1);
            f["total"] = json!(fases.len());
            f["agente"] = json!("Codex");
            f["revisor"] = json!("Claude");
            f["pasos"] = json!([{ "texto": "Crear la base", "estado": if lista { "hecho" } else { "en_curso" } }, { "texto": "Mostrar los datos en la pantalla principal", "estado": if lista { "hecho" } else { "pendiente" } }]);
            f["supuestos"] = json!([]);
            f["archivos"] = json!([]);
            f["capturas"] = json!([]);
            if lista {
                f["revision"] = json!("aprobada");
                f["pruebas_pasadas"] = json!(48);
                f["duracion_ms"] = json!(4_320_000);
                f["supuestos"] = json!(["Los datos se guardan solo en este equipo."]);
                f["archivos"] = json!([{ "ruta": "src/lib/reproductor/alineacion.ts", "agregadas": 212, "eliminadas": 18 }, { "ruta": "src/lib/datos.ts", "agregadas": 40, "eliminadas": 0 }]);
                f["total_archivos"] = json!(5);
                f["capturas"] = json!(["antes", "despues", "movil"]);
            }
            Some(f)
        });
        Box::pin(async { Ok(v) })
    }
    fn captura(&self, _: String, fase: String, cual: String) -> Futuro<Result<Option<Vec<u8>>, String>> {
        let png: Option<&[u8]> = match cual.as_str() {
            _ if fase != "fase-1" && fase != "fase-2" => None,
            "antes" => Some(include_bytes!("../../../marca/modo-claro-oscuro.png")),
            "despues" => Some(include_bytes!("../../../marca/quimera/app.png")),
            "movil" => Some(include_bytes!("../../iphone/Quimera/Assets.xcassets/AppIcon.appiconset/icono.png")),
            _ => None,
        };
        let png = png.map(<[u8]>::to_vec);
        Box::pin(async { tokio::time::sleep(Duration::from_millis(500)).await; Ok(png) })
    }
    fn actuar(&self, pedido: Pedido) -> Futuro<Result<(), Rechazo>> {
        println!("acción: {pedido:?}");
        let mut todos = self.0.lock().unwrap();
        let resultado = match todos.iter_mut().find(|p| p["id"] == pedido.proyecto) {
            Some(p) if p["acciones"].as_array().unwrap().iter().any(|a| a["accion"] == pedido.accion) => {
                let (estado, fase) = if pedido.accion == "pausar" || pedido.accion == "cancelar_fase" { ("pausado", "pendiente") } else { ("trabajando", "en_curso") };
                let i = p["fase_actual"].as_u64().unwrap() as usize;
                p["estado"] = json!(estado);
                p["fases"][i]["estado"] = json!(fase);
                p["aviso"] = Value::Null;
                p["ahora"] = if estado == "trabajando" { json!("Volviendo a trabajar.") } else { Value::Null };
                p["acciones"] = if estado == "pausado" { json!([{ "accion": "continuar", "usa_cuota": true }]) } else { json!([{ "accion": "pausar", "usa_cuota": false }]) };
                Ok(())
            }
            _ => Err(Rechazo::NoDisponible("El proyecto cambió y esa acción ya no está disponible.".into())),
        };
        Box::pin(async move { tokio::time::sleep(Duration::from_millis(900)).await; resultado })
    }
    fn cuotas(&self) -> Futuro<Result<Value, String>> {
        let ahora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(700)).await;
            Ok(json!([
                { "id": "codex:p", "agente": "Codex", "cuenta": "Predeterminada", "sesion": { "disponible": 46, "reinicio": ahora + 7_200 }, "semana": { "disponible": 8, "reinicio": ahora + 200_000 }, "motivo": null },
                { "id": "claude:p", "agente": "Claude", "cuenta": "Predeterminada", "sesion": { "disponible": 72, "reinicio": ahora + 9_000 }, "semana": { "disponible": 64, "reinicio": ahora + 300_000 }, "motivo": null },
                { "id": "claude:2", "agente": "Claude", "cuenta": "Trabajo", "sesion": { "disponible": 91, "reinicio": null }, "semana": null, "motivo": null },
                { "id": "agy:p", "agente": "Gravity", "cuenta": "Predeterminada", "sesion": null, "semana": null, "motivo": "No se pudo leer la cuota." }
            ]))
        })
    }
    fn preguntar(&self, c: Consulta) -> Futuro<Result<String, Rechazo>> {
        println!("pregunta: {c:?}");
        // Más que la espera normal del cliente, para comprobar que esta consulta aguanta.
        let espera = if c.pregunta.contains("lenta") { 14 } else { 2 };
        Box::pin(async move {
            tokio::time::sleep(Duration::from_secs(espera)).await;
            if c.pregunta.contains("ocupada") { return Err(Rechazo::NoDisponible("Claude está contestando otra pregunta. Probá en un momento.".into())); }
            Ok("Falta un paso de dos. La base ya está creada y ahora el agente termina la pantalla principal.\n\nLas 48 pruebas pasan, así que después de esto solo queda la revisión.".into())
        })
    }
    fn responder(&self, r: Respuesta) -> Futuro<Result<(), Rechazo>> {
        println!("respuesta: {r:?}");
        let mut todos = self.0.lock().unwrap();
        let resultado = match todos.iter_mut().find(|p| p["id"] == r.proyecto && p["aviso"]["pregunta"]["mision"] == r.mision) {
            Some(p) => {
                p["estado"] = json!("trabajando");
                p["fases"][1]["estado"] = json!("en_curso");
                p["aviso"] = Value::Null;
                p["ahora"] = json!("Leyendo tu respuesta.");
                p["acciones"] = json!([{ "accion": "pausar", "usa_cuota": false }]);
                Ok(())
            }
            None => Err(Rechazo::NoDisponible("Esa pregunta ya se respondió o cambió.".into())),
        };
        Box::pin(async move { tokio::time::sleep(Duration::from_millis(900)).await; resultado })
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let registro = std::env::temp_dir().join(format!("quimera-demo-{}.json", std::process::id()));
    let puerta = Puerta::nueva(&registro, "Mac de prueba", Arc::new(Demo(Mutex::new(proyectos())))).unwrap();
    let oyente = tokio::net::TcpListener::bind(("127.0.0.1", PUERTO)).await.unwrap();
    println!("{}", puerta.crear_codigo_para([127, 0, 0, 1].into()));
    let p = puerta.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(2)).await;
            if let Some(s) = p.estado().solicitud { p.aprobar(&s.id).unwrap(); println!("aprobado: {}", s.nombre); }
        }
    });
    axum::serve(oyente, puerta.router()).await.unwrap();
}
