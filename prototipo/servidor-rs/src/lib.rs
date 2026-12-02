use axum::{
    Json, Router,
    body::Bytes,
    extract::{Path, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    path::Path as FilePath,
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Clone)]
pub struct Servidor {
    db: Arc<Mutex<Connection>>,
}
type Resultado = Result<Json<Value>, (StatusCode, Json<Value>)>;
fn fallo(c: StatusCode, m: &str) -> (StatusCode, Json<Value>) {
    (c, Json(json!({"error":m})))
}
fn interno() -> (StatusCode, Json<Value>) {
    fallo(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Error interno del servidor",
    )
}
async fn en_bloqueo<T: Send + 'static, F>(f: F) -> Result<T, (StatusCode, Json<Value>)>
where
    F: FnOnce() -> Result<T, (StatusCode, Json<Value>)> + Send + 'static,
{
    tokio::task::spawn_blocking(f).await.map_err(|_| interno())?
}
fn migrar_resumen_sesiones(db: &Connection) -> Result<(), String> {
    let tiene_col: bool = db
        .prepare("PRAGMA table_info(sesiones)").map_err(|e| e.to_string())?
        .query_map([], |r| r.get::<_, String>(1)).map_err(|e| e.to_string())?
        .filter_map(Result::ok).any(|c| c == "resumen_json");
    if !tiene_col {
        db.execute("ALTER TABLE sesiones ADD COLUMN resumen_json TEXT", []).map_err(|e| e.to_string())?;
    }
    let pendientes: Vec<(i64, String, String, String)> = db
        .prepare("SELECT usuario_id, id, documento_json, estado FROM sesiones WHERE resumen_json IS NULL")
        .map_err(|e| e.to_string())?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
    for (uid, id, doc, est) in pendientes {
        if let Ok(v) = serde_json::from_str::<Value>(&doc) {
            db.execute("UPDATE sesiones SET resumen_json=?1 WHERE usuario_id=?2 AND id=?3", params![resumen(&v, &est).to_string(), uid, id])
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
fn ahora() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}
fn texto<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn objeto(v: &Value) -> bool {
    v.is_object()
}
fn no_blanco(s: &str) -> bool {
    !s.trim().is_empty()
}

/// Restringe permisos de archivos/carpetas locales en Unix (ISO/IEC 27001 A.8.24).
#[cfg(unix)]
fn restringir_permisos_unix(ruta: &FilePath, modo: u32) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    if ruta.as_os_str().is_empty() {
        return Ok(());
    }
    std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(modo))
        .map_err(|e| e.to_string())
}

#[cfg(not(unix))]
fn restringir_permisos_unix(_ruta: &FilePath, _modo: u32) -> Result<(), String> {
    Ok(())
}

