// Errores HTTP de la API. Toda respuesta de error es JSON: { error, campos? }.

export function crearError(status, mensaje, campos) {
  const err = new Error(mensaje);
  err.status = status;
  if (campos) err.campos = campos;
  return err;
}

export const noEncontrado = (que = 'Registro') => crearError(404, `${que} no encontrado`);

// Traduce errores de SQLite a respuestas útiles para quien usa la app.
function traducirSqlite(err) {
  const mensaje = String(err?.message || '');
  if (mensaje.includes('UNIQUE constraint failed')) {
    const columna = mensaje.split('.').pop()?.trim();
    return crearError(409, 'Ya existe un registro con ese valor', columna ? { [columna]: 'Ya existe un registro con este valor' } : undefined);
  }
  if (mensaje.includes('FOREIGN KEY constraint failed')) {
    return crearError(409, 'El registro está relacionado con otros datos y no se puede completar la operación');
  }
  if (mensaje.includes('CHECK constraint failed') || mensaje.includes('NOT NULL constraint failed')) {
    return crearError(400, 'Los datos no cumplen las reglas del sistema');
  }
  return null;
}

// Middleware final de Express: nunca expone trazas internas.
export function manejadorErrores(err, req, res, next) { // eslint-disable-line no-unused-vars
  const traducido = err?.status ? err : traducirSqlite(err);
  if (traducido) {
    const cuerpo = { error: traducido.message };
    if (traducido.campos) cuerpo.campos = traducido.campos;
    return res.status(traducido.status).json(cuerpo);
  }
  if (err?.type === 'entity.parse.failed') {
    return res.status(400).json({ error: 'El cuerpo de la solicitud no es JSON válido' });
  }
  return res.status(500).json({ error: 'Error interno del servidor' });
}

export function rutaNoEncontrada(req, res) {
  res.status(404).json({ error: 'Ruta no encontrada' });
}
