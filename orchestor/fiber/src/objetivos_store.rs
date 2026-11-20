//! One transaction stores both state and append-only events. No credentials here.
use crate::objetivos::{EstadoTarea, NuevoObjetivo, Objetivo};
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
            objetivo TEXT NOT NULL, fecha TEXT NOT NULL, tipo TEXT NOT NULL, documento TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS plantillas_objetivo(id TEXT PRIMARY KEY, nombre TEXT NOT NULL, documento TEXT NOT NULL);")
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
    pub fn obtener(&self, id: &str) -> Result<Objetivo, String> {
        let doc: String = self
            .0
            .query_row("SELECT documento FROM objetivos WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&doc).map_err(|e| e.to_string())
    }

    pub fn guardar_plantilla(
        &self,
        nombre: &str,
        objetivo: &Objetivo,
    ) -> Result<serde_json::Value, String> {
        let nombre = nombre.trim();
        if nombre.is_empty() || nombre.chars().count() > 100 {
            return Err("Indique un nombre de plantilla de 1 a 100 caracteres".into());
        }
        let id = uuid::Uuid::new_v4().to_string();
        let mut politica = objetivo.politica.clone();
        politica.vence_en = None;
        let entrada = NuevoObjetivo {
            solicitud_id: id.clone(),
            titulo: objetivo.titulo.clone(),
            politica,
            tareas: objetivo.tareas.iter().map(|t| t.entrada.clone()).collect(),
        };
        let doc = serde_json::to_string(&entrada).map_err(|e| e.to_string())?;
        self.0
            .execute(
                "INSERT INTO plantillas_objetivo VALUES(?1,?2,?3)",
                params![id, nombre, doc],
            )
            .map_err(|e| e.to_string())?;
        Ok(serde_json::json!({"id":id,"nombre":nombre}))
    }

    pub fn listar_plantillas(&self) -> Result<serde_json::Value, String> {
        let mut q = self
            .0
            .prepare("SELECT id,nombre FROM plantillas_objetivo ORDER BY nombre,id")
            .map_err(|e| e.to_string())?;
        let rows = q
            .query_map([], |row| {
                Ok(serde_json::json!({
                    "id":row.get::<_,String>(0)?, "nombre":row.get::<_,String>(1)?
                }))
            })
            .map_err(|e| e.to_string())?;
        Ok(serde_json::Value::Array(
            rows.collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?,
        ))
    }

    pub fn obtener_plantilla(&self, id: &str) -> Result<NuevoObjetivo, String> {
        let doc: String = self
            .0
            .query_row(
                "SELECT documento FROM plantillas_objetivo WHERE id=?1",
                [id],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        serde_json::from_str(&doc).map_err(|e| e.to_string())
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
            "resultado_recuperado",
            "integracion_pendiente",
            "preflight_requiere_atencion",
            "presupuesto_agotado",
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
    /// Daily UTC deltas between durable states. Reserved calls are reported
    /// separately from attempts and from model-provider consumption.
    pub fn reporte(&self, id: &str) -> Result<serde_json::Value, String> {
        use std::collections::BTreeMap;

        #[derive(Default, serde::Serialize)]
        struct Dia {
            intentos: u64,
            invocaciones_reservadas: u64,
            tareas_verificadas: u64,
            avisos: u64,
        }

        let mut query = self.0.prepare(
            "SELECT fecha,tipo,documento FROM objetivo_eventos WHERE objetivo=?1 ORDER BY secuencia",
        ).map_err(|e| e.to_string())?;
        let mut rows = query.query([id]).map_err(|e| e.to_string())?;
        let mut dias = BTreeMap::<String, Dia>::new();
        let mut anterior = (0_u64, 0_u64, 0_u64);
        while let Some(row) = rows.next().map_err(|e| e.to_string())? {
            let fecha: String = row.get(0).map_err(|e| e.to_string())?;
            let fecha = chrono::DateTime::parse_from_rfc3339(&fecha).map_err(|e| e.to_string())?;
            let tipo: String = row.get(1).map_err(|e| e.to_string())?;
            let documento: String = row.get(2).map_err(|e| e.to_string())?;
            let o: Objetivo = serde_json::from_str(&documento).map_err(|e| e.to_string())?;
            let actual = (
                o.tareas.iter().map(|t| u64::from(t.intentos)).sum::<u64>(),
                o.invocaciones_reservadas,
                o.tareas
                    .iter()
                    .filter(|t| t.estado == EstadoTarea::Verificada)
                    .count() as u64,
            );
            let dia = dias
                .entry(fecha.with_timezone(&chrono::Utc).date_naive().to_string())
                .or_default();
            dia.intentos += actual.0.saturating_sub(anterior.0);
            dia.invocaciones_reservadas += actual.1.saturating_sub(anterior.1);
            dia.tareas_verificadas += actual.2.saturating_sub(anterior.2);
            dia.avisos += u64::from(tipo == "aviso_humano");
            anterior = actual;
        }
        if dias.is_empty() {
            return Err("Objetivo desconocido".into());
        }
        serde_json::to_value(dias).map_err(|e| e.to_string())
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
