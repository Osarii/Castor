import express from 'express';
import { crearRecurso } from '../../lib/recurso.js';
import { crearFlujo, rutasFlujo } from '../../lib/estados.js';
import { prepararHistorial, registrarHistorial } from '../../lib/historial.js';
import { crearAlertas } from '../../lib/alertas.js';
import { crearReporte } from '../../lib/reportes.js';
import { crearError, noEncontrado } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';
import { requiereSesion, requiereRol } from '../../lib/auth.js';

// Módulo facturación (catálogo de Castor): emisión de facturas con consecutivo FAC-XXXX,
// catálogo de servicios, líneas con IVA del 13 %, pagos parciales y cuentas por cobrar (idea 4 del PDF).
//   /api/clientes-fact                 CRUD de clientes
//   /api/servicios                     CRUD de servicios
//   /api/facturas                      CRUD de facturas (consecutivo, líneas, totales automáticos)
//   /api/facturas/:id/estado           borrador → emitida; emitida → pagada | anulada (solo admin)
//   /api/facturas/:id/lineas           GET líneas de la factura
//   /api/facturas/:id/pagos            GET pagos · POST registrar pago (efectivo, transferencia, sinpe_movil)
//   /api/facturacion-resumen           total por cobrar, vencido, cobrado del mes y emitidas
//   /api/facturacion-alertas           facturas vencidas con saldo pendiente
//   /api/facturacion-reporte           cobrado por mes sobre pagos (?desde&hasta&periodo)

export const TASA_IVA = 0.13;

export const flujoFacturas = crearFlujo({
  tabla: 'facturas',
  nombre: 'Factura',
  transiciones: {
    borrador: ['emitida'],
    emitida: ['pagada', 'anulada'],
    pagada: [],
    anulada: [],
  },
  roles: {
    anulada: ['admin'],
  },
  alCambiar: (db, factura, nuevo) => {
    const ahora = new Date().toISOString();
    if (nuevo === 'anulada') {
      const pagosExistentes = db.prepare('SELECT COUNT(*) AS c FROM pagos WHERE factura_id = ?').get(factura.id).c;
      if (pagosExistentes > 0) {
        throw crearError(409, 'No se puede anular una factura con pagos registrados');
      }
    }
    db.prepare('UPDATE facturas SET actualizado = ? WHERE id = ?').run(ahora, factura.id);
  },
});

export function calcularTotales(lineas = []) {
  let subtotal = 0;
  let impuesto = 0;
  const procesadas = lineas.map((l) => {
    const cantidad = Number(l.cantidad) || 0;
    const precio = Number(l.precio_unitario) || 0;
    const aplicaIva = Boolean(l.aplica_iva);
    const sub = Math.round(cantidad * precio * 100) / 100;
    const imp = aplicaIva ? Math.round(sub * TASA_IVA * 100) / 100 : 0;
    const tot = Math.round((sub + imp) * 100) / 100;
    subtotal += sub;
    impuesto += imp;
    return {
      servicio_id: l.servicio_id ? Number(l.servicio_id) : null,
      descripcion: String(l.descripcion || '').trim(),
      cantidad,
      precio_unitario: precio,
      aplica_iva: aplicaIva ? 1 : 0,
      subtotal: sub,
      impuesto: imp,
      total: tot,
    };
  });
  subtotal = Math.round(subtotal * 100) / 100;
  impuesto = Math.round(impuesto * 100) / 100;
  const total = Math.round((subtotal + impuesto) * 100) / 100;
  return { subtotal, impuesto, total, procesadas };
}