impl Servidor {
    pub fn abrir(ruta: &FilePath) -> Result<Self, String> {
        if let Some(dir) = ruta.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            restringir_permisos_unix(dir, 0o700)?;
        }
        let db = Connection::open(ruta).map_err(|e| e.to_string())?;
        restringir_permisos_unix(ruta, 0o600)?;
        db.busy_timeout(Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        db.execute_batch("PRAGMA journal_mode=WAL;
            PRAGMA synchronous=NORMAL;
            PRAGMA foreign_keys=ON;
            CREATE TABLE IF NOT EXISTS usuarios(id INTEGER PRIMARY KEY, nombre TEXT NOT NULL UNIQUE, token_hash TEXT NOT NULL UNIQUE, activo INTEGER NOT NULL DEFAULT 1);
            CREATE TABLE IF NOT EXISTS sesiones(usuario_id INTEGER NOT NULL, id TEXT NOT NULL, documento_json TEXT NOT NULL, estado TEXT NOT NULL, recibida TEXT NOT NULL, proyecto_id TEXT, resumen_json TEXT, PRIMARY KEY(usuario_id,id));
            CREATE TABLE IF NOT EXISTS proyectos(usuario_id INTEGER NOT NULL, id TEXT NOT NULL, sesion_id TEXT, datos_json TEXT NOT NULL, creado TEXT NOT NULL, PRIMARY KEY(usuario_id,id), UNIQUE(usuario_id,sesion_id));
            CREATE TABLE IF NOT EXISTS dispositivos(usuario_id INTEGER NOT NULL, id TEXT NOT NULL, nombre TEXT NOT NULL, sistema TEXT NOT NULL, ultimo_latido TEXT NOT NULL, PRIMARY KEY(usuario_id,id));
            CREATE INDEX IF NOT EXISTS idx_sesiones_usuario_estado_recibida ON sesiones(usuario_id, estado, recibida DESC, id ASC);
            CREATE INDEX IF NOT EXISTS idx_sesiones_usuario_recibida ON sesiones(usuario_id, recibida DESC, id ASC);
            CREATE INDEX IF NOT EXISTS idx_proyectos_usuario_creado ON proyectos(usuario_id, creado DESC, id ASC);")
            .map_err(|e| e.to_string())?;
        migrar_resumen_sesiones(&db)?;
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
        })
    }
    pub fn crear_cuenta(&self, nombre: &str, token: &str) -> Result<(), String> {
        if !no_blanco(nombre) || token.is_empty() {
            return Err("Nombre y token requeridos".into());
        }
        let hash = format!("{:x}", Sha256::digest(token.as_bytes()));
        self.db
            .lock()
            .map_err(|e| e.to_string())?
            .execute(
                "INSERT INTO usuarios(nombre,token_hash) VALUES(?1,?2)",
                params![nombre.trim(), hash],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn tiene_cuentas(&self) -> Result<bool, String> {
        self.db
            .lock()
            .map_err(|e| e.to_string())?
            .query_row("SELECT EXISTS(SELECT 1 FROM usuarios)", [], |r| r.get(0))
            .map_err(|e| e.to_string())
    }
    fn usuario(&self, headers: &HeaderMap) -> Result<i64, (StatusCode, Json<Value>)> {
        let token = headers
            .get("authorization")
            .and_then(|x| x.to_str().ok())
            .and_then(|s| {
                s.get(..7)
                    .filter(|p| p.eq_ignore_ascii_case("Bearer "))
                    .map(|_| s[7..].trim())
            })
            .unwrap_or("");
        if token.is_empty() {
            return Err(fallo(
                StatusCode::UNAUTHORIZED,
                "Se requiere token de autenticación",
            ));
        }
        let hash = format!("{:x}", Sha256::digest(token.as_bytes()));
        let db = self.db.lock().map_err(|_| interno())?;
        let u: Option<(i64, i64)> = db
            .query_row(
                "SELECT id,activo FROM usuarios WHERE token_hash=?1",
                [hash],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|_| interno())?;
        match u {
            Some((id, 1)) => Ok(id),
            Some(_) => Err(fallo(StatusCode::FORBIDDEN, "Usuario inactivo o revocado")),
            None => Err(fallo(StatusCode::UNAUTHORIZED, "Token inválido")),
        }
    }
    pub fn router(self) -> Router {
        Router::new()
            .route("/health", get(|| async { Json(json!({"status":"ok"})) }))
            .route("/sesiones", get(listar_sesiones).post(crear_sesion))
            .route("/sesiones/{id}", get(detalle_sesion))
            .route(
                "/sesiones/{id}/aceptar",
                axum::routing::post(aceptar_sesion),
            )
            .route(
                "/sesiones/{id}/descartar",
                axum::routing::post(descartar_sesion),
            )
            .route("/proyectos", get(listar_proyectos).post(crear_proyecto))
            .route("/proyectos/{id}", get(detalle_proyecto).delete(eliminar_proyecto))
            .route("/dispositivos", get(listar_dispositivos))
            .route("/dispositivos/latido", axum::routing::post(latido))
            .route("/search", axum::routing::post(buscar_casos))
            .fallback(|| async { fallo(StatusCode::NOT_FOUND, "Ruta no encontrada") })
            .layer(middleware::from_fn(solo_clientes_nativos))
            .with_state(self)
    }
}

async fn solo_clientes_nativos(req: Request, next: Next) -> Response {
    // El cliente Tauri llama a esta API por HTTP desde Rust, sin Origin.
    if req.headers().contains_key(axum::http::header::ORIGIN) {
        return fallo(StatusCode::FORBIDDEN, "Origen de navegador no admitido").into_response();
    }
    next.run(req).await
}
pub async fn servir(escucha: tokio::net::TcpListener, servidor: Servidor) -> std::io::Result<()> {
    axum::serve(escucha, servidor.router()).await
}
fn cuerpo(
    headers: &HeaderMap,
    bytes: &Bytes,
    max: usize,
) -> Result<Value, (StatusCode, Json<Value>)> {
    if !headers
        .get("content-type")
        .and_then(|x| x.to_str().ok())
        .is_some_and(|s| {
            s.split(';')
                .next()
                .is_some_and(|t| t.trim() == "application/json")
        })
    {
        return Err(fallo(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "Se requiere Content-Type application/json",
        ));
    }
    if bytes.len() > max {
        return Err(fallo(
            StatusCode::PAYLOAD_TOO_LARGE,
            "El cuerpo supera el límite permitido",
        ));
    }
    serde_json::from_slice(bytes).map_err(|_| fallo(StatusCode::BAD_REQUEST, "JSON inválido"))
}
fn validar_sesion(v: &Value) -> Result<(), String> {
    if !objeto(v) {
        return Err("el documento debe ser un objeto JSON".into());
    }
    for k in [
        "formato",
        "id",
        "creada",
        "cliente",
        "dispositivo",
        "transcripcion",
        "requisitos",
        "origen",
    ] {
        if v.get(k).is_none() {
            return Err(format!("falta campo raíz requerido: {k}"));
        }
    }
    if v.get("fde").is_some() {
        return Err("la cuenta del FDE no debe enviarse en el JSON".into());
    }
    if texto(v, "formato") != "castor.sesion/v1" {
        return Err(format!("formato inválido: {:?}", texto(v, "formato")));
    }
    if uuid::Uuid::parse_str(texto(v, "id")).is_err() {
        return Err(format!("id no es un UUID válido: {:?}", texto(v, "id")));
    }
    if DateTime::parse_from_rfc3339(texto(v, "creada")).is_err() {
        return Err(format!(
            "creada no cumple ISO 8601: {:?}",
            texto(v, "creada")
        ));
    }
    let c = &v["cliente"];
    let d = &v["dispositivo"];
    if !no_blanco(texto(c, "nombre")) {
        return Err("cliente.nombre es requerido y no puede ser solo espacios".into());
    }
    if !no_blanco(texto(d, "id")) || !no_blanco(texto(d, "nombre")) {
        return Err(
            "dispositivo.id y dispositivo.nombre son requeridos y no pueden ser solo espacios"
                .into(),
        );
    }
    if !["windows", "mac"].contains(&texto(d, "sistema")) {
        return Err(format!(
            "dispositivo.sistema inválido: {:?}",
            texto(d, "sistema")
        ));
    }
    let t = &v["transcripcion"];
    let turnos = t["turnos"]
        .as_array()
        .filter(|a| !a.is_empty())
        .ok_or("transcripcion.turnos no puede estar vacío")?;
    if t["descartados_eco"].as_u64().is_none() {
        return Err("transcripcion.descartados_eco debe ser un entero >= 0".into());
    }
    for (i, x) in turnos.iter().enumerate() {
        if x.get("t").is_none() {
            return Err(format!("turno {i}: falta el campo requerido t"));
        }
        if !["fde", "emp", "sin_pista"].contains(&texto(x, "quien"))
            || !no_blanco(texto(x, "texto"))
            || !(x["t"].is_null() || x["t"].as_str().is_some())
        {
            return Err(format!("turno {i}: datos inválidos"));
        }
    }
    let r = &v["requisitos"];
    if texto(r, "formato") != "weir.requirements/v1" {
        return Err(format!(
            "requisitos.formato inválido: {:?}",
            texto(r, "formato")
        ));
    }
    let items = r["items"]
        .as_array()
        .ok_or("requisitos.items es requerido")?;
    for (i, x) in items.iter().enumerate() {
        let tipo = texto(x, "tipo");
        if ![
            "requisito",
            "proceso",
            "dolor",
            "supuesto",
            "contradiccion",
            "pregunta_pendiente",
            "fuera_de_alcance",
        ]
        .contains(&tipo)
        {
            return Err(format!("item {i}: tipo inválido {tipo:?}"));
        }
        if !no_blanco(texto(x, "texto")) || !no_blanco(texto(x, "cita")) {
            return Err(format!(
                "item {i}: texto y cita son requeridos y no pueden ser solo espacios"
            ));
        }
        let esperado = if tipo == "supuesto" {
            "supuesto"
        } else {
            "dicho"
        };
        if texto(x, "estado") != esperado {
            return Err(format!(
                "item {i} ({tipo}): se esperaba estado {esperado:?}, tiene {:?}",
                texto(x, "estado")
            ));
        }
        if !x["confirmado"].is_boolean() {
            return Err(format!("item {i}: confirmado es requerido"));
        }
        if !x["pregunta"].is_string() {
            return Err(format!("item {i}: pregunta es requerida"));
        }
        if tipo == "requisito"
            && (!no_blanco(texto(x, "criterio_aceptacion"))
                || !["si", "no"].contains(&texto(x, "medible_por_motor")))
        {
            return Err(format!(
                "item {i}: requisito requiere criterio_aceptacion y medible_por_motor"
            ));
        }
        if tipo == "contradiccion" && !no_blanco(texto(x, "cita2")) {
            return Err(format!("item {i}: contradiccion requiere cita2"));
        }
    }
    if !no_blanco(texto(&v["origen"], "bot_version")) {
        return Err("origen.bot_version es requerido y no puede ser solo espacios".into());
    }
    if !["pistas", "una_pista", "demo"].contains(&texto(&v["origen"], "modo")) {
        return Err(format!(
            "origen.modo inválido: {:?}",
            texto(&v["origen"], "modo")
        ));
    }
    Ok(())
}
fn resumen(v: &Value, estado: &str) -> Value {
    let mut tipos = json!({"requisito":0,"proceso":0,"dolor":0,"supuesto":0,"contradiccion":0,"pregunta_pendiente":0,"fuera_de_alcance":0});
    let items = v["requisitos"]["items"]
        .as_array()
        .expect("sesión validada");
    for x in items {
        let t = texto(x, "tipo");
        tipos[t] = json!(tipos[t].as_i64().unwrap_or(0) + 1);
    }
    json!({"id":v["id"],"cliente":v["cliente"],"creada":v["creada"],"estado":estado,"hallazgos":items.len(),"por_tipo":tipos,"contradicciones":tipos["contradiccion"]})
}
fn proyecto_sesion(v: &Value) -> Value {
    let nombre = texto(&v["cliente"], "nombre");
    let items = v["requisitos"]["items"]
        .as_array()
        .expect("sesión validada");
    let nr = items
        .iter()
        .filter(|x| texto(x, "tipo") == "requisito")
        .count();
    let nc = items
        .iter()
        .filter(|x| texto(x, "tipo") == "contradiccion")
        .count();
    let primero = items
        .iter()
        .find(|x| texto(x, "tipo") == "requisito")
        .map(|x| texto(x, "texto"))
        .unwrap_or("");
    let pregunta = items
        .iter()
        .filter_map(|x| x["pregunta"].as_str())
        .find(|x| !x.is_empty())
        .unwrap_or("");
    let plural = if nr == 1 {
        "1 requisito".to_string()
    } else {
        format!("{nr} requisitos")
    };
    let resumen = if no_blanco(texto(&v["borrador_s0"], "resumen")) {
        texto(&v["borrador_s0"], "resumen").to_string()
    } else if !primero.is_empty() {
        format!("Implementar {plural}: {}", primero.trim_end_matches('.'))
    } else {
        format!("Implementar {plural}")
    };
    let mut filas_p = vec![json!({"dt":"Etapa","dd":"2 de 4 · requisitos"})];
    let mut filas_e = vec![json!({"dt":"Resultado","dd":plural})];
    if nc > 0 {
        let alerta = json!({"dt":"Ojo","dd":if nc==1{"1 contradicción".to_string()}else{format!("{nc} contradicciones")},"alerta":true});
        filas_p.push(alerta.clone());
        filas_e.push(alerta);
    }
    let filas_r = if pregunta.is_empty() {
        vec![]
    } else {
        vec![json!({"dt":"Por aclarar","dd":pregunta,"alerta":true})]
    };
    let iniciales: String = nombre
        .split_whitespace()
        .filter(|p| {
            !["la", "el", "los", "las", "de", "del", "y", "e", "en"]
                .contains(&p.to_lowercase().as_str())
        })
        .filter_map(|p| p.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect();
    let iniciales = if iniciales.is_empty() {
        "PR".to_string()
    } else {
        iniciales
    };
    json!({"id":format!("proy-{}",texto(v,"id")),"sesion_id":v["id"],"nombre":nombre,"cliente":v["cliente"],"dispositivo_id":v["dispositivo"]["id"],"dispositivo":v["dispositivo"]["id"],"iniciales":iniciales,"color":"#7CB342","estado":"nuevo","estado_texto":"Requisitos listos","subtitulo":"Requisitos listos","creado":ahora(),"resumen":{"texto":resumen,"pasos":2,"filas":filas_p},"etapas":[{"id":"e1","tipo":"ENTREVISTA","estado":"ok","titulo":format!("Entrevista con {nombre}"),"meta":v["origen"]["modo"],"resumen":{"texto":"Sesión importada desde el bot de reuniones.","filas":filas_e}},{"id":"e2","tipo":"REQUISITOS","estado":"curso","mono":nr.to_string(),"titulo":format!("Lo que necesita {nombre}"),"meta":if nc==0{plural}else if nc==1{"1 contradicción abierta".into()}else{format!("{nc} contradicciones abiertas")},"arista":"ok","resumen":{"texto":if primero.is_empty(){resumen}else{primero.to_string()},"filas":filas_r}}],"tareas":[{"id":"t1","texto":"Transcripción de la entrevista","estado":"hecha","cuando":"ahora"}]})
}
fn resumen_desde_guardado(resumen_json: &str, estado: &str) -> Result<Value, (StatusCode, Json<Value>)> {
    let mut v: Value = serde_json::from_str(resumen_json).map_err(|_| interno())?;
    v["estado"] = json!(estado);
    Ok(v)
}
async fn crear_sesion(State(s): State<Servidor>, h: HeaderMap, b: Bytes) -> Response {
    en_bloqueo(move || -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
        let uid = s.usuario(&h)?;
        let v = cuerpo(&h, &b, 2 * 1024 * 1024)?;
        validar_sesion(&v).map_err(|e| fallo(StatusCode::BAD_REQUEST, &e))?;
        let db = s.db.lock().map_err(|_| interno())?;
        let previa: Option<(String, String)> = db
            .query_row(
                "SELECT documento_json,estado FROM sesiones WHERE usuario_id=?1 AND id=?2",
                params![uid, texto(&v, "id")],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(|_| interno())?;
        if let Some((doc, estado)) = previa {
            let anterior: Value = serde_json::from_str(&doc).map_err(|_| interno())?;
            if anterior != v {
                return Err(fallo(
                    StatusCode::CONFLICT,
                    "ya existe una sesión con ese id y contenido distinto",
                ));
            }
            return Ok((StatusCode::OK, Json(resumen(&v, &estado))));
        }
        let res = resumen(&v, "pendiente");
        db.execute(
            "INSERT INTO sesiones(usuario_id,id,documento_json,estado,recibida,resumen_json) VALUES(?1,?2,?3,'pendiente',?4,?5)",
            params![uid, texto(&v, "id"), v.to_string(), ahora(), res.to_string()],
        )
        .map_err(|_| interno())?;
        Ok((StatusCode::CREATED, Json(res)))
    })
    .await
    .into_response()
}
async fn listar_sesiones(
    State(s): State<Servidor>,
    h: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let estado = q.get("estado").map(String::as_str).unwrap_or("");
        if !estado.is_empty() && !["pendiente", "aceptada", "descartada"].contains(&estado) {
            return Err(fallo(StatusCode::BAD_REQUEST, "estado de sesión inválido"));
        }
        let db = s.db.lock().map_err(|_| interno())?;
        let filas: Vec<(String, String)> = if estado.is_empty() {
            let mut stmt = db
                .prepare("SELECT resumen_json,estado FROM sesiones WHERE usuario_id=?1 ORDER BY recibida DESC,id ASC")
                .map_err(|_| interno())?;
            stmt.query_map([uid], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                .map_err(|_| interno())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| interno())?
        } else {
            let mut stmt = db
                .prepare("SELECT resumen_json,estado FROM sesiones WHERE usuario_id=?1 AND estado=?2 ORDER BY recibida DESC,id ASC")
                .map_err(|_| interno())?;
            stmt.query_map(params![uid, estado], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                .map_err(|_| interno())?
                .collect::<Result<Vec<_>, _>>()
                .map_err(|_| interno())?
        };
        let mut out = Vec::with_capacity(filas.len());
        for (res_json, est) in filas {
            out.push(resumen_desde_guardado(&res_json, &est)?);
        }
        Ok(Json(json!({"sesiones":out})))
    })
    .await
}
async fn detalle_sesion(
    State(s): State<Servidor>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let db = s.db.lock().map_err(|_| interno())?;
        let row:Option<(String,String,String,Option<String>)>=db.query_row("SELECT documento_json,estado,recibida,proyecto_id FROM sesiones WHERE usuario_id=?1 AND id=?2",params![uid,id],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?))).optional().map_err(|_|interno())?;
        let (doc, estado, recibida, pid) =
            row.ok_or_else(|| fallo(StatusCode::NOT_FOUND, "Sesión no encontrada"))?;
        Ok(Json(
            json!({"sesion":serde_json::from_str::<Value>(&doc).map_err(|_|interno())?,"estado":estado,"recibida":recibida,"proyecto_id":pid}),
        ))
    })
    .await
}
async fn aceptar_sesion(
    State(s): State<Servidor>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Resultado {
    en_bloqueo(move || cambiar_sesion(s, h, id, true)).await
}
async fn descartar_sesion(
    State(s): State<Servidor>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Resultado {
    en_bloqueo(move || cambiar_sesion(s, h, id, false)).await
}
fn cambiar_sesion(s: Servidor, h: HeaderMap, id: String, aceptar: bool) -> Resultado {
    let uid = s.usuario(&h)?;
    let mut db = s.db.lock().map_err(|_| interno())?;
    let tx = db.transaction().map_err(|_| interno())?;
    let row: Option<(String, String)> = tx
        .query_row(
            "SELECT documento_json,estado FROM sesiones WHERE usuario_id=?1 AND id=?2",
            params![uid, id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|_| interno())?;
    let (doc, estado) = row.ok_or_else(|| fallo(StatusCode::NOT_FOUND, "Sesión no encontrada"))?;
    if aceptar && estado == "descartada" {
        return Err(fallo(
            StatusCode::CONFLICT,
            "No se puede aceptar una sesión descartada",
        ));
    }
    if !aceptar && estado == "aceptada" {
        return Err(fallo(
            StatusCode::CONFLICT,
            "No se puede descartar una sesión ya aceptada",
        ));
    }
    let v: Value = serde_json::from_str(&doc).map_err(|_| interno())?;
    let nuevo = if aceptar { "aceptada" } else { "descartada" };
    if aceptar {
        let p = proyecto_sesion(&v);
        tx.execute("INSERT OR IGNORE INTO proyectos(usuario_id,id,sesion_id,datos_json,creado) VALUES(?1,?2,?3,?4,?5)",params![uid,texto(&p,"id"),id,p.to_string(),texto(&p,"creado")]).map_err(|_|interno())?;
        tx.execute(
            "UPDATE sesiones SET estado='aceptada',proyecto_id=?1 WHERE usuario_id=?2 AND id=?3",
            params![texto(&p, "id"), uid, id],
        )
        .map_err(|_| interno())?;
    } else {
        tx.execute(
            "UPDATE sesiones SET estado='descartada' WHERE usuario_id=?1 AND id=?2",
            params![uid, id],
        )
        .map_err(|_| interno())?;
    }
    tx.commit().map_err(|_| interno())?;
    Ok(Json(resumen(&v, nuevo)))
}
async fn listar_proyectos(State(s): State<Servidor>, h: HeaderMap) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let db = s.db.lock().map_err(|_| interno())?;
        let mut stmt = db
            .prepare("SELECT datos_json FROM proyectos WHERE usuario_id=?1 ORDER BY creado DESC,id ASC")
            .map_err(|_| interno())?;
        let rows = stmt
            .query_map([uid], |r| r.get::<_, String>(0))
            .map_err(|_| interno())?;
        let mut out = Vec::new();
        for row in rows {
            out.push(
                serde_json::from_str::<Value>(&row.map_err(|_| interno())?).map_err(|_| interno())?,
            );
        }
        Ok(Json(json!({"proyectos":out})))
    })
    .await
}
async fn detalle_proyecto(
    State(s): State<Servidor>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let db = s.db.lock().map_err(|_| interno())?;
        let doc: Option<String> = db
            .query_row(
                "SELECT datos_json FROM proyectos WHERE usuario_id=?1 AND id=?2",
                params![uid, id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|_| interno())?;
        Ok(Json(
            serde_json::from_str(
                &doc.ok_or_else(|| fallo(StatusCode::NOT_FOUND, "Proyecto no encontrado"))?,
            )
            .map_err(|_| interno())?,
        ))
    })
    .await
}
/// Elimina un proyecto de la cuenta. Las tareas viven en Fiber y la app las borra aparte.
async fn eliminar_proyecto(
    State(s): State<Servidor>,
    h: HeaderMap,
    Path(id): Path<String>,
) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let db = s.db.lock().map_err(|_| interno())?;
        let n = db
            .execute("DELETE FROM proyectos WHERE usuario_id=?1 AND id=?2", params![uid, id])
            .map_err(|_| interno())?;
        if n == 0 {
            return Err(fallo(StatusCode::NOT_FOUND, "Proyecto no encontrado"));
        }
        Ok(Json(json!({ "id": id, "eliminado": true })))
    })
    .await
}
async fn crear_proyecto(State(s): State<Servidor>, h: HeaderMap, b: Bytes) -> Response {
    en_bloqueo(move || -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
        let uid = s.usuario(&h)?;
        let v = cuerpo(&h, &b, 16 * 1024)?;
        if !objeto(&v) || !no_blanco(texto(&v, "nombre")) {
            return Err(fallo(
                StatusCode::BAD_REQUEST,
                "nombre es requerido y no puede ser solo espacios",
            ));
        }
        for k in ["repo", "base_commit", "dispositivo_id"] {
            if v.get(k).is_some() && !v[k].is_string() {
                return Err(fallo(
                    StatusCode::BAD_REQUEST,
                    &format!("{k} debe ser texto"),
                ));
            }
        }
        let nombre = texto(&v, "nombre").trim();
        let id = format!("proy-{}", uuid::Uuid::new_v4());
        let creado = ahora();
        let iniciales: String = nombre
            .split_whitespace()
            .filter_map(|x| x.chars().next())
            .take(2)
            .flat_map(char::to_uppercase)
            .collect();
        let disp_id = texto(&v, "dispositivo_id").trim().to_string();
        let p = json!({"id":id,"sesion_id":"","nombre":nombre,"cliente":{"nombre":nombre},"dispositivo_id":disp_id,"dispositivo":disp_id,"iniciales":iniciales,"color":"#7CB342","estado":"nuevo","estado_texto":"Proyecto creado","subtitulo":"Proyecto creado","creado":creado,"resumen":{"texto":"Proyecto creado","pasos":0,"filas":[]},"etapas":[],"tareas":[],"repo":v.get("repo").and_then(Value::as_str),"base_commit":v.get("base_commit").and_then(Value::as_str)});
        let db = s.db.lock().map_err(|_| interno())?;
        db.execute("INSERT INTO proyectos(usuario_id,id,sesion_id,datos_json,creado) VALUES(?1,?2,NULL,?3,?4)",params![uid,id,p.to_string(),creado]).map_err(|_|interno())?;
        Ok((StatusCode::CREATED, Json(p)))
    })
    .await
    .into_response()
}
async fn listar_dispositivos(State(s): State<Servidor>, h: HeaderMap) -> Resultado {
    en_bloqueo(move || {
        let uid = s.usuario(&h)?;
        let db = s.db.lock().map_err(|_| interno())?;
        let mut stmt=db.prepare("SELECT id,nombre,sistema,ultimo_latido FROM dispositivos WHERE usuario_id=?1 ORDER BY id ASC").map_err(|_|interno())?;
        let rows = stmt
            .query_map([uid], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })
            .map_err(|_| interno())?;
        let mut out = Vec::new();
        for row in rows {
            let (id, nombre, sistema, ultimo_latido) = row.map_err(|_| interno())?;
            let en_linea = DateTime::parse_from_rfc3339(&ultimo_latido)
                .ok()
                .is_some_and(|t| {
                    let delta = Utc::now().signed_duration_since(t);
                    delta.num_seconds() >= 0 && delta.num_seconds() < 120
                });
            out.push(json!({"id":id,"nombre":nombre,"sistema":sistema,"ultimo_latido":ultimo_latido,"en_linea":en_linea}));
        }
        Ok(Json(json!({"dispositivos":out})))
    })
    .await
}
async fn latido(State(s): State<Servidor>, h: HeaderMap, b: Bytes) -> Response {
    en_bloqueo(move || -> Result<Json<Value>, (StatusCode, Json<Value>)> {
        let uid = s.usuario(&h)?;
        let v = cuerpo(&h, &b, 16 * 1024)?;
        if !objeto(&v) {
            return Err(fallo(
                StatusCode::BAD_REQUEST,
                "el cuerpo debe ser un objeto JSON",
            ));
        }
        for k in ["id", "nombre", "sistema"] {
            if v.get(k).is_none() {
                return Err(fallo(
                    StatusCode::BAD_REQUEST,
                    &format!("falta campo requerido: {k}"),
                ));
            }
            if v[k].is_null() {
                return Err(fallo(
                    StatusCode::BAD_REQUEST,
                    &format!("el campo {k} no puede ser null"),
                ));
            }
        }
        for k in ["id", "nombre"] {
            if !no_blanco(texto(&v, k)) {
                return Err(fallo(
                    StatusCode::BAD_REQUEST,
                    &format!("{k} es requerido y no puede ser solo espacios"),
                ));
            }
        }
        if !["windows", "mac"].contains(&texto(&v, "sistema")) {
            return Err(fallo(
                StatusCode::BAD_REQUEST,
                &format!("sistema inválido: {:?}", texto(&v, "sistema")),
            ));
        }
        let ahora = ahora();
        let db = s.db.lock().map_err(|_| interno())?;
        db.execute("INSERT INTO dispositivos(usuario_id,id,nombre,sistema,ultimo_latido) VALUES(?1,?2,?3,?4,?5) ON CONFLICT(usuario_id,id) DO UPDATE SET nombre=excluded.nombre,sistema=excluded.sistema,ultimo_latido=excluded.ultimo_latido",params![uid,texto(&v,"id"),texto(&v,"nombre"),texto(&v,"sistema"),ahora]).map_err(|_|interno())?;
        Ok(Json(
            json!({"id":v["id"],"nombre":v["nombre"],"sistema":v["sistema"],"ultimo_latido":ahora,"en_linea":true}),
        ))
    })
    .await
    .into_response()
}

