function createError(status, message) {
  const err = new Error(message);
  err.status = status;
  return err;
}

export function listar(db) {
  const stmt = db.prepare(
    'SELECT id, nombre, precio, stock, categoria_id FROM productos ORDER BY id ASC'
  );
  return stmt.all();
}

export function crear(db, datos) {
  if (!datos || typeof datos !== 'object') {
    throw createError(400, 'Datos de producto requeridos');
  }
  if (typeof datos.nombre !== 'string' || datos.nombre.trim() === '') {
    throw createError(400, 'Nombre de producto inválido');
  }
  if (typeof datos.precio !== 'number' || !Number.isFinite(datos.precio) || datos.precio <= 0) {
    throw createError(400, 'Precio de producto inválido');
  }
  const stock = datos.stock !== undefined ? datos.stock : 0;
  if (typeof stock !== 'number' || !Number.isInteger(stock) || stock < 0) {
    throw createError(400, 'Stock de producto inválido');
  }
  if (typeof datos.categoria_id !== 'number' || !Number.isInteger(datos.categoria_id) || datos.categoria_id <= 0) {
    throw createError(400, 'Categoría de producto inválida');
  }

  const checkCatStmt = db.prepare('SELECT id FROM categorias WHERE id = ?');
  const categoria = checkCatStmt.get(datos.categoria_id);
  if (!categoria) {
    throw createError(409, 'Categoría no encontrada');
  }

  const insertStmt = db.prepare(
    'INSERT INTO productos (nombre, precio, stock, categoria_id) VALUES (?, ?, ?, ?) RETURNING id, nombre, precio, stock, categoria_id'
  );

  try {
    return insertStmt.get(datos.nombre.trim(), datos.precio, stock, datos.categoria_id);
  } catch (dbErr) {
    if (dbErr && dbErr.message && dbErr.message.includes('FOREIGN KEY')) {
      throw createError(409, 'Categoría no encontrada');
    }
    if (dbErr && dbErr.message && dbErr.message.includes('CHECK')) {
      throw createError(400, 'Restricción de validación violada');
    }
    throw dbErr;
  }
}

export function descontarStock(db, id, cantidad) {
  if (typeof id !== 'number' || !Number.isInteger(id) || id <= 0) {
    throw createError(400, 'ID de producto inválido');
  }
  if (typeof cantidad !== 'number' || !Number.isInteger(cantidad) || cantidad <= 0) {
    throw createError(400, 'Cantidad a descontar inválida');
  }

  db.exec('BEGIN');
  try {
    const selectStmt = db.prepare(
      'SELECT id, nombre, precio, stock, categoria_id FROM productos WHERE id = ?'
    );
    const producto = selectStmt.get(id);
    if (!producto) {
      throw createError(404, 'Producto no encontrado');
    }
    if (producto.stock < cantidad) {
      throw createError(409, 'Stock insuficiente');
    }

    const updateStmt = db.prepare(
      'UPDATE productos SET stock = stock - ? WHERE id = ? RETURNING id, nombre, precio, stock, categoria_id'
    );
    const actualizado = updateStmt.get(cantidad, id);
    db.exec('COMMIT');
    return actualizado;
  } catch (err) {
    db.exec('ROLLBACK');
    throw err;
  }
}
