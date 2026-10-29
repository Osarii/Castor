import express from 'express';
import { crearRecurso, crearResumen } from '../../lib/recurso.js';
import { crearFlujo, rutasFlujo } from '../../lib/estados.js';
import { prepararHistorial, registrarHistorial } from '../../lib/historial.js';
import { crearAlertas } from '../../lib/alertas.js';
import { crearReporte } from '../../lib/reportes.js';
import { crearError, noEncontrado } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';
import { requiereSesion, requiereRol } from '../../lib/auth.js';

// Módulo crm (catálogo de Castor): gestión de clientes, contactos y oportunidades comerciales
// con pipeline de etapas, tareas de seguimiento, alertas y métricas de conversión (idea 3 del PDF).
//   /api/empresas                  CRUD de empresas
//   /api/contactos                 CRUD de contactos por empresa
//   /api/oportunidades             CRUD de oportunidades con pipeline
//   /api/oportunidades/:id/estado  prospecto → calificada → propuesta → negociacion → ganada | perdida
//   /api/oportunidades/:id/responsable  reasignación de responsable (solo admin)
//   /api/oportunidades/:id/tareas  GET lista · POST nueva tarea
//   /api/oportunidades/:id/tareas/:tareaId/estado  cambiar estado de tarea (pendiente | hecha)
//   /api/crm-resumen               pipeline, ganado del mes, tasa de conversión y por etapa
//   /api/crm-alertas               tareas vencidas y oportunidades inactivas (14 días)
//   /api/crm-reporte               monto ganado por mes (?desde&hasta&periodo)

export const DIAS_INACTIVIDAD = 14;

export const flujoOportunidades = crearFlujo({
  tabla: 'oportunidades',
  nombre: 'Oportunidad',
  transiciones: {
    prospecto: ['calificada', 'perdida'],
    calificada: ['propuesta', 'perdida'],
    propuesta: ['negociacion', 'perdida'],
    negociacion: ['ganada', 'perdida'],
    ganada: [],
    perdida: [],
  },
  alCambiar: (db, op, nuevo) => {
    const ahora = new Date().toISOString();
    if (['ganada', 'perdida'].includes(nuevo)) {
      db.prepare('UPDATE oportunidades SET cerrado_el = ?, actualizado = ? WHERE id = ?').run(ahora, ahora, op.id);
    } else {
      db.prepare('UPDATE oportunidades SET actualizado = ? WHERE id = ?').run(ahora, op.id);
    }
  },
});

const ESQUEMA_EMPRESA = {
  nombre: { tipo: 'texto', requerido: true, max: 100, etiqueta: 'Nombre de la empresa' },
  identificacion: { tipo: 'texto', max: 30, etiqueta: 'Cédula jurídica o física' },
  sector: { tipo: 'texto', max: 50, etiqueta: 'Sector comercial' },
  ciudad: { tipo: 'texto', max: 50, etiqueta: 'Ciudad' },
  telefono: { tipo: 'texto', max: 20, etiqueta: 'Teléfono' },
  correo: { tipo: 'correo', etiqueta: 'Correo electrónico' },
};

const ESQUEMA_CONTACTO = {
  empresa_id: { tipo: 'id', requerido: true, etiqueta: 'Empresa' },
  nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre del contacto' },
  puesto: { tipo: 'texto', max: 60, etiqueta: 'Puesto' },
  correo: { tipo: 'correo', etiqueta: 'Correo electrónico' },
  telefono: { tipo: 'texto', max: 20, etiqueta: 'Teléfono' },
};

const ESQUEMA_OPORTUNIDAD = {
  titulo: { tipo: 'texto', requerido: true, max: 120, etiqueta: 'Título de la oportunidad' },
  empresa_id: { tipo: 'id', requerido: true, etiqueta: 'Empresa' },
  contacto_id: { tipo: 'id', etiqueta: 'Contacto' },
  monto: { tipo: 'numero', min: 0, defecto: 0, etiqueta: 'Monto en colones' },
  responsable_id: { tipo: 'id', etiqueta: 'Responsable' },
  fecha_cierre: { tipo: 'fecha', etiqueta: 'Fecha estimada de cierre' },
};