fn tokens_busqueda(texto: &str) -> std::collections::HashSet<String> {
    texto
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| t.chars().count() >= 2)
        .map(str::to_string)
        .collect()
}

fn similitud_texto(consulta_lower: &str, consulta_tokens: &std::collections::HashSet<String>, candidato: &str) -> f64 {
    let cand_lower = candidato.to_lowercase();
    if cand_lower.contains(consulta_lower) {
        return 1.0;
    }
    if consulta_tokens.is_empty() {
        return 0.0;
    }
    let cand_tokens = tokens_busqueda(&cand_lower);
    if cand_tokens.is_empty() {
        return 0.0;
    }
    let comunes = consulta_tokens.intersection(&cand_tokens).count();
    if comunes == 0 {
        return 0.0;
    }
    ((comunes as f64) / (consulta_tokens.len() as f64)).clamp(0.0, 1.0)
}

async fn buscar_casos(State(s): State<Servidor>, h: HeaderMap, b: Bytes) -> Resultado {
    en_bloqueo(move || buscar_casos_sync(s, h, b)).await
}
fn buscar_casos_sync(s: Servidor, h: HeaderMap, b: Bytes) -> Resultado {
    let uid = s.usuario(&h)?;
    let v = cuerpo(&h, &b, 16 * 1024)?;
    if !objeto(&v) {
        return Err(fallo(
            StatusCode::BAD_REQUEST,
            "el cuerpo debe ser un objeto JSON",
        ));
    }
    let consulta = texto(&v, "texto").trim();
    if consulta.is_empty() {
        return Ok(Json(json!({ "hay_caso": false, "casos": [] })));
    }
    let k = v
        .get("k")
        .and_then(Value::as_u64)
        .unwrap_or(10)
        .clamp(1, 50) as usize;
    let consulta_lower = consulta.to_lowercase();
    let consulta_tokens = tokens_busqueda(consulta);

    let db = s.db.lock().map_err(|_| interno())?;
    let mut resultados: Vec<(f64, Value)> = Vec::new();

    {
        let mut stmt = db
            .prepare("SELECT id, documento_json FROM sesiones WHERE usuario_id=?1 ORDER BY recibida DESC, id ASC")
            .map_err(|_| interno())?;
        let rows = stmt
            .query_map([uid], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|_| interno())?;
        for row in rows {
            let (sid, doc) = row.map_err(|_| interno())?;
            let Ok(sesion) = serde_json::from_str::<Value>(&doc) else {
                continue;
            };
            let cliente = texto(&sesion["cliente"], "nombre");
            let tool = if no_blanco(cliente) { cliente } else { "sesion" };
            if let Some(items) = sesion["requisitos"]["items"].as_array() {
                for (idx, item) in items.iter().enumerate() {
                    let msg = texto(item, "texto");
                    if !no_blanco(msg) {
                        continue;
                    }
                    let corpus = format!("{tool} {msg}");
                    let sim = similitud_texto(&consulta_lower, &consulta_tokens, &corpus);
                    if sim > 0.0 {
                        resultados.push((
                            sim,
                            json!({
                                "fingerprint": format!("sesion:{sid}:{idx}"),
                                "mensaje": msg,
                                "tool": tool,
                                "error_class": texto(item, "tipo"),
                                "similitud": sim,
                            }),
                        ));
                    }
                }
            }
        }
    }

    {
        let mut stmt = db
            .prepare("SELECT id, datos_json FROM proyectos WHERE usuario_id=?1 ORDER BY creado DESC, id ASC")
            .map_err(|_| interno())?;
        let rows = stmt
            .query_map([uid], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|_| interno())?;
        for row in rows {
            let (pid, doc) = row.map_err(|_| interno())?;
            let Ok(proy) = serde_json::from_str::<Value>(&doc) else {
                continue;
            };
            let nombre = texto(&proy, "nombre");
            let resumen_txt = texto(&proy["resumen"], "texto");
            let corpus = format!("{nombre} {resumen_txt}");
            if !no_blanco(&corpus) {
                continue;
            }
            let sim = similitud_texto(&consulta_lower, &consulta_tokens, &corpus);
            if sim > 0.0 {
                let mensaje = if no_blanco(resumen_txt) && resumen_txt != "Proyecto creado" {
                    format!("{nombre} — {resumen_txt}")
                } else {
                    nombre.to_string()
                };
                resultados.push((
                    sim,
                    json!({
                        "fingerprint": format!("proyecto:{pid}"),
                        "mensaje": mensaje,
                        "tool": "proyecto",
                        "error_class": texto(&proy, "estado_texto"),
                        "similitud": sim,
                    }),
                ));
            }
        }
    }

    resultados.sort_by(|a, b| b.0.total_cmp(&a.0));
    let casos: Vec<Value> = resultados.into_iter().take(k).map(|(_, v)| v).collect();
    Ok(Json(json!({
        "hay_caso": !casos.is_empty(),
        "casos": casos,
    })))
}

#[cfg(all(test, unix))]
mod tests_iso {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn abrir_restringe_permisos_de_db_y_carpeta_en_unix() {
        let dir = std::env::temp_dir().join(format!("quimera-iso-{}", uuid::Uuid::new_v4()));
        let db = dir.join("castor.db");
        let _srv = Servidor::abrir(&db).expect("debe abrir la base local");

        let modo_dir = std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777;
        let modo_db = std::fs::metadata(&db).unwrap().permissions().mode() & 0o777;
        assert_eq!(modo_dir, 0o700, "la carpeta de datos debe ser 0700");
        assert_eq!(modo_db, 0o600, "castor.db debe ser 0600 (solo propietario)");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
