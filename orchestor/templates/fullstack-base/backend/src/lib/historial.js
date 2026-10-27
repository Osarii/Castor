// Historial (bitácora) de solo agregar: cada cambio importante queda como una fila nueva.
//   prepararHistorial(db)
//   registrarHistorial(db, { entidad: 'tickets', entidadId: 4, accion: 'estado', detalle: 'abierto → en_proceso', usuarioId })
//   leerHistorial(db, 'tickets', 4)   → más reciente primero, con el nombre de quien lo hizo
export function prepararHistorial(db) {
  db.exec(`
    CREATE TABLE IF NOT EXISTS historial (
      id INTEGER PRIMARY KEY,
      entidad TEXT NOT NULL,
      entidad_id INTEGER NOT NULL,
      accion TEXT NOT NULL,
      detalle TEXT,
      usuario_id INTEGER,
      fecha TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE INDEX IF NOT EXISTS historial_entidad ON historial (entidad, entidad_id);
  `);
}

export function registrarHistorial(db, { entidad, entidadId, accion, detalle = null, usuarioId = null }) {
  return db.prepare(
    'INSERT INTO historial (entidad, entidad_id, accion, detalle, usuario_id) VALUES (?, ?, ?, ?, ?) RETURNING *',
  ).get(entidad, entidadId, accion, detalle, usuarioId);
}

export function leerHistorial(db, entidad, entidadId) {
  const hayUsuarios = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'usuarios'").get();
  const sql = hayUsuarios
    ? `SELECT h.*, u.nombre AS usuario FROM historial h LEFT JOIN usuarios u ON u.id = h.usuario_id
       WHERE h.entidad = ? AND h.entidad_id = ? ORDER BY h.fecha DESC, h.id DESC`
    : 'SELECT h.*, NULL AS usuario FROM historial h WHERE h.entidad = ? AND h.entidad_id = ? ORDER BY h.fecha DESC, h.id DESC';
  return db.prepare(sql).all(entidad, entidadId);
}
