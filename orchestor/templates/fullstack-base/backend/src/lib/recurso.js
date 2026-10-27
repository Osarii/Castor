import express from 'express';
import { crearError, noEncontrado } from './errores.js';
import { validar } from './validar.js';
import { enviarCsv } from './csv.js';

// CRUD completo de una tabla en una línea de configuración. Rutas que crea (montadas en /api/<recurso>):
//   GET    /               listado con ?q= (búsqueda), ?orden=campo&dir=asc|desc, ?pagina=&porPagina=,
//                          filtros exactos (?campo=valor) y ?todos=1 (hasta 1000, para selectores)
//                          → { datos, total, pagina, porPagina, paginas }
//   GET    /exportar.csv   todo el listado filtrado en CSV
//   GET    /:id            un registro
//   POST   /               crear (valida con `esquema`)        → 201 + registro
//   PUT    /:id            actualizar parcial (valida lo enviado) → registro
//   DELETE /:id            eliminar; 409 si otros datos lo usan  → 204
//
// opciones:
//   tabla, nombre ('Producto'), esquema (ver lib/validar.js)
//   seleccion / desde: SQL para leer con JOIN (por ejemplo para mostrar el nombre de la categoría)
//   buscarEn: columnas para ?q=, ordenables: columnas para ?orden=, ordenDefecto: 'nombre ASC'
//   filtros: columnas que aceptan filtro exacto, columnasCsv: [{ campo, titulo }]
//   reglas: { alCrear(db, datos), alActualizar(db, id, datos, actual), alEliminar(db, actual) }
//     para reglas de negocio; lanzan crearError(409, '...') cuando algo no se permite.
const IDENTIFICADOR = /^[a-zA-Z_][a-zA-Z0-9_]*(\.[a-zA-Z_][a-zA-Z0-9_]*)?$/;

function comprobarIdentificadores(lista, que) {
  for (const id of lista) {
    if (!IDENTIFICADOR.test(id)) throw new Error(`Identificador SQL inválido en ${que}: ${id}`);
  }
}

function leerId(valor) {
  const id = Number(valor);
  if (!Number.isInteger(id) || id <= 0) throw crearError(400, 'Identificador inválido');
  return id;
}