export default {
  id: 'crm',
  dependencias: ['auth'],
  esquema: `
    CREATE TABLE IF NOT EXISTS empresas (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      identificacion TEXT,
      sector TEXT,
      ciudad TEXT,
      telefono TEXT,
      correo TEXT,
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE TABLE IF NOT EXISTS contactos (
      id INTEGER PRIMARY KEY,
      empresa_id INTEGER NOT NULL REFERENCES empresas(id) ON DELETE CASCADE,
      nombre TEXT NOT NULL,
      puesto TEXT,
      correo TEXT,
      telefono TEXT,
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE TABLE IF NOT EXISTS oportunidades (
      id INTEGER PRIMARY KEY,
      titulo TEXT NOT NULL,
      empresa_id INTEGER NOT NULL REFERENCES empresas(id),
      contacto_id INTEGER REFERENCES contactos(id),
      monto REAL NOT NULL DEFAULT 0 CHECK (monto >= 0),
      responsable_id INTEGER REFERENCES usuarios(id),
      fecha_cierre TEXT,
      estado TEXT NOT NULL DEFAULT 'prospecto' CHECK (estado IN ('prospecto', 'calificada', 'propuesta', 'negociacion', 'ganada', 'perdida')),
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
      actualizado TEXT,
      cerrado_el TEXT
    );
    CREATE TABLE IF NOT EXISTS tareas_crm (
      id INTEGER PRIMARY KEY,
      oportunidad_id INTEGER NOT NULL REFERENCES oportunidades(id) ON DELETE CASCADE,
      titulo TEXT NOT NULL,
      vencimiento TEXT NOT NULL,
      estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'hecha')),
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
    );
    CREATE INDEX IF NOT EXISTS idx_oportunidades_empresa ON oportunidades(empresa_id);
    CREATE INDEX IF NOT EXISTS idx_tareas_oportunidad ON tareas_crm(oportunidad_id);
  `,
  preparar(db) {
    prepararHistorial(db);
  },
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM empresas').get().n > 0) return;

    const insEmpresa = db.prepare('INSERT INTO empresas (nombre, identificacion, sector, ciudad, telefono, correo) VALUES (?, ?, ?, ?, ?, ?)');
    const emp1 = insEmpresa.run('Café Britt Costa Rica S.A.', '3-101-123456', 'Agroindustria', 'Heredia', '2277-1500', 'ventas@britt.cr').lastInsertRowid;
    const emp2 = insEmpresa.run('Distribuidora Monteverde R.L.', '3-004-987654', 'Comercio', 'Puntarenas', '2645-5000', 'info@monteverde.cr').lastInsertRowid;
    const emp3 = insEmpresa.run('Servicios Médicos Cima S.A.', '3-101-456789', 'Salud', 'San José', '2208-1000', 'compras@cima.cr').lastInsertRowid;

    const insContacto = db.prepare('INSERT INTO contactos (empresa_id, nombre, puesto, correo, telefono) VALUES (?, ?, ?, ?, ?)');
    const con1 = insContacto.run(emp1, 'Mariana Valverde', 'Gerente de Compras', 'mariana.valverde@britt.cr', '8811-2233').lastInsertRowid;
    const con2 = insContacto.run(emp2, 'Esteban Mora', 'Jefe de Operaciones', 'esteban.mora@monteverde.cr', '8722-3344').lastInsertRowid;
    const con3 = insContacto.run(emp3, 'Dra. Rebeca Soto', 'Directora Médica', 'rsoto@cima.cr', '8633-4455').lastInsertRowid;

    const admin = db.prepare("SELECT id FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get()?.id ?? 1;
    const agente = db.prepare("SELECT id FROM usuarios WHERE rol = 'agente' ORDER BY id LIMIT 1").get()?.id ?? admin;

    const hoy = new Date();
    const formatoFecha = (d) => d.toISOString().slice(0, 10);
    const haceDias = (dias) => new Date(Date.now() - dias * 86400000).toISOString();
    const masDias = (dias) => new Date(Date.now() + dias * 86400000).toISOString().slice(0, 10);

    const insOp = db.prepare(`
      INSERT INTO oportunidades (titulo, empresa_id, contacto_id, monto, responsable_id, fecha_cierre, estado, creado, actualizado, cerrado_el)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    `);

    // 1. Oportunidad en propuesta con tarea vencida
    const op1 = insOp.run(
      'Renovación de plataforma de empaque Britt',
      emp1, con1, 12500000, admin, masDias(20), 'propuesta', haceDias(5), haceDias(2), null
    ).lastInsertRowid;

    // 2. Oportunidad en negociación
    const op2 = insOp.run(
      'Implementación de control de rutas Monteverde',
      emp2, con2, 7800000, agente, masDias(10), 'negociacion', haceDias(8), haceDias(1), null
    ).lastInsertRowid;

    // 3. Oportunidad ganada este mes
    const op3 = insOp.run(
      'Licenciamiento de analítica médica Cima',
      emp3, con3, 4200000, agente, formatoFecha(hoy), 'ganada', haceDias(15), haceDias(3), new Date().toISOString()
    ).lastInsertRowid;

    // 4. Oportunidad perdida
    const op4 = insOp.run(
      'Automatización de inventario rural',
      emp2, con2, 3500000, admin, formatoFecha(hoy), 'perdida', haceDias(30), haceDias(25), haceDias(25)
    ).lastInsertRowid;

    // 5. Oportunidad inactiva (sin actividad en más de 14 días)
    const op5 = insOp.run(
      'Consultoría de procesos y trazabilidad',
      emp1, con1, 6000000, admin, masDias(40), 'prospecto', haceDias(20), haceDias(20), null
    ).lastInsertRowid;

    // Tareas
    const insTarea = db.prepare('INSERT INTO tareas_crm (oportunidad_id, titulo, vencimiento, estado) VALUES (?, ?, ?, ?)');
    // Tarea vencida (ayer)
    insTarea.run(op1, 'Enviar propuesta técnica ajustada', formatoFecha(new Date(Date.now() - 86400000)), 'pendiente');
    // Tarea pendiente futura
    insTarea.run(op2, 'Reunión con gerencia general para firma', masDias(3), 'pendiente');
    // Tarea hecha
    insTarea.run(op1, 'Llamada inicial de levantamiento', haceDias(4).slice(0, 10), 'hecha');

    const uAdmin = db.prepare("SELECT id, nombre FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get();
    const uAgente = db.prepare("SELECT id, nombre FROM usuarios WHERE rol = 'agente' ORDER BY id LIMIT 1").get();
    if (!uAdmin) return;
    const adminId = uAdmin.id;
    const agenteId = uAgente?.id ?? adminId;

    const insHistorial = db.prepare(`
      INSERT INTO historial (entidad, entidad_id, accion, detalle, usuario_id, fecha)
      VALUES (?, ?, ?, ?, ?, ?)
    `);

    // Op 1 (propuesta, creado hace 5 días, actualizado hace 2 días)
    insHistorial.run('oportunidades', op1, 'estado', 'prospecto → calificada', adminId, haceDias(4));
    insHistorial.run('oportunidades', op1, 'estado', 'calificada → propuesta', adminId, haceDias(2));

    // Op 2 (negociación, responsable agente, creado hace 8 días, actualizado hace 1 día)
    insHistorial.run('oportunidades', op2, 'reasignacion', `Responsable asignado a ${uAgente?.nombre ?? 'Esteban Rojas'}`, adminId, haceDias(7));
    insHistorial.run('oportunidades', op2, 'estado', 'prospecto → calificada', agenteId, haceDias(6));
    insHistorial.run('oportunidades', op2, 'estado', 'calificada → propuesta', agenteId, haceDias(4));
    insHistorial.run('oportunidades', op2, 'estado', 'propuesta → negociacion', agenteId, haceDias(1));

    // Op 3 (ganada, creado hace 15 días, actualizado hace 3 días, cerrado hoy)
    insHistorial.run('oportunidades', op3, 'estado', 'prospecto → calificada', agenteId, haceDias(12));
    insHistorial.run('oportunidades', op3, 'estado', 'calificada → propuesta', agenteId, haceDias(9));
    insHistorial.run('oportunidades', op3, 'estado', 'propuesta → negociacion', agenteId, haceDias(6));
    insHistorial.run('oportunidades', op3, 'estado', 'negociacion → ganada', agenteId, haceDias(3));

    // Op 4 (perdida, creado hace 30 días, cerrado hace 25 días)
    insHistorial.run('oportunidades', op4, 'estado', 'prospecto → calificada', adminId, haceDias(28));
    insHistorial.run('oportunidades', op4, 'estado', 'calificada → perdida', adminId, haceDias(25));

    // Op 5: Permanece sin historial reciente para activar la alerta sin_actividad
  },
  montar(app, db) {
    const sesion = requiereSesion(db);

    // 1. Recurso Empresas
    app.use('/api/empresas', sesion, crearRecurso(db, {
      tabla: 'empresas',
      nombre: 'Empresa',
      esquema: ESQUEMA_EMPRESA,
      buscarEn: ['empresas.nombre', 'empresas.identificacion', 'empresas.sector', 'empresas.ciudad'],
      ordenables: ['empresas.nombre', 'empresas.sector', 'empresas.creado'],
      ordenDefecto: 'empresas.nombre ASC',
      filtros: ['empresas.sector'],
      columnasCsv: [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'nombre', titulo: 'Empresa' },
        { campo: 'identificacion', titulo: 'Cédula' },
        { campo: 'sector', titulo: 'Sector' },
        { campo: 'ciudad', titulo: 'Ciudad' },
        { campo: 'telefono', titulo: 'Teléfono' },
        { campo: 'correo', titulo: 'Correo' },
      ],
      reglas: {
        alEliminar: (dbRef, emp) => {
          const vinculadas = dbRef.prepare('SELECT COUNT(*) AS c FROM oportunidades WHERE empresa_id = ?').get(emp.id).c;
          if (vinculadas > 0) {
            throw crearError(409, 'No se puede eliminar la empresa porque tiene oportunidades registradas');
          }
        },
      },
    }));

    // 2. Recurso Contactos
    app.use('/api/contactos', sesion, crearRecurso(db, {
      tabla: 'contactos',
      nombre: 'Contacto',
      esquema: ESQUEMA_CONTACTO,
      seleccion: 'contactos.*, empresas.nombre AS empresa',
      desde: 'contactos JOIN empresas ON empresas.id = contactos.empresa_id',
      buscarEn: ['contactos.nombre', 'contactos.correo', 'empresas.nombre'],
      ordenables: ['contactos.nombre', 'empresas.nombre'],
      ordenDefecto: 'contactos.nombre ASC',
      filtros: ['contactos.empresa_id'],
      columnasCsv: [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'nombre', titulo: 'Contacto' },
        { campo: 'empresa', titulo: 'Empresa' },
        { campo: 'puesto', titulo: 'Puesto' },
        { campo: 'correo', titulo: 'Correo' },
        { campo: 'telefono', titulo: 'Teléfono' },
      ],
    }));

    // 3. Rutas adicionales para Oportunidades
    const extraOportunidades = express.Router();

    const leerOportunidad = (id) => db.prepare(`
      SELECT o.*, e.nombre AS empresa, c.nombre AS contacto, u.nombre AS responsable
      FROM oportunidades o
      JOIN empresas e ON e.id = o.empresa_id
      LEFT JOIN contactos c ON c.id = o.contacto_id
      LEFT JOIN usuarios u ON u.id = o.responsable_id
      WHERE o.id = ?
    `).get(id);

    // Interceptor de seguridad: bloquear cambio de responsable por PUT si no es admin (403)
    extraOportunidades.put('/:id', (req, res, next) => {
      if (req.body && req.body.responsable_id !== undefined) {
        const id = Number(req.params.id);
        const actual = db.prepare('SELECT responsable_id FROM oportunidades WHERE id = ?').get(id);
        if (actual && actual.responsable_id !== Number(req.body.responsable_id) && req.usuario.rol !== 'admin') {
          throw crearError(403, 'Solo un administrador puede reasignar el responsable');
        }
      }
      next();
    });

    // Reasignar responsable (solo admin)
    extraOportunidades.post('/:id/responsable', requiereRol('admin'), (req, res) => {
      const id = Number(req.params.id);
      const op = db.prepare('SELECT * FROM oportunidades WHERE id = ?').get(id);
      if (!op) throw noEncontrado('Oportunidad');
      const { responsable_id } = validar(req.body, { responsable_id: { tipo: 'id', requerido: true, etiqueta: 'Responsable' } });
      const usuario = db.prepare("SELECT id, nombre FROM usuarios WHERE id = ? AND activo = 1").get(responsable_id);
      if (!usuario) throw crearError(409, 'El usuario seleccionado no existe o está inactivo', { responsable_id: 'Selecciona un usuario activo' });

      db.prepare('UPDATE oportunidades SET responsable_id = ?, actualizado = ? WHERE id = ?').run(responsable_id, new Date().toISOString(), id);
      registrarHistorial(db, {
        entidad: 'oportunidades',
        entidadId: id,
        accion: 'reasignacion',
        detalle: `Responsable asignado a ${usuario.nombre}`,
        usuarioId: req.usuario.id,
      });
      res.json(leerOportunidad(id));
    });

    // Listar tareas de una oportunidad
    extraOportunidades.get('/:id/tareas', (req, res) => {
      const id = Number(req.params.id);
      const tareas = db.prepare('SELECT * FROM tareas_crm WHERE oportunidad_id = ? ORDER BY vencimiento ASC, id ASC').all(id);
      res.json(tareas);
    });

    // Crear tarea en una oportunidad
    extraOportunidades.post('/:id/tareas', (req, res) => {
      const id = Number(req.params.id);
      const op = db.prepare('SELECT * FROM oportunidades WHERE id = ?').get(id);
      if (!op) throw noEncontrado('Oportunidad');
      if (['ganada', 'perdida'].includes(op.estado)) {
        throw crearError(409, 'No se pueden agregar tareas a una oportunidad cerrada');
      }
      const datos = validar(req.body, {
        titulo: { tipo: 'texto', requerido: true, max: 120, etiqueta: 'Título de la tarea' },
        vencimiento: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de vencimiento' },
      });
      const tarea = db.prepare('INSERT INTO tareas_crm (oportunidad_id, titulo, vencimiento) VALUES (?, ?, ?) RETURNING *').get(id, datos.titulo, datos.vencimiento);
      registrarHistorial(db, {
        entidad: 'oportunidades',
        entidadId: id,
        accion: 'tarea',
        detalle: `Tarea creada: ${datos.titulo} (vence: ${datos.vencimiento})`,
        usuarioId: req.usuario.id,
      });
      res.status(201).json(tarea);
    });

    // Cambiar estado de una tarea
    extraOportunidades.post('/:id/tareas/:tareaId/estado', (req, res) => {
      const opId = Number(req.params.id);
      const tareaId = Number(req.params.tareaId);
      const tarea = db.prepare('SELECT * FROM tareas_crm WHERE id = ? AND oportunidad_id = ?').get(tareaId, opId);
      if (!tarea) throw noEncontrado('Tarea');
      const { estado } = validar(req.body, { estado: { tipo: 'opcion', requerido: true, opciones: ['pendiente', 'hecha'], etiqueta: 'Estado' } });
      db.prepare('UPDATE tareas_crm SET estado = ? WHERE id = ?').run(estado, tareaId);
      registrarHistorial(db, {
        entidad: 'oportunidades',
        entidadId: opId,
        accion: 'tarea',
        detalle: `Tarea «${tarea.titulo}» marcada como ${estado}`,
        usuarioId: req.usuario.id,
      });
      res.json(db.prepare('SELECT * FROM tareas_crm WHERE id = ?').get(tareaId));
    });

    // 4. Recurso Oportunidades
    app.use('/api/oportunidades', sesion, rutasFlujo(db, flujoOportunidades), extraOportunidades, crearRecurso(db, {
      tabla: 'oportunidades',
      nombre: 'Oportunidad',
      esquema: ESQUEMA_OPORTUNIDAD,
      seleccion: 'oportunidades.*, empresas.nombre AS empresa, contactos.nombre AS contacto, usuarios.nombre AS responsable',
      desde: `oportunidades
        JOIN empresas ON empresas.id = oportunidades.empresa_id
        LEFT JOIN contactos ON contactos.id = oportunidades.contacto_id
        LEFT JOIN usuarios ON usuarios.id = oportunidades.responsable_id`,
      buscarEn: ['oportunidades.titulo', 'empresas.nombre', 'contactos.nombre', 'usuarios.nombre'],
      ordenables: ['oportunidades.creado', 'oportunidades.monto', 'oportunidades.fecha_cierre', 'oportunidades.titulo'],
      ordenDefecto: 'oportunidades.creado DESC',
      filtros: ['oportunidades.estado', 'oportunidades.empresa_id', 'oportunidades.responsable_id'],
      columnasCsv: [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'titulo', titulo: 'Título' },
        { campo: 'empresa', titulo: 'Empresa' },
        { campo: 'contacto', titulo: 'Contacto' },
        { campo: 'monto', titulo: 'Monto' },
        { campo: 'estado', titulo: 'Etapa' },
        { campo: 'responsable', titulo: 'Responsable' },
        { campo: 'fecha_cierre', titulo: 'Cierre estimado' },
        { campo: 'creado', titulo: 'Creado' },
      ],
      reglas: {
        alEliminar: () => {
          throw crearError(409, 'Las oportunidades no se eliminan; márcalas como perdidas para conservar el historial comercial');
        },
      },
    }));



    // 5. Resumen CRM
    app.use('/api/crm-resumen', sesion, (req, res) => {
      const pipeline = db.prepare("SELECT COALESCE(SUM(monto), 0) AS valor FROM oportunidades WHERE estado NOT IN ('ganada', 'perdida')").get().valor;
      const ganadoMes = db.prepare("SELECT COALESCE(SUM(monto), 0) AS valor FROM oportunidades WHERE estado = 'ganada' AND strftime('%Y-%m', COALESCE(cerrado_el, creado)) = strftime('%Y-%m', 'now')").get().valor;
      const ganadas = db.prepare("SELECT COUNT(*) AS c FROM oportunidades WHERE estado = 'ganada'").get().c;
      const perdidas = db.prepare("SELECT COUNT(*) AS c FROM oportunidades WHERE estado = 'perdida'").get().c;
      const totalCerradas = ganadas + perdidas;
      const tasaConversion = totalCerradas > 0 ? Number((ganadas / totalCerradas).toFixed(2)) : 0;
      const porEtapa = db.prepare("SELECT estado AS etapa, COUNT(*) AS cantidad, COALESCE(SUM(monto), 0) AS monto FROM oportunidades GROUP BY estado").all();

      res.json({
        monto_pipeline: pipeline,
        ganado_mes: ganadoMes,
        tasa_conversion: tasaConversion,
        porcentaje_conversion: Math.round(tasaConversion * 100),
        por_etapa: porEtapa,
      });
    });

    // 6. Alertas CRM
    app.use('/api/crm-alertas', sesion, crearAlertas(db, [
      {
        tipo: 'tarea_vencida',
        tono: 'error',
        icono: 'alerta',
        sql: `SELECT t.id, t.titulo, t.vencimiento, o.titulo AS oportunidad, o.id AS oportunidad_id
              FROM tareas_crm t
              JOIN oportunidades o ON o.id = t.oportunidad_id
              WHERE t.estado = 'pendiente' AND date(t.vencimiento) < date('now')
              ORDER BY t.vencimiento ASC`,
        titulo: (t) => `Tarea vencida: ${t.titulo}`,
        descripcion: (t) => `${t.oportunidad} · Venció el ${t.vencimiento}`,
        enlace: (t) => `/crm?id=${t.oportunidad_id}`,
      },
      {
        tipo: 'sin_actividad',
        tono: 'aviso',
        icono: 'intercambio',
        sql: `SELECT o.id, o.titulo, o.monto, e.nombre AS empresa
              FROM oportunidades o
              JOIN empresas e ON e.id = o.empresa_id
              WHERE o.estado NOT IN ('ganada', 'perdida')
                AND o.creado < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-${DIAS_INACTIVIDAD} days')
                AND o.id NOT IN (
                  SELECT entidad_id FROM historial
                  WHERE entidad = 'oportunidades' AND fecha >= strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-${DIAS_INACTIVIDAD} days')
                )
              ORDER BY o.creado ASC`,
        titulo: (o) => `Sin actividad reciente: ${o.titulo}`,
        descripcion: (o) => `${o.empresa} · Sin movimientos en ${DIAS_INACTIVIDAD} días`,
        enlace: (o) => `/crm?id=${o.id}`,
      },
    ]));

    // 7. Reporte de ventas ganadas por mes
    app.use('/api/crm-reporte', sesion, crearReporte(db, {
      tabla: 'oportunidades',
      fecha: 'COALESCE(cerrado_el, creado)',
      valor: 'SUM(monto)',
      donde: "estado = 'ganada'",
    }));
  },
};
