//! One transaction stores both state and append-only events. No credentials here.
use crate::objetivos::{EstadoTarea, Objetivo};
use rusqlite::{params, Connection, TransactionBehavior};
use std::{path::Path, time::Duration};

pub struct ObjetivosStore(Connection);
impl ObjetivosStore {
    pub fn abrir(data: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(data).map_err(|e| e.to_string())?;
        let c = Connection::open(data.join("objetivos.sqlite3")).map_err(|e| e.to_string())?;
        c.busy_timeout(Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        c.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;
            CREATE TABLE IF NOT EXISTS objetivos(id TEXT PRIMARY KEY, documento TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS objetivo_eventos(secuencia INTEGER PRIMARY KEY AUTOINCREMENT,
            objetivo TEXT NOT NULL, fecha TEXT NOT NULL, tipo TEXT NOT NULL, documento TEXT NOT NULL);")
            .map_err(|e| e.to_string())?;
        Ok(Self(c))
    }
    pub fn listar(&self) -> Result<Vec<Objetivo>, String> {
        let mut q = self
            .0
            .prepare("SELECT documento FROM objetivos ORDER BY rowid")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |r| r.get::<_, String>(0))
            .map_err(|e| e.to_string())?;
        rows.map(|r| {
            serde_json::from_str(&r.map_err(|e| e.to_string())?).map_err(|e| e.to_string())
        })
        .collect()
    }
    pub fn crear(&mut self, o: &Objetivo) -> Result<(), String> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let doc = serde_json::to_string(o).map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO objetivos VALUES(?1,?2)", params![o.id, doc])
            .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO objetivo_eventos(objetivo,fecha,tipo,documento) VALUES(?1,?2,'creado',?3)",
            params![o.id, chrono::Utc::now().to_rfc3339(), doc],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())
    }
    pub fn cambiar<F>(&mut self, id: &str, evento: &str, f: F) -> Result<Objetivo, String>
    where
        F: FnOnce(&mut Objetivo) -> Result<(), String>,
    {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|e| e.to_string())?;
        let doc: String = tx
            .query_row("SELECT documento FROM objetivos WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .map_err(|e| e.to_string())?;
        let mut o: Objetivo = serde_json::from_str(&doc).map_err(|e| e.to_string())?;
        f(&mut o)?;
        let aviso = [
            "resultado_verificado",
            "recuperacion_bloqueada",
            "despacho_rechazado",
            "mision_no_localizable",
        ]
        .contains(&evento)
            && o.tareas.iter().any(|t| {
                matches!(
                    t.estado,
                    EstadoTarea::EsperandoHumano | EstadoTarea::BloqueadaRecuperacion
                )
            });
        let tipo = if aviso { "aviso_humano" } else { evento };
        let doc = serde_json::to_string(&o).map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE objetivos SET documento=?2 WHERE id=?1",
            params![id, doc],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO objetivo_eventos(objetivo,fecha,tipo,documento) VALUES(?1,?2,?3,?4)",
            params![id, chrono::Utc::now().to_rfc3339(), tipo, doc],
        )
        .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(o)
    }
    pub fn eventos(&self, id: &str) -> Result<serde_json::Value, String> {
        let mut q=self.0.prepare("SELECT secuencia,fecha,tipo,documento FROM objetivo_eventos WHERE objetivo=?1 ORDER BY secuencia").map_err(|e|e.to_string())?;
        let rows=q.query_map([id],|r| {
            let documento:String=r.get(3)?;
            let snapshot:serde_json::Value=serde_json::from_str(&documento).map_err(|e|rusqlite::Error::FromSqlConversionFailure(3,rusqlite::types::Type::Text,Box::new(e)))?;
            let tareas=snapshot["tareas"].as_array().into_iter().flatten().map(|t|serde_json::json!({
                "tarea":t["entrada"]["id"], "estado":t["estado"], "motivo":t["motivo"],
                "intentos":t["intentos"], "misiones":t["historial_misiones"]
            })).collect::<Vec<_>>();
            Ok(serde_json::json!({"secuencia":r.get::<_,i64>(0)?,"fecha":r.get::<_,String>(1)?,"tipo":r.get::<_,String>(2)?,"tareas":tareas}))
        }).map_err(|e|e.to_string())?;
        Ok(serde_json::Value::Array(
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?,
        ))
    }
}