export function crearRecurso(db, opciones) {
  const {
    tabla,
    nombre = 'Registro',
    esquema,
    seleccion = `${tabla}.*`,
    desde = tabla,
    buscarEn = [],
    ordenables = [],
    ordenDefecto = `${tabla}.id DESC`,
    filtros = [],
    columnasCsv,
    reglas = {},
  } = opciones;

  comprobarIdentificadores([tabla, ...Object.keys(esquema), ...buscarEn, ...ordenables, ...filtros], `recurso ${tabla}`);
  const columnas = Object.keys(esquema);
  const router = express.Router();

  const leerUno = (id) => db.prepare(`SELECT ${seleccion} FROM ${desde} WHERE ${tabla}.id = ?`).get(id);

  function construirFiltro(query) {
    const condiciones = [];
    const parametros = [];
    const q = typeof query.q === 'string' ? query.q.trim() : '';
    if (q && buscarEn.length) {
      condiciones.push(`(${buscarEn.map((c) => `${c} LIKE ? ESCAPE '\\'`).join(' OR ')})`);
      const patron = `%${q.replace(/[\\%_]/g, (m) => `\\${m}`)}%`;
      buscarEn.forEach(() => parametros.push(patron));
    }
    for (const campo of filtros) {
      const clave = campo.split('.').pop();
      if (query[clave] !== undefined && query[clave] !== '') {
        condiciones.push(`${campo} = ?`);
        parametros.push(query[clave]);
      }
    }
    return { donde: condiciones.length ? `WHERE ${condiciones.join(' AND ')}` : '', parametros };
  }

  function construirOrden(query) {
    const pedido = typeof query.orden === 'string' ? query.orden : '';
    const columna = ordenables.find((c) => c === pedido || c.split('.').pop() === pedido);
    if (!columna) return ordenDefecto;
    return `${columna} ${query.dir === 'desc' ? 'DESC' : 'ASC'}`;
  }

  router.get('/', (req, res) => {
    const { donde, parametros } = construirFiltro(req.query);
    const total = db.prepare(`SELECT COUNT(*) AS total FROM ${desde} ${donde}`).get(...parametros).total;
    const todos = req.query.todos === '1';
    const porPagina = todos ? 1000 : Math.min(Math.max(Number.parseInt(req.query.porPagina, 10) || 20, 1), 100);
    const paginas = Math.max(1, Math.ceil(total / porPagina));
    const pagina = todos ? 1 : Math.min(Math.max(Number.parseInt(req.query.pagina, 10) || 1, 1), paginas);
    const datos = db.prepare(
      `SELECT ${seleccion} FROM ${desde} ${donde} ORDER BY ${construirOrden(req.query)} LIMIT ? OFFSET ?`,
    ).all(...parametros, porPagina, (pagina - 1) * porPagina);
    res.json({ datos, total, pagina, porPagina, paginas });
  });

  router.get('/exportar.csv', (req, res) => {
    const { donde, parametros } = construirFiltro(req.query);
    const filas = db.prepare(`SELECT ${seleccion} FROM ${desde} ${donde} ORDER BY ${construirOrden(req.query)}`).all(...parametros);
    const cols = columnasCsv || Object.entries(esquema).map(([campo, r]) => ({ campo, titulo: r.etiqueta || campo }));
    enviarCsv(res, tabla, filas, cols);
  });

  router.get('/:id', (req, res) => {
    const registro = leerUno(leerId(req.params.id));
    if (!registro) throw noEncontrado(nombre);
    res.json(registro);
  });

  router.post('/', (req, res) => {
    const datos = validar(req.body, esquema);
    reglas.alCrear?.(db, datos);
    const nombres = columnas.filter((c) => datos[c] !== undefined);
    const { lastInsertRowid } = db.prepare(
      `INSERT INTO ${tabla} (${nombres.join(', ')}) VALUES (${nombres.map(() => '?').join(', ')})`,
    ).run(...nombres.map((c) => datos[c]));
    res.status(201).json(leerUno(Number(lastInsertRowid)));
  });

  router.put('/:id', (req, res) => {
    const id = leerId(req.params.id);
    const actual = leerUno(id);
    if (!actual) throw noEncontrado(nombre);
    const datos = validar(req.body, esquema, { parcial: true });
    const nombres = columnas.filter((c) => datos[c] !== undefined);
    if (nombres.length === 0) throw crearError(400, 'No hay cambios para guardar');
    reglas.alActualizar?.(db, id, datos, actual);
    db.prepare(`UPDATE ${tabla} SET ${nombres.map((c) => `${c} = ?`).join(', ')} WHERE id = ?`)
      .run(...nombres.map((c) => datos[c]), id);
    res.json(leerUno(id));
  });

  router.delete('/:id', (req, res) => {
    const id = leerId(req.params.id);
    const actual = leerUno(id);
    if (!actual) throw noEncontrado(nombre);
    reglas.alEliminar?.(db, actual);
    try {
      db.prepare(`DELETE FROM ${tabla} WHERE id = ?`).run(id);
    } catch (err) {
      if (String(err?.message).includes('FOREIGN KEY')) {
        throw crearError(409, `${nombre} está en uso y no se puede eliminar`);
      }
      throw err;
    }
    res.status(204).end();
  });

  return router;
}

// Resumen para tableros: conteos y sumas en una sola llamada.
// consultas: { clave: 'SELECT COUNT(*) AS valor FROM ...' } → { clave: valor }
export function crearResumen(db, consultas) {
  const router = express.Router();
  router.get('/', (req, res) => {
    const resultado = {};
    for (const [clave, sql] of Object.entries(consultas)) {
      resultado[clave] = db.prepare(sql).get()?.valor ?? 0;
    }
    res.json(resultado);
  });
  return router;
}