export default {
  id: 'facturacion',
  dependencias: ['auth'],
  esquema: `
    CREATE TABLE IF NOT EXISTS clientes_fact (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      identificacion TEXT NOT NULL,
      correo TEXT,
      telefono TEXT,
      direccion TEXT,
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE TABLE IF NOT EXISTS servicios (
      id INTEGER PRIMARY KEY,
      codigo TEXT NOT NULL UNIQUE,
      nombre TEXT NOT NULL,
      precio_unitario REAL NOT NULL CHECK (precio_unitario >= 0),
      aplica_iva INTEGER NOT NULL DEFAULT 1 CHECK (aplica_iva IN (0, 1)),
      activo INTEGER NOT NULL DEFAULT 1
    );
    CREATE TABLE IF NOT EXISTS facturas (
      id INTEGER PRIMARY KEY,
      numero TEXT NOT NULL UNIQUE,
      cliente_id INTEGER NOT NULL REFERENCES clientes_fact(id),
      fecha_emision TEXT NOT NULL,
      fecha_vencimiento TEXT NOT NULL,
      estado TEXT NOT NULL DEFAULT 'borrador' CHECK (estado IN ('borrador', 'emitida', 'pagada', 'anulada')),
      subtotal REAL NOT NULL DEFAULT 0,
      impuesto REAL NOT NULL DEFAULT 0,
      total REAL NOT NULL DEFAULT 0,
      saldo REAL NOT NULL DEFAULT 0,
      notas TEXT,
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
      actualizado TEXT
    );
    CREATE TABLE IF NOT EXISTS lineas_factura (
      id INTEGER PRIMARY KEY,
      factura_id INTEGER NOT NULL REFERENCES facturas(id) ON DELETE CASCADE,
      servicio_id INTEGER REFERENCES servicios(id),
      descripcion TEXT NOT NULL,
      cantidad REAL NOT NULL CHECK (cantidad > 0),
      precio_unitario REAL NOT NULL CHECK (precio_unitario >= 0),
      aplica_iva INTEGER NOT NULL DEFAULT 0 CHECK (aplica_iva IN (0, 1)),
      subtotal REAL NOT NULL,
      impuesto REAL NOT NULL DEFAULT 0,
      total REAL NOT NULL
    );
    CREATE TABLE IF NOT EXISTS pagos (
      id INTEGER PRIMARY KEY,
      factura_id INTEGER NOT NULL REFERENCES facturas(id),
      monto REAL NOT NULL CHECK (monto > 0),
      fecha TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
      metodo TEXT NOT NULL CHECK (metodo IN ('efectivo', 'transferencia', 'sinpe_movil')),
      referencia TEXT,
      usuario_id INTEGER REFERENCES usuarios(id)
    );
    CREATE INDEX IF NOT EXISTS idx_facturas_cliente ON facturas(cliente_id);
    CREATE INDEX IF NOT EXISTS idx_facturas_estado ON facturas(estado);
    CREATE INDEX IF NOT EXISTS idx_lineas_factura ON lineas_factura(factura_id);
    CREATE INDEX IF NOT EXISTS idx_pagos_factura ON pagos(factura_id);
  `,
  preparar(db) {
    prepararHistorial(db);
  },
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM clientes_fact').get().n > 0) return;

    // Clientes de Costa Rica
    const insCli = db.prepare('INSERT INTO clientes_fact (nombre, identificacion, correo, telefono, direccion) VALUES (?, ?, ?, ?, ?)');
    const cli1 = insCli.run('Cooperativa de Productores de Café R.L.', '3-004-112233', 'contabilidad@coopealegria.cr', '2440-1000', 'San Ramón, Alajuela').lastInsertRowid;
    const cli2 = insCli.run('Librería e Imprenta Universal S.A.', '3-101-554433', 'facturacion@universal.cr', '2222-2222', 'San José, Paseo Colón').lastInsertRowid;
    const cli3 = insCli.run('Supermercado La Violeta', '3-101-778899', 'violeta@lavioleta.cr', '2551-8899', 'Cartago centro').lastInsertRowid;

    // Servicios
    const insServ = db.prepare('INSERT INTO servicios (codigo, nombre, precio_unitario, aplica_iva) VALUES (?, ?, ?, ?)');
    const s1 = insServ.run('SRV-01', 'Mantenimiento preventivo mensual', 85000, 1).lastInsertRowid;
    const s2 = insServ.run('SRV-02', 'Soporte técnico por hora', 25000, 1).lastInsertRowid;
    const s3 = insServ.run('SRV-03', 'Consultoría de arquitectura cloud', 150000, 1).lastInsertRowid;
    const s4 = insServ.run('SRV-04', 'Capacitación de personal (exento)', 60000, 0).lastInsertRowid;

    const hoy = new Date();
    const formato = (d) => d.toISOString().slice(0, 10);
    const haceDias = (n) => formato(new Date(Date.now() - n * 86400000));
    const masDias = (n) => formato(new Date(Date.now() + n * 86400000));

    const insFac = db.prepare(`
      INSERT INTO facturas (numero, cliente_id, fecha_emision, fecha_vencimiento, estado, subtotal, impuesto, total, saldo, notas)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    `);
    const insLin = db.prepare(`
      INSERT INTO lineas_factura (factura_id, servicio_id, descripcion, cantidad, precio_unitario, aplica_iva, subtotal, impuesto, total)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
    `);
    const insPago = db.prepare(`
      INSERT INTO pagos (factura_id, monto, fecha, metodo, referencia, usuario_id)
      VALUES (?, ?, ?, ?, ?, ?)
    `);

    // Factura 1: FAC-0001 emitida, con saldo y vencida (venció hace 5 días)
    const fac1 = insFac.run('FAC-0001', cli1, haceDias(35), haceDias(5), 'emitida', 85000, 11050, 96050, 96050, 'Mantenimiento de servidores').lastInsertRowid;
    insLin.run(fac1, s1, 'Mantenimiento preventivo mensual', 1, 85000, 1, 85000, 11050, 96050);

    // Factura 2: FAC-0002 emitida, pago parcial reciente por SINPE Móvil
    const fac2 = insFac.run('FAC-0002', cli2, haceDias(10), masDias(20), 'emitida', 150000, 19500, 169500, 69500, 'Consultoría inicial').lastInsertRowid;
    insLin.run(fac2, s3, 'Consultoría de arquitectura cloud', 1, 150000, 1, 150000, 19500, 169500);
    insPago.run(fac2, 100000, haceDias(2), 'sinpe_movil', 'SINPE-987654', 1);

    // Factura 3: FAC-0003 pagada completa
    const fac3 = insFac.run('FAC-0003', cli3, haceDias(20), haceDias(2), 'pagada', 50000, 6500, 56500, 0, 'Soporte 2 horas').lastInsertRowid;
    insLin.run(fac3, s2, 'Soporte técnico por hora', 2, 25000, 1, 50000, 6500, 56500);
    insPago.run(fac3, 56500, haceDias(1), 'transferencia', 'BCCR-TR-1234', 1);

    // Factura 4: FAC-0004 borrador
    const fac4 = insFac.run('FAC-0004', cli1, formato(hoy), masDias(30), 'borrador', 60000, 0, 60000, 60000, 'Taller de inducción').lastInsertRowid;
    insLin.run(fac4, s4, 'Capacitación de personal (exento)', 1, 60000, 0, 60000, 0, 60000);

    const adminUser = db.prepare("SELECT id FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get();
    if (!adminUser) return;
    const uAdmin = adminUser.id;

    const iso = (dias, hora = '10:00:00Z') => new Date(Date.now() - dias * 86400000).toISOString().slice(0, 10) + 'T' + hora;
    const insHistorial = db.prepare(`
      INSERT INTO historial (entidad, entidad_id, accion, detalle, usuario_id, fecha)
      VALUES (?, ?, ?, ?, ?, ?)
    `);

    // FAC-0001 (emitida, vencida): creación en fecha haceDias(35) y estado borrador → emitida
    insHistorial.run('facturas', fac1, 'creacion', 'Factura FAC-0001 creada en borrador por ₡96050', uAdmin, iso(35, '08:00:00Z'));
    insHistorial.run('facturas', fac1, 'estado', 'borrador → emitida', uAdmin, iso(35, '10:00:00Z'));

    // FAC-0002 (emitida, con abono parcial): creación, estado borrador → emitida y pago parcial
    insHistorial.run('facturas', fac2, 'creacion', 'Factura FAC-0002 creada en borrador por ₡169500', uAdmin, iso(10, '08:00:00Z'));
    insHistorial.run('facturas', fac2, 'estado', 'borrador → emitida', uAdmin, iso(10, '10:00:00Z'));
    insHistorial.run('facturas', fac2, 'pago', 'Pago de ₡100000 registrado por sinpe_movil (ref: SINPE-987654)', uAdmin, iso(2, '15:30:00Z'));

    // FAC-0003 (pagada): creación, borrador → emitida, emitida → pagada y pago total
    insHistorial.run('facturas', fac3, 'creacion', 'Factura FAC-0003 creada en borrador por ₡56500', uAdmin, iso(20, '08:00:00Z'));
    insHistorial.run('facturas', fac3, 'estado', 'borrador → emitida', uAdmin, iso(20, '10:00:00Z'));
    insHistorial.run('facturas', fac3, 'estado', 'emitida → pagada', uAdmin, iso(1, '14:00:00Z'));
    insHistorial.run('facturas', fac3, 'pago', 'Pago de ₡56500 registrado por transferencia (ref: BCCR-TR-1234) · Factura cancelada en su totalidad', uAdmin, iso(1, '14:00:01Z'));

    // FAC-0004 (borrador): solo creación
    insHistorial.run('facturas', fac4, 'creacion', 'Factura FAC-0004 creada en borrador por ₡60000', uAdmin, new Date().toISOString());
  },
  montar(app, db) {
    const sesion = requiereSesion(db);

    // 1. Recurso Clientes
    app.use('/api/clientes-fact', sesion, crearRecurso(db, {
      tabla: 'clientes_fact',
      nombre: 'Cliente',
      esquema: {
        nombre: { tipo: 'texto', requerido: true, max: 100, etiqueta: 'Nombre o razón social' },
        identificacion: { tipo: 'texto', requerido: true, max: 30, etiqueta: 'Cédula física o jurídica' },
        correo: { tipo: 'correo', etiqueta: 'Correo de facturación' },
        telefono: { tipo: 'texto', max: 20, etiqueta: 'Teléfono' },
        direccion: { tipo: 'texto', max: 200, etiqueta: 'Dirección' },
      },
      buscarEn: ['clientes_fact.nombre', 'clientes_fact.identificacion'],
      ordenables: ['clientes_fact.nombre'],
      ordenDefecto: 'clientes_fact.nombre ASC',
      columnasCsv: [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'nombre', titulo: 'Nombre' },
        { campo: 'identificacion', titulo: 'Cédula' },
        { campo: 'correo', titulo: 'Correo' },
        { campo: 'telefono', titulo: 'Teléfono' },
      ],
      reglas: {
        alEliminar: (dbRef, cli) => {
          const tieneFacturas = dbRef.prepare('SELECT COUNT(*) AS c FROM facturas WHERE cliente_id = ?').get(cli.id).c;
          if (tieneFacturas > 0) throw crearError(409, 'No se puede eliminar un cliente con facturas registradas');
        },
      },
    }));

    // 2. Recurso Servicios
    app.use('/api/servicios', sesion, crearRecurso(db, {
      tabla: 'servicios',
      nombre: 'Servicio',
      esquema: {
        codigo: { tipo: 'texto', requerido: true, max: 20, etiqueta: 'Código' },
        nombre: { tipo: 'texto', requerido: true, max: 100, etiqueta: 'Nombre del servicio' },
        precio_unitario: { tipo: 'numero', requerido: true, min: 0, etiqueta: 'Precio unitario' },
        aplica_iva: { tipo: 'booleano', defecto: 1, etiqueta: 'Aplica IVA 13%' },
        activo: { tipo: 'booleano', defecto: 1, etiqueta: 'Activo' },
      },
      buscarEn: ['servicios.codigo', 'servicios.nombre'],
      ordenables: ['servicios.codigo', 'servicios.nombre', 'servicios.precio_unitario'],
      ordenDefecto: 'servicios.nombre ASC',
    }));

    // 3. Router de Facturas (Líneas, Pagos y CRUD)
    const routerFacturas = express.Router();

    const leerFactura = (id) => db.prepare(`
      SELECT f.*, c.nombre AS cliente, c.identificacion AS cliente_cedula, c.correo AS cliente_correo, c.telefono AS cliente_telefono, c.direccion AS cliente_direccion,
        CASE WHEN f.estado = 'emitida' AND f.saldo > 0 AND date(f.fecha_vencimiento) < date('now') THEN 1 ELSE 0 END AS vencida
      FROM facturas f
      JOIN clientes_fact c ON c.id = f.cliente_id
      WHERE f.id = ?
    `).get(id);

    // Listar líneas de una factura
    routerFacturas.get('/:id/lineas', (req, res) => {
      const id = Number(req.params.id);
      const lineas = db.prepare('SELECT * FROM lineas_factura WHERE factura_id = ? ORDER BY id ASC').all(id);
      res.json(lineas);
    });

    // Listar pagos de una factura
    routerFacturas.get('/:id/pagos', (req, res) => {
      const id = Number(req.params.id);
      const pagos = db.prepare(`
        SELECT p.*, u.nombre AS usuario
        FROM pagos p
        LEFT JOIN usuarios u ON u.id = p.usuario_id
        WHERE p.factura_id = ?
        ORDER BY p.fecha DESC, p.id DESC
      `).all(id);
      res.json(pagos);
    });

    // Registrar pago
    routerFacturas.post('/:id/pagos', (req, res) => {
      const id = Number(req.params.id);
      const factura = leerFactura(id);
      if (!factura) throw noEncontrado('Factura');
      if (factura.estado !== 'emitida') {
        throw crearError(409, `No se pueden registrar pagos en una factura ${factura.estado}`);
      }
      const datos = validar(req.body, {
        monto: { tipo: 'numero', requerido: true, min: 1, etiqueta: 'Monto a pagar' },
        fecha: { tipo: 'fecha', etiqueta: 'Fecha del pago' },
        metodo: { tipo: 'opcion', requerido: true, opciones: ['efectivo', 'transferencia', 'sinpe_movil'], etiqueta: 'Método de pago' },
        referencia: { tipo: 'texto', max: 80, etiqueta: 'Número de referencia' },
      });

      if (datos.monto > factura.saldo) {
        throw crearError(409, `El pago supera el saldo pendiente (saldo: ₡${factura.saldo})`, { monto: `El monto no puede superar ₡${factura.saldo}` });
      }

      db.exec('BEGIN');
      try {
        const fechaPago = datos.fecha || new Date().toISOString().slice(0, 10);
        const pago = db.prepare(`
          INSERT INTO pagos (factura_id, monto, fecha, metodo, referencia, usuario_id)
          VALUES (?, ?, ?, ?, ?, ?) RETURNING *
        `).get(id, datos.monto, fechaPago, datos.metodo, datos.referencia || null, req.usuario.id);

        const nuevoSaldo = Math.round((factura.saldo - datos.monto) * 100) / 100;
        const nuevoEstado = nuevoSaldo === 0 ? 'pagada' : 'emitida';
        const ahora = new Date().toISOString();

        db.prepare('UPDATE facturas SET saldo = ?, estado = ?, actualizado = ? WHERE id = ?').run(nuevoSaldo, nuevoEstado, ahora, id);

        registrarHistorial(db, {
          entidad: 'facturas',
          entidadId: id,
          accion: 'pago',
          detalle: `Pago de ₡${datos.monto} registrado por ${datos.metodo}${datos.referencia ? ` (ref: ${datos.referencia})` : ''}${nuevoSaldo === 0 ? ' · Factura cancelada en su totalidad' : ''}`,
          usuarioId: req.usuario.id,
        });

        db.exec('COMMIT');
        res.status(201).json({ pago, factura: leerFactura(id) });
      } catch (err) {
        db.exec('ROLLBACK');
        throw err;
      }
    });

    // Crear factura con líneas
    routerFacturas.post('/', (req, res) => {
      const datos = validar(req.body, {
        cliente_id: { tipo: 'id', requerido: true, etiqueta: 'Cliente' },
        fecha_emision: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de emisión' },
        fecha_vencimiento: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de vencimiento' },
        notas: { tipo: 'texto', max: 500, etiqueta: 'Notas' },
      });

      const cliente = db.prepare('SELECT id FROM clientes_fact WHERE id = ?').get(datos.cliente_id);
      if (!cliente) throw crearError(409, 'El cliente seleccionado no existe', { cliente_id: 'Cliente no válido' });

      const lineasEntrada = Array.isArray(req.body.lineas) ? req.body.lineas : [];
      if (lineasEntrada.length === 0) {
        throw crearError(400, 'La factura debe tener al menos una línea', { lineas: 'Agrega al menos una línea' });
      }

      const { subtotal, impuesto, total, procesadas } = calcularTotales(lineasEntrada);

      db.exec('BEGIN');
      try {
        const sig = db.prepare("SELECT COALESCE(MAX(id), 0) + 1 AS proximo FROM facturas").get().proximo;
        const numero = `FAC-${String(sig).padStart(4, '0')}`;

        const factura = db.prepare(`
          INSERT INTO facturas (numero, cliente_id, fecha_emision, fecha_vencimiento, estado, subtotal, impuesto, total, saldo, notas)
          VALUES (?, ?, ?, ?, 'borrador', ?, ?, ?, ?, ?) RETURNING *
        `).get(numero, datos.cliente_id, datos.fecha_emision, datos.fecha_vencimiento, subtotal, impuesto, total, total, datos.notas || null);

        const insLinea = db.prepare(`
          INSERT INTO lineas_factura (factura_id, servicio_id, descripcion, cantidad, precio_unitario, aplica_iva, subtotal, impuesto, total)
          VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
        `);

        for (const l of procesadas) {
          insLinea.run(factura.id, l.servicio_id, l.descripcion, l.cantidad, l.precio_unitario, l.aplica_iva, l.subtotal, l.impuesto, l.total);
        }

        registrarHistorial(db, {
          entidad: 'facturas',
          entidadId: factura.id,
          accion: 'creacion',
          detalle: `Factura ${numero} creada en borrador por ₡${total}`,
          usuarioId: req.usuario.id,
        });

        db.exec('COMMIT');
        res.status(201).json(leerFactura(factura.id));
      } catch (err) {
        db.exec('ROLLBACK');
        throw err;
      }
    });

    // Actualizar factura y líneas (solo en borrador)
    routerFacturas.put('/:id', (req, res) => {
      const id = Number(req.params.id);
      const actual = db.prepare('SELECT * FROM facturas WHERE id = ?').get(id);
      if (!actual) throw noEncontrado('Factura');
      if (actual.estado !== 'borrador') {
        throw crearError(409, 'Solo se pueden editar las líneas de una factura en borrador');
      }

      const datos = validar(req.body, {
        cliente_id: { tipo: 'id', etiqueta: 'Cliente' },
        fecha_emision: { tipo: 'fecha', etiqueta: 'Fecha de emisión' },
        fecha_vencimiento: { tipo: 'fecha', etiqueta: 'Fecha de vencimiento' },
        notas: { tipo: 'texto', max: 500, etiqueta: 'Notas' },
      }, { parcial: true });

      const lineasEntrada = Array.isArray(req.body.lineas) ? req.body.lineas : null;

      db.exec('BEGIN');
      try {
        let { subtotal, impuesto, total } = actual;

        if (lineasEntrada !== null) {
          if (lineasEntrada.length === 0) throw crearError(400, 'La factura debe tener al menos una línea');
          const calc = calcularTotales(lineasEntrada);
          subtotal = calc.subtotal;
          impuesto = calc.impuesto;
          total = calc.total;

          db.prepare('DELETE FROM lineas_factura WHERE factura_id = ?').run(id);
          const insLinea = db.prepare(`
            INSERT INTO lineas_factura (factura_id, servicio_id, descripcion, cantidad, precio_unitario, aplica_iva, subtotal, impuesto, total)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
          `);
          for (const l of calc.procesadas) {
            insLinea.run(id, l.servicio_id, l.descripcion, l.cantidad, l.precio_unitario, l.aplica_iva, l.subtotal, l.impuesto, l.total);
          }
        }

        const ahora = new Date().toISOString();
        db.prepare(`
          UPDATE facturas
          SET cliente_id = COALESCE(?, cliente_id),
              fecha_emision = COALESCE(?, fecha_emision),
              fecha_vencimiento = COALESCE(?, fecha_vencimiento),
              notas = COALESCE(?, notas),
              subtotal = ?,
              impuesto = ?,
              total = ?,
              saldo = ?,
              actualizado = ?
          WHERE id = ?
        `).run(datos.cliente_id, datos.fecha_emision, datos.fecha_vencimiento, datos.notas, subtotal, impuesto, total, total, ahora, id);

        db.exec('COMMIT');
        res.json(leerFactura(id));
      } catch (err) {
        db.exec('ROLLBACK');
        throw err;
      }
    });

    // 4. Montar recurso Facturas con flujo y bloque de borrado
    app.use('/api/facturas', sesion, rutasFlujo(db, flujoFacturas), routerFacturas, crearRecurso(db, {
      tabla: 'facturas',
      nombre: 'Factura',
      esquema: {
        cliente_id: { tipo: 'id', requerido: true, etiqueta: 'Cliente' },
        fecha_emision: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de emisión' },
        fecha_vencimiento: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de vencimiento' },
        notas: { tipo: 'texto', max: 500, etiqueta: 'Notas' },
      },
      seleccion: `facturas.*, clientes_fact.nombre AS cliente, clientes_fact.identificacion AS cliente_cedula,
        CASE WHEN facturas.estado = 'emitida' AND facturas.saldo > 0 AND date(facturas.fecha_vencimiento) < date('now') THEN 1 ELSE 0 END AS vencida`,
      desde: 'facturas JOIN clientes_fact ON clientes_fact.id = facturas.cliente_id',
      buscarEn: ['facturas.numero', 'clientes_fact.nombre', 'clientes_fact.identificacion'],
      ordenables: ['facturas.numero', 'facturas.fecha_emision', 'facturas.fecha_vencimiento', 'facturas.total', 'facturas.saldo'],
      ordenDefecto: 'facturas.id DESC',
      filtros: ['facturas.estado', 'facturas.cliente_id'],
      columnasCsv: [
        { campo: 'numero', titulo: 'Número' },
        { campo: 'cliente', titulo: 'Cliente' },
        { campo: 'cliente_cedula', titulo: 'Cédula' },
        { campo: 'fecha_emision', titulo: 'Emisión' },
        { campo: 'fecha_vencimiento', titulo: 'Vencimiento' },
        { campo: 'estado', titulo: 'Estado' },
        { campo: 'subtotal', titulo: 'Subtotal' },
        { campo: 'impuesto', titulo: 'Impuesto' },
        { campo: 'total', titulo: 'Total' },
        { campo: 'saldo', titulo: 'Saldo' },
      ],
      reglas: {
        alEliminar: () => {
          throw crearError(409, 'Las facturas no se eliminan; anúlalas para conservar el registro fiscal y el historial');
        },
      },
    }));

    // 5. Resumen de facturación
    app.use('/api/facturacion-resumen', sesion, (req, res) => {
      const porCobrar = db.prepare("SELECT COALESCE(SUM(saldo), 0) AS valor FROM facturas WHERE estado = 'emitida' AND saldo > 0").get().valor;
      const vencido = db.prepare("SELECT COALESCE(SUM(saldo), 0) AS valor FROM facturas WHERE estado = 'emitida' AND saldo > 0 AND date(fecha_vencimiento) < date('now')").get().valor;
      const cobradoMes = db.prepare("SELECT COALESCE(SUM(monto), 0) AS valor FROM pagos WHERE strftime('%Y-%m', fecha) = strftime('%Y-%m', 'now')").get().valor;
      const emitidas = db.prepare("SELECT COUNT(*) AS valor FROM facturas WHERE estado IN ('emitida', 'pagada')").get().valor;

      res.json({
        por_cobrar: porCobrar,
        vencido,
        cobrado_mes: cobradoMes,
        facturas_emitidas: emitidas,
      });
    });

    // 6. Alertas de facturas vencidas
    app.use('/api/facturacion-alertas', sesion, crearAlertas(db, [
      {
        tipo: 'factura_vencida',
        tono: 'error',
        icono: 'alerta',
        sql: `SELECT f.id, f.numero, f.saldo, f.fecha_vencimiento, c.nombre AS cliente
              FROM facturas f
              JOIN clientes_fact c ON c.id = f.cliente_id
              WHERE f.estado = 'emitida' AND f.saldo > 0 AND date(f.fecha_vencimiento) < date('now')
              ORDER BY f.fecha_vencimiento ASC`,
        titulo: (f) => `${f.numero} vencida · ${f.cliente}`,
        descripcion: (f) => `Saldo pendiente: ₡${f.saldo} (venció el ${f.fecha_vencimiento})`,
        enlace: (f) => `/facturas?id=${f.id}`,
      },
    ]));

    // 7. Reporte de cobrado por mes
    app.use('/api/facturacion-reporte', sesion, crearReporte(db, {
      tabla: 'pagos',
      fecha: 'fecha',
      valor: 'SUM(monto)',
    }));
  },
};
