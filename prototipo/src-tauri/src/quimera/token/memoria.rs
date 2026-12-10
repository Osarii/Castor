use super::{Almacen, Lectura, SERVICIO, USUARIO};
use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::{collections::HashMap, path::Path, sync::Mutex, time::Duration};

#[derive(Default)]
pub(in crate::quimera) struct LlaveroMemoria(Mutex<HashMap<String, String>>);

impl Almacen for LlaveroMemoria {
    fn leer(&self, servicio: &str) -> Lectura {
        Ok(self
            .0
            .lock()
            .map_err(|e| e.to_string())?
            .get(servicio)
            .cloned())
    }

    fn guardar(&self, servicio: &str, token: &str) -> Result<(), String> {
        self.0
            .lock()
            .map_err(|e| e.to_string())?
            .insert(servicio.into(), token.into());
        Ok(())
    }

    fn borrar(&self, servicio: &str) -> Result<(), String> {
        self.0.lock().map_err(|e| e.to_string())?.remove(servicio);
        Ok(())
    }
}

pub(super) fn preparar_prueba(ruta: &Path, almacen: &impl Almacen) -> Result<(), String> {
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let hash = format!("{:x}", Sha256::digest(token.as_bytes()));
    let mut db = Connection::open_with_flags(ruta, OpenFlags::SQLITE_OPEN_READ_WRITE)
        .map_err(|e| e.to_string())?;
    db.busy_timeout(Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    let tx = db.transaction().map_err(|e| e.to_string())?;
    // Mantener usuario_id para que la sesión de prueba vea los proyectos de la copia.
    let id = tx
        .query_one(
            "SELECT id FROM usuarios WHERE nombre = ?1 OR (activo = 1 AND
         NOT EXISTS (SELECT 1 FROM usuarios WHERE nombre = ?1) AND
         (SELECT COUNT(*) FROM usuarios WHERE activo = 1) = 1)",
            [USUARIO],
            |fila| fila.get::<_, i64>(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(id) = id {
        tx.execute("UPDATE usuarios SET activo = (id = ?1)", [id])
            .map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE usuarios SET token_hash = ?1 WHERE id = ?2",
            params![hash, id],
        )
        .map_err(|e| e.to_string())?;
    } else {
        let hay_cuentas: bool = tx
            .query_row("SELECT EXISTS(SELECT 1 FROM usuarios)", [], |fila| {
                fila.get(0)
            })
            .map_err(|e| e.to_string())?;
        if hay_cuentas {
            return Err(
                "La copia no contiene una cuenta fde ni una sola cuenta activa para la prueba"
                    .into(),
            );
        }
        tx.execute(
            "INSERT INTO usuarios(nombre, token_hash) VALUES(?1, ?2)",
            params![USUARIO, hash],
        )
        .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    almacen.guardar(SERVICIO, &token)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn llavero_falso_inyectado_renueva_el_token_sin_cambiar_el_usuario_del_proyecto() {
        let dir = std::env::temp_dir().join(format!("quimera-token-{}", uuid::Uuid::new_v4()));
        let ruta = dir.join("castor.db");
        let servidor = servidor_rs::Servidor::abrir(&ruta).unwrap();
        servidor
            .crear_cuenta("cuenta-copiada", "token-anterior")
            .unwrap();
        let db = Connection::open(&ruta).unwrap();
        db.execute(
            "INSERT INTO proyectos VALUES(1, 'prueba', NULL, '{}', '2026-12-09')",
            [],
        )
        .unwrap();
        let llavero = LlaveroMemoria::default();
        assert_eq!(llavero.leer(SERVICIO).unwrap(), None);
        preparar_prueba(&ruta, &llavero).unwrap();
        let token = llavero.leer(SERVICIO).unwrap().unwrap();
        let (id, hash): (i64, String) = db.query_row(
            "SELECT u.id, u.token_hash FROM usuarios u JOIN proyectos p ON p.usuario_id = u.id WHERE u.activo = 1",
            [],
            |fila| Ok((fila.get(0)?, fila.get(1)?)),
        ).unwrap();
        assert_eq!(id, 1);
        assert_eq!(hash, format!("{:x}", Sha256::digest(token.as_bytes())));
        assert_ne!(hash, format!("{:x}", Sha256::digest(b"token-anterior")));
        preparar_prueba(&ruta, &llavero).unwrap();
        assert_ne!(
            llavero.leer(SERVICIO).unwrap().as_deref(),
            Some(token.as_str())
        );
        llavero.borrar(SERVICIO).unwrap();
        assert_eq!(llavero.leer(SERVICIO).unwrap(), None);
        drop(db);
        drop(servidor);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
