import express from 'express';
import { crearRecurso, crearResumen } from '../../lib/recurso.js';
import { crearAlertas } from '../../lib/alertas.js';
import { crearReporte } from '../../lib/reportes.js';
import { crearError, noEncontrado } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';
import { requiereSesion } from '../../lib/auth.js';

// Módulo inventario (catálogo de Castor): artículos con stock mínimo, entradas y salidas como
// movimientos de solo agregar, alertas y reportes (idea 1 del PDF).
//   /api/articulos                     CRUD (el stock solo cambia con movimientos)
//   /api/articulos/:id/movimientos     GET historial · POST { tipo: 'entrada'|'salida'|'ajuste', cantidad, nota }
//   /api/inventario-resumen            artículos, unidades, valor del inventario y bajo mínimo
//   /api/inventario-alertas            artículos en o bajo su stock mínimo
//   /api/inventario-reporte            unidades que salen por día, semana o mes (?desde&hasta&periodo)
// Si el módulo auth está instalado, las rutas piden sesión y los movimientos guardan quién los hizo.

export default {
  id: 'inventario',
  dependencias: [],
  esquema: `
    CREATE TABLE IF NOT EXISTS articulos (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      sku TEXT NOT NULL UNIQUE,
      categoria TEXT,
      costo REAL NOT NULL DEFAULT 0 CHECK (costo >= 0),
      stock INTEGER NOT NULL DEFAULT 0 CHECK (stock >= 0),
      stock_minimo INTEGER NOT NULL DEFAULT 0 CHECK (stock_minimo >= 0)
    );
    CREATE TABLE IF NOT EXISTS movimientos (
      id INTEGER PRIMARY KEY,
      articulo_id INTEGER NOT NULL REFERENCES articulos(id),
      tipo TEXT NOT NULL CHECK (tipo IN ('entrada', 'salida', 'ajuste')),
      cantidad INTEGER NOT NULL,
      stock_resultante INTEGER NOT NULL,
      nota TEXT,
      usuario_id INTEGER,
      fecha TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
  `,
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM articulos').get().n > 0) return;
    const insertar = db.prepare('INSERT INTO articulos (nombre, sku, categoria, costo, stock, stock_minimo) VALUES (?, ?, ?, ?, ?, ?)');
    const a1 = insertar.run('Café Tarrazú 500 g', 'CAF-500', 'Abarrotes', 3200, 24, 10).lastInsertRowid;
    const a2 = insertar.run('Salsa Lizano 700 ml', 'LIZ-700', 'Abarrotes', 1850, 4, 12).lastInsertRowid;
    const a3 = insertar.run('Arroz Tío Pelón 2 kg', 'ARR-2K', 'Granos', 2100, 40, 15).lastInsertRowid;
    const a4 = insertar.run('Queso Turrialba 400 g', 'QTU-400', 'Lácteos', 2600, 0, 5).lastInsertRowid;

    const tieneUsuarios = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'usuarios'").get();
    const admin = tieneUsuarios ? db.prepare("SELECT id FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get() : null;
    const usuarioId = admin?.id ?? null;

    const haceDias = (d, h = 0) => new Date(Date.now() - (d * 86400000 + h * 3600000)).toISOString();
    const insMov = db.prepare(`
      INSERT INTO movimientos (articulo_id, tipo, cantidad, stock_resultante, nota, usuario_id, fecha)
      VALUES (?, ?, ?, ?, ?, ?, ?)
    `);

    // Café Tarrazú: entrada inicial de 30 y salida de 6 -> stock 24
    insMov.run(a1, 'entrada', 30, 30, 'Lote inicial proveedor', usuarioId, haceDias(5, 2));
    insMov.run(a1, 'salida', 6, 24, 'Despacho a cafetería', usuarioId, haceDias(3, 4));

    // Salsa Lizano: entrada inicial de 20 y salida de 16 -> stock 4 (bajo mínimo)
    insMov.run(a2, 'entrada', 20, 20, 'Pedido mayorista', usuarioId, haceDias(6, 1));
    insMov.run(a2, 'salida', 16, 4, 'Distribución semanal', usuarioId, haceDias(4, 3));

    // Arroz Tío Pelón: entrada inicial de 50 y ajuste a 40 -> stock 40
    insMov.run(a3, 'entrada', 50, 50, 'Ingreso tarima principal', usuarioId, haceDias(7, 3));
    insMov.run(a3, 'ajuste', 40, 40, 'Ajuste por conteo físico', usuarioId, haceDias(2, 5));

    // Queso Turrialba: entrada inicial de 10 y salida de 10 -> stock 0 (agotado)
    insMov.run(a4, 'entrada', 10, 10, 'Entrega productores locales', usuarioId, haceDias(4, 2));
    insMov.run(a4, 'salida', 10, 0, 'Venta total mostrador', usuarioId, haceDias(2, 1));
  },
  montar(app, db) {
    const conAuth = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'sesiones'").get();
    const proteger = conAuth ? [requiereSesion(db)] : [];

    const movimientos = express.Router();
    movimientos.get('/:id/movimientos', (req, res) => {
      const usuarios = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'usuarios'").get();
      res.json(db.prepare(usuarios
        ? 'SELECT m.*, u.nombre AS usuario FROM movimientos m LEFT JOIN usuarios u ON u.id = m.usuario_id WHERE m.articulo_id = ? ORDER BY m.fecha DESC, m.id DESC'
        : 'SELECT m.*, NULL AS usuario FROM movimientos m WHERE m.articulo_id = ? ORDER BY m.fecha DESC, m.id DESC').all(Number(req.params.id)));
    });
    movimientos.post('/:id/movimientos', (req, res) => {
      const id = Number(req.params.id);
      const datos = validar(req.body, {
        tipo: { tipo: 'opcion', requerido: true, opciones: ['entrada', 'salida', 'ajuste'], etiqueta: 'Tipo' },
        cantidad: { tipo: 'entero', requerido: true, min: 0, etiqueta: 'Cantidad' },
        nota: { tipo: 'texto', max: 200, etiqueta: 'Nota' },
      });
      if (datos.tipo !== 'ajuste' && datos.cantidad === 0) throw crearError(400, 'La cantidad debe ser mayor que 0', { cantidad: 'Debe ser mayor que 0' });
      db.exec('BEGIN');
      try {
        const articulo = db.prepare('SELECT * FROM articulos WHERE id = ?').get(id);
        if (!articulo) throw noEncontrado('Artículo');
        let nuevo = articulo.stock;
        if (datos.tipo === 'entrada') nuevo += datos.cantidad;
        if (datos.tipo === 'salida') nuevo -= datos.cantidad;
        if (datos.tipo === 'ajuste') nuevo = datos.cantidad;
        if (nuevo < 0) throw crearError(409, `Stock insuficiente: hay ${articulo.stock}`, { cantidad: `Máximo ${articulo.stock}` });
        db.prepare('UPDATE articulos SET stock = ? WHERE id = ?').run(nuevo, id);
        const movimiento = db.prepare(`INSERT INTO movimientos (articulo_id, tipo, cantidad, stock_resultante, nota, usuario_id)
          VALUES (?, ?, ?, ?, ?, ?) RETURNING *`).get(id, datos.tipo, datos.cantidad, nuevo, datos.nota, req.usuario?.id ?? null);
        db.exec('COMMIT');
        res.status(201).json({ movimiento, articulo: { ...articulo, stock: nuevo } });
      } catch (err) {
        db.exec('ROLLBACK');
        throw err;
      }
    });

    app.use('/api/articulos', ...proteger, movimientos, crearRecurso(db, {
      tabla: 'articulos',
      nombre: 'Artículo',
      esquema: {
        nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
        sku: { tipo: 'texto', requerido: true, max: 30, etiqueta: 'Código (SKU)' },
        categoria: { tipo: 'texto', max: 40, etiqueta: 'Categoría' },
        costo: { tipo: 'numero', min: 0, defecto: 0, etiqueta: 'Costo' },
        stock_minimo: { tipo: 'entero', min: 0, defecto: 0, etiqueta: 'Stock mínimo' },
      },
      buscarEn: ['articulos.nombre', 'articulos.sku', 'articulos.categoria'],
      ordenables: ['articulos.nombre', 'articulos.stock', 'articulos.costo'],
      ordenDefecto: 'articulos.nombre ASC',
      filtros: ['articulos.categoria'],
      columnasCsv: [
        { campo: 'sku', titulo: 'SKU' }, { campo: 'nombre', titulo: 'Nombre' }, { campo: 'categoria', titulo: 'Categoría' },
        { campo: 'stock', titulo: 'Stock' }, { campo: 'stock_minimo', titulo: 'Mínimo' }, { campo: 'costo', titulo: 'Costo' },
      ],
    }));

    app.use('/api/inventario-resumen', ...proteger, crearResumen(db, {
      articulos: 'SELECT COUNT(*) AS valor FROM articulos',
      unidades: 'SELECT COALESCE(SUM(stock), 0) AS valor FROM articulos',
      valor: 'SELECT COALESCE(SUM(stock * costo), 0) AS valor FROM articulos',
      bajo_minimo: 'SELECT COUNT(*) AS valor FROM articulos WHERE stock <= stock_minimo',
    }));
    app.use('/api/inventario-alertas', ...proteger, crearAlertas(db, [{
      tipo: 'stock_minimo',
      tono: 'aviso',
      icono: 'paquete',
      sql: 'SELECT id, nombre, stock, stock_minimo FROM articulos WHERE stock <= stock_minimo ORDER BY stock ASC',
      titulo: (a) => (a.stock === 0 ? `${a.nombre}: agotado` : `${a.nombre}: quedan ${a.stock}`),
      descripcion: (a) => `Mínimo ${a.stock_minimo}`,
      enlace: (a) => `/inventario?id=${a.id}`,
    }]));
    app.use('/api/inventario-reporte', ...proteger, crearReporte(db, { tabla: 'movimientos', fecha: 'fecha', valor: 'SUM(cantidad)', donde: "tipo = 'salida'" }));
  },
};
