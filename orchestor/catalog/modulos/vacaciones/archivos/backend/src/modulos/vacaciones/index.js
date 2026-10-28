import express from 'express';
import { crearRecurso } from '../../lib/recurso.js';
import { crearFlujo, rutasFlujo } from '../../lib/estados.js';
import { prepararHistorial, registrarHistorial, leerHistorial } from '../../lib/historial.js';
import { enviarCsv } from '../../lib/csv.js';
import { crearAlertas } from '../../lib/alertas.js';
import { crearError, noEncontrado } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';
import { requiereSesion, requiereRol } from '../../lib/auth.js';

// Módulo vacaciones (catálogo de Castor): colaboradores, cálculo de saldo legal de vacaciones
// (12 días por cada 50 semanas), solicitud de ausencias sin traslapes ni fines de semana,
// flujo de aprobación de jefatura y agenda del equipo (idea 6 del PDF).
//   /api/colaboradores                 CRUD de colaboradores (solo admin)
//   /api/colaboradores/:id/saldo       GET saldo calculado de vacaciones
//   /api/solicitudes                   CRUD de solicitudes (agente ve las suyas, admin ve todas)
//   /api/solicitudes/:id/estado        pendiente → aprobada | rechazada (solo admin) | cancelada
//   /api/vacaciones-resumen            pendientes, ausentes hoy, días del mes y saldo personal
//   /api/vacaciones-alertas            solicitudes pendientes con más de 2 días

export const DIAS_ANUALES_LEY = 12;
export const TIPOS_AUSENCIA = ['vacaciones', 'permiso_con_goce', 'permiso_sin_goce', 'incapacidad'];

export function calcularDiasHabiles(fechaInicio, fechaFin) {
  if (!fechaInicio || !fechaFin || fechaInicio > fechaFin) return 0;
  const fInicio = new Date(fechaInicio + 'T00:00:00Z');
  const fFin = new Date(fechaFin + 'T00:00:00Z');
  let dias = 0;
  const cur = new Date(fInicio);
  while (cur <= fFin) {
    const d = cur.getUTCDay(); // 0 = Domingo, 6 = Sábado
    if (d !== 0 && d !== 6) dias++;
    cur.setUTCDate(cur.getUTCDate() + 1);
  }
  return dias;
}

export function calcularSaldo(db, colaboradorId) {
  const col = db.prepare('SELECT * FROM colaboradores WHERE id = ?').get(colaboradorId);
  if (!col) throw noEncontrado('Colaborador');

  const hoy = new Date();
  const ingreso = new Date(col.fecha_ingreso + 'T00:00:00');
  const diffMs = Math.max(0, hoy - ingreso);
  const semanas = diffMs / (7 * 86400000);
  const diasGanados = Math.round((col.dias_anuales * (semanas / 50)) * 10) / 10;

  const diasTomados = db.prepare(`
    SELECT COALESCE(SUM(dias_habiles), 0) AS t
    FROM solicitudes_ausencia
    WHERE colaborador_id = ? AND tipo = 'vacaciones' AND estado = 'aprobada'
  `).get(colaboradorId).t;

  const saldo = Math.round((diasGanados - diasTomados) * 10) / 10;
  return {
    colaborador_id: col.id,
    dias_anuales: col.dias_anuales,
    fecha_ingreso: col.fecha_ingreso,
    dias_ganados: diasGanados,
    dias_tomados: diasTomados,
    saldo: Math.max(0, saldo),
  };
}

export const flujoAusencias = crearFlujo({
  tabla: 'solicitudes_ausencia',
  nombre: 'Solicitud',
  transiciones: {
    pendiente: ['aprobada', 'rechazada', 'cancelada'],
    aprobada: ['cancelada'],
    rechazada: [],
    cancelada: [],
  },
  roles: {
    aprobada: ['admin'],
    rechazada: ['admin'],
  },
  alCambiar: (db, solicitud, nuevo) => {
    const ahora = new Date().toISOString();
    db.prepare('UPDATE solicitudes_ausencia SET actualizado = ? WHERE id = ?').run(ahora, solicitud.id);
  },
});

export default {
  id: 'vacaciones',
  dependencias: ['auth'],
  esquema: `
    CREATE TABLE IF NOT EXISTS colaboradores (
      id INTEGER PRIMARY KEY,
      usuario_id INTEGER NOT NULL UNIQUE REFERENCES usuarios(id) ON DELETE CASCADE,
      puesto TEXT,
      departamento TEXT,
      fecha_ingreso TEXT NOT NULL,
      dias_anuales REAL NOT NULL DEFAULT 12 CHECK (dias_anuales > 0),
      activo INTEGER NOT NULL DEFAULT 1
    );
    CREATE TABLE IF NOT EXISTS solicitudes_ausencia (
      id INTEGER PRIMARY KEY,
      colaborador_id INTEGER NOT NULL REFERENCES colaboradores(id),
      tipo TEXT NOT NULL CHECK (tipo IN ('vacaciones', 'permiso_con_goce', 'permiso_sin_goce', 'incapacidad')),
      fecha_inicio TEXT NOT NULL,
      fecha_fin TEXT NOT NULL,
      dias_habiles REAL NOT NULL CHECK (dias_habiles > 0),
      motivo TEXT,
      estado TEXT NOT NULL DEFAULT 'pendiente' CHECK (estado IN ('pendiente', 'aprobada', 'rechazada', 'cancelada')),
      nota_resolucion TEXT,
      resuelto_por INTEGER REFERENCES usuarios(id),
      creado TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
      actualizado TEXT,
      CHECK (fecha_fin >= fecha_inicio)
    );
    CREATE INDEX IF NOT EXISTS idx_colaboradores_usuario ON colaboradores(usuario_id);
    CREATE INDEX IF NOT EXISTS idx_solicitudes_colaborador ON solicitudes_ausencia(colaborador_id);
    CREATE INDEX IF NOT EXISTS idx_solicitudes_fechas ON solicitudes_ausencia(fecha_inicio, fecha_fin);
  `,
  preparar(db) {
    prepararHistorial(db);
  },
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM colaboradores').get().n > 0) return;

    const uAdmin = db.prepare("SELECT id FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get()?.id ?? 1;
    const uAgente = db.prepare("SELECT id FROM usuarios WHERE rol = 'agente' ORDER BY id LIMIT 1").get()?.id ?? 2;

    const haceAnos = (anos) => {
      const d = new Date();
      d.setFullYear(d.getFullYear() - anos);
      return d.toISOString().slice(0, 10);
    };
    const haceDias = (n) => {
      const d = new Date(Date.now() - n * 86400000);
      return d.toISOString().slice(0, 10);
    };
    const haceDiasIso = (n) => new Date(Date.now() - n * 86400000).toISOString();
    const masDias = (n) => {
      const d = new Date(Date.now() + n * 86400000);
      return d.toISOString().slice(0, 10);
    };

    const insCol = db.prepare('INSERT INTO colaboradores (usuario_id, puesto, departamento, fecha_ingreso, dias_anuales) VALUES (?, ?, ?, ?, ?)');
    const col1 = insCol.run(uAdmin, 'Directora de Operaciones', 'Administración', haceAnos(3), 12).lastInsertRowid;
    const col2 = insCol.run(uAgente, 'Especialista de Soporte', 'Servicio al Cliente', haceAnos(1), 12).lastInsertRowid;

    const insSol = db.prepare(`
      INSERT INTO solicitudes_ausencia (colaborador_id, tipo, fecha_inicio, fecha_fin, dias_habiles, motivo, estado, nota_resolucion, resuelto_por, creado)
      VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
    `);

    // 1. Solicitud aprobada previa (vacaciones ya disfrutadas)
    const f1Inicio = haceDias(30);
    const f1Fin = haceDias(26);
    const sol1 = insSol.run(col2, 'vacaciones', f1Inicio, f1Fin, calcularDiasHabiles(f1Inicio, f1Fin), 'Vacaciones familiares en Guanacaste', 'aprobada', 'Aprobado jefatura', uAdmin, haceDiasIso(40)).lastInsertRowid;

    // 2. Solicitud pendiente con más de 2 días (para disparar alerta de jefatura)
    const f2Inicio = masDias(20);
    const f2Fin = masDias(24);
    const sol2 = insSol.run(col2, 'vacaciones', f2Inicio, f2Fin, calcularDiasHabiles(f2Inicio, f2Fin), 'Semana de descanso programada', 'pendiente', null, null, haceDiasIso(3)).lastInsertRowid;

    // 3. Ausencia aprobada hoy (permiso con goce)
    const hoy = new Date().toISOString().slice(0, 10);
    const sol3 = insSol.run(col1, 'permiso_con_goce', hoy, hoy, 1, 'Cita médica CCSS', 'aprobada', 'Permiso médico autorizado', uAdmin, haceDiasIso(5)).lastInsertRowid;

    const adminUser = db.prepare("SELECT id FROM usuarios WHERE rol = 'admin' ORDER BY id LIMIT 1").get();
    const agenteUser = db.prepare("SELECT id FROM usuarios WHERE rol = 'agente' ORDER BY id LIMIT 1").get();
    if (!adminUser) return;
    const adminId = adminUser.id;
    const agenteId = agenteUser?.id ?? adminId;

    const insHistorial = db.prepare(`
      INSERT INTO historial (entidad, entidad_id, accion, detalle, usuario_id, fecha)
      VALUES (?, ?, ?, ?, ?, ?)
    `);

    // Solicitud 1 (aprobada previa, col2 / uAgente):
    // Creación en fecha haceDiasIso(40), aprobación en haceDiasIso(35) (antes de f1Inicio que es hace 30 días)
    const habiles1 = calcularDiasHabiles(f1Inicio, f1Fin);
    insHistorial.run('solicitudes_ausencia', sol1, 'creacion', `Solicitud de vacaciones (${habiles1} días hábiles) del ${f1Inicio} al ${f1Fin}`, agenteId, haceDiasIso(40));
    insHistorial.run('solicitudes_ausencia', sol1, 'estado', 'pendiente → aprobada', adminId, haceDiasIso(35));

    // Solicitud 2 (pendiente, col2 / uAgente):
    // Solo creación en fecha haceDiasIso(3)
    const habiles2 = calcularDiasHabiles(f2Inicio, f2Fin);
    insHistorial.run('solicitudes_ausencia', sol2, 'creacion', `Solicitud de vacaciones (${habiles2} días hábiles) del ${f2Inicio} al ${f2Fin}`, agenteId, haceDiasIso(3));

    // Solicitud 3 (aprobada hoy, col1 / uAdmin):
    // Creación en haceDiasIso(5), aprobación en haceDiasIso(4) (antes de hoy)
    insHistorial.run('solicitudes_ausencia', sol3, 'creacion', `Solicitud de permiso con goce (1 días hábiles) del ${hoy} al ${hoy}`, adminId, haceDiasIso(5));
    insHistorial.run('solicitudes_ausencia', sol3, 'estado', 'pendiente → aprobada', adminId, haceDiasIso(4));
  },
  montar(app, db) {
    const sesion = requiereSesion(db);

    // 1. Recurso Colaboradores (gestión de equipo)
    const routerColaboradores = express.Router();
    routerColaboradores.get('/:id/saldo', (req, res) => {
      const id = Number(req.params.id);
      if (req.usuario.rol !== 'admin') {
        const colPropio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (!colPropio || colPropio.id !== id) {
          throw crearError(403, 'Solo puedes consultar tu propio saldo de vacaciones');
        }
      }
      res.json(calcularSaldo(db, id));
    });

    // Crear, editar, desactivar y listado completo de colaboradores son exclusivos para admin
    app.use('/api/colaboradores', sesion, routerColaboradores, requiereRol('admin'), crearRecurso(db, {
      tabla: 'colaboradores',
      nombre: 'Colaborador',
      esquema: {
        usuario_id: { tipo: 'id', requerido: true, etiqueta: 'Usuario' },
        puesto: { tipo: 'texto', max: 80, etiqueta: 'Puesto' },
        departamento: { tipo: 'texto', max: 80, etiqueta: 'Departamento' },
        fecha_ingreso: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de ingreso' },
        dias_anuales: { tipo: 'numero', min: 1, defecto: 12, etiqueta: 'Días anuales' },
        activo: { tipo: 'booleano', defecto: 1, etiqueta: 'Activo' },
      },
      seleccion: 'colaboradores.*, usuarios.nombre AS colaborador, usuarios.correo, usuarios.rol',
      desde: 'colaboradores JOIN usuarios ON usuarios.id = colaboradores.usuario_id',
      buscarEn: ['usuarios.nombre', 'colaboradores.puesto', 'colaboradores.departamento'],
      ordenables: ['usuarios.nombre', 'colaboradores.fecha_ingreso'],
      ordenDefecto: 'usuarios.nombre ASC',
    }));

    // 2. Rutas y reglas de Solicitudes de Ausencia
    const routerSolicitudes = express.Router();

    const leerSolicitud = (id) => db.prepare(`
      SELECT s.*, u.nombre AS colaborador, u.correo AS colaborador_correo, col.puesto, col.departamento
      FROM solicitudes_ausencia s
      JOIN colaboradores col ON col.id = s.colaborador_id
      JOIN usuarios u ON u.id = col.usuario_id
      WHERE s.id = ?
    `).get(id);

    // Interceptor para cambio de estado: valida reglas de rol, nota de rechazo y cancelación de aprobada
    routerSolicitudes.post('/:id/estado', (req, res) => {
      const id = Number(req.params.id);
      const solicitud = leerSolicitud(id);
      if (!solicitud) throw noEncontrado('Solicitud');

      const { estado, nota } = req.body || {};
      if (!estado) throw crearError(400, 'Se esperaba el estado a transicionar');

      // Restricción: solo admin aprueba o rechaza
      if (['aprobada', 'rechazada'].includes(estado) && req.usuario.rol !== 'admin') {
        throw crearError(403, 'Solo una jefatura o administrador puede aprobar o rechazar solicitudes');
      }

      // Restricción: nota obligatoria al rechazar
      if (estado === 'rechazada' && (!nota || !String(nota).trim())) {
        throw crearError(400, 'Debes ingresar un motivo o nota de resolución al rechazar la solicitud', { nota: 'La nota es obligatoria al rechazar' });
      }

      // Restricción de cancelación por parte del agente: solo cancela sus propias solicitudes
      if (estado === 'cancelada') {
        const colUsuario = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (req.usuario.rol !== 'admin' && (!colUsuario || colUsuario.id !== solicitud.colaborador_id)) {
          throw crearError(403, 'Solo puedes cancelar tus propias solicitudes de ausencia');
        }

        // Si la solicitud estaba aprobada, solo se puede cancelar si todavía no ha iniciado
        if (solicitud.estado === 'aprobada') {
          const hoy = new Date().toISOString().slice(0, 10);
          if (solicitud.fecha_inicio <= hoy) {
            throw crearError(409, 'No se puede cancelar una ausencia aprobada que ya inició o finalizó');
          }
        }
      }

      // Ejecutar cambio de estado con el flujo
      const resultado = flujoAusencias.transicionar(db, id, estado, { usuario: req.usuario, nota });
      if (nota) {
        db.prepare('UPDATE solicitudes_ausencia SET nota_resolucion = ?, resuelto_por = ? WHERE id = ?').run(nota.trim(), req.usuario.id, id);
      } else if (['aprobada', 'rechazada'].includes(estado)) {
        db.prepare('UPDATE solicitudes_ausencia SET resuelto_por = ? WHERE id = ?').run(req.usuario.id, id);
      }
      res.json(leerSolicitud(id));
    });

    // Crear solicitud con validaciones de días hábiles, traslapes y saldo de vacaciones
    routerSolicitudes.post('/', (req, res) => {
      let colaboradorId = req.body.colaborador_id ? Number(req.body.colaborador_id) : null;

      // Si es agente, forzar su propio colaborador_id
      if (req.usuario.rol === 'agente' || !colaboradorId) {
        const propio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (!propio) {
          throw crearError(409, 'No tienes un perfil de colaborador asignado en el sistema');
        }
        colaboradorId = propio.id;
      }

      const datos = validar(req.body, {
        tipo: { tipo: 'opcion', requerido: true, opciones: TIPOS_AUSENCIA, etiqueta: 'Tipo de ausencia' },
        fecha_inicio: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de inicio' },
        fecha_fin: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de fin' },
        motivo: { tipo: 'texto', max: 500, etiqueta: 'Motivo' },
      });

      if (datos.fecha_fin < datos.fecha_inicio) {
        throw crearError(400, 'La fecha de fin debe ser posterior o igual a la de inicio', { fecha_fin: 'Debe ser posterior o igual al inicio' });
      }

      const diasHabiles = calcularDiasHabiles(datos.fecha_inicio, datos.fecha_fin);
      if (diasHabiles <= 0) {
        throw crearError(400, 'El periodo seleccionado no contiene días hábiles laborales (lunes a viernes)', { fecha_inicio: 'Periodo sin días hábiles' });
      }

      // 1. Validación de traslapes (no puede traslapar con pendiente ni aprobada de la misma persona)
      const choque = db.prepare(`
        SELECT s.* FROM solicitudes_ausencia s
        WHERE s.colaborador_id = ?
          AND s.estado IN ('pendiente', 'aprobada')
          AND s.fecha_inicio <= ? AND s.fecha_fin >= ?
        LIMIT 1
      `).get(colaboradorId, datos.fecha_fin, datos.fecha_inicio);

      if (choque) {
        throw crearError(409, `Ya existe una solicitud en ese periodo (${choque.fecha_inicio} al ${choque.fecha_fin})`, { fecha_inicio: 'El periodo choca con otra solicitud activa' });
      }

      // 2. Validación de saldo suficiente si es vacaciones
      if (datos.tipo === 'vacaciones') {
        const { saldo } = calcularSaldo(db, colaboradorId);
        if (diasHabiles > saldo) {
          throw crearError(409, `Saldo de vacaciones insuficiente: dispones de ${saldo} días y solicitas ${diasHabiles}`, { dias_habiles: `Máximo disponible: ${saldo}` });
        }
      }

      const sol = db.prepare(`
        INSERT INTO solicitudes_ausencia (colaborador_id, tipo, fecha_inicio, fecha_fin, dias_habiles, motivo, estado)
        VALUES (?, ?, ?, ?, ?, ?, 'pendiente') RETURNING *
      `).get(colaboradorId, datos.tipo, datos.fecha_inicio, datos.fecha_fin, diasHabiles, datos.motivo || null);

      registrarHistorial(db, {
        entidad: 'solicitudes_ausencia',
        entidadId: sol.id,
        accion: 'creacion',
        detalle: `Solicitud de ${datos.tipo.replace(/_/g, ' ')} (${diasHabiles} días hábiles) del ${datos.fecha_inicio} al ${datos.fecha_fin}`,
        usuarioId: req.usuario.id,
      });

      res.status(201).json(leerSolicitud(sol.id));
    });

    // Manejador propio de listado para GET /api/solicitudes y /api/solicitudes/exportar.csv:
    // Decisión de diseño: En Express 5, req.query es de solo lectura (getter en el prototipo),
    // por lo que mutar la URL o usar Object.defineProperty es propenso a fallos. Implementar
    // este manejador dedicado aplica la regla de dominio limpiamente: un agente siempre ve
    // únicamente sus propias solicitudes, mientras que un admin puede ver todas o filtrar.
    function construirConsultaSolicitudes(req) {
      const esAdmin = req.usuario.rol === 'admin';
      let colIdFiltro = null;
      if (!esAdmin) {
        const propio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (!propio) return { sinResultados: true };
        colIdFiltro = propio.id;
      } else if (req.query.colaborador_id) {
        colIdFiltro = Number(req.query.colaborador_id);
      }

      const condiciones = [];
      const parametros = [];

      if (colIdFiltro !== null) {
        condiciones.push('solicitudes_ausencia.colaborador_id = ?');
        parametros.push(colIdFiltro);
      }
      if (req.query.estado) {
        condiciones.push('solicitudes_ausencia.estado = ?');
        parametros.push(req.query.estado);
      }
      if (req.query.tipo) {
        condiciones.push('solicitudes_ausencia.tipo = ?');
        parametros.push(req.query.tipo);
      }
      const q = typeof req.query.q === 'string' ? req.query.q.trim() : '';
      if (q) {
        condiciones.push("(usuarios.nombre LIKE ? ESCAPE '\\' OR solicitudes_ausencia.motivo LIKE ? ESCAPE '\\' OR colaboradores.departamento LIKE ? ESCAPE '\\')");
        const patron = `%${q.replace(/[\\%_]/g, (m) => `\\${m}`)}%`;
        parametros.push(patron, patron, patron);
      }

      const donde = condiciones.length ? `WHERE ${condiciones.join(' AND ')}` : '';
      const desde = `solicitudes_ausencia
        JOIN colaboradores ON colaboradores.id = solicitudes_ausencia.colaborador_id
        JOIN usuarios ON usuarios.id = colaboradores.usuario_id`;
      const seleccion = 'solicitudes_ausencia.*, usuarios.nombre AS colaborador, colaboradores.puesto, colaboradores.departamento';

      return { sinResultados: false, donde, desde, seleccion, parametros };
    }

    // Exportar CSV montado ANTES de /:id para evitar colisión de ruta en Express
    routerSolicitudes.get('/exportar.csv', (req, res) => {
      const consulta = construirConsultaSolicitudes(req);
      const cols = [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'colaborador', titulo: 'Colaborador' },
        { campo: 'tipo', titulo: 'Tipo' },
        { campo: 'fecha_inicio', titulo: 'Inicio' },
        { campo: 'fecha_fin', titulo: 'Fin' },
        { campo: 'dias_habiles', titulo: 'Días hábiles' },
        { campo: 'estado', titulo: 'Estado' },
        { campo: 'motivo', titulo: 'Motivo' },
      ];
      if (consulta.sinResultados) {
        return enviarCsv(res, 'solicitudes_ausencia', [], cols);
      }
      const { donde, desde, seleccion, parametros } = consulta;
      const filas = db.prepare(`SELECT ${seleccion} FROM ${desde} ${donde} ORDER BY solicitudes_ausencia.creado DESC`).all(...parametros);
      enviarCsv(res, 'solicitudes_ausencia', filas, cols);
    });

    routerSolicitudes.get('/', (req, res) => {
      const consulta = construirConsultaSolicitudes(req);
      if (consulta.sinResultados) {
        return res.json({ datos: [], total: 0, pagina: 1, porPagina: 20, paginas: 1 });
      }
      const { donde, desde, seleccion, parametros } = consulta;
      const total = db.prepare(`SELECT COUNT(*) AS total FROM ${desde} ${donde}`).get(...parametros).total;
      const todos = req.query.todos === '1';
      const porPagina = todos ? 1000 : Math.min(Math.max(Number.parseInt(req.query.porPagina, 10) || 20, 1), 100);
      const paginas = Math.max(1, Math.ceil(total / porPagina));
      const pagina = todos ? 1 : Math.min(Math.max(Number.parseInt(req.query.pagina, 10) || 1, 1), paginas);

      let ordenSql = 'solicitudes_ausencia.creado DESC';
      if (req.query.orden === 'fecha_inicio' || req.query.orden === 'solicitudes_ausencia.fecha_inicio') {
        ordenSql = `solicitudes_ausencia.fecha_inicio ${req.query.dir === 'desc' ? 'DESC' : 'ASC'}`;
      } else if (req.query.orden === 'creado' || req.query.orden === 'solicitudes_ausencia.creado') {
        ordenSql = `solicitudes_ausencia.creado ${req.query.dir === 'desc' ? 'DESC' : 'ASC'}`;
      }

      const datos = db.prepare(
        `SELECT ${seleccion} FROM ${desde} ${donde} ORDER BY ${ordenSql} LIMIT ? OFFSET ?`
      ).all(...parametros, porPagina, (pagina - 1) * porPagina);

      res.json({ datos, total, pagina, porPagina, paginas });
    });

    // Bloqueo de modificación: una solicitud de ausencia no se edita después de creada (409)
    routerSolicitudes.put('/:id', () => {
      throw crearError(409, 'Una solicitud de ausencia no puede modificarse una vez creada; cancélala y crea una nueva si es necesario');
    });

    // Historial de la solicitud con la misma regla de pertenencia por rol
    routerSolicitudes.get('/:id/historial', (req, res, next) => {
      const id = Number(req.params.id);
      if (Number.isNaN(id)) return next();
      const sol = leerSolicitud(id);
      if (!sol) throw noEncontrado('Solicitud');
      if (req.usuario.rol !== 'admin') {
        const colPropio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (!colPropio || colPropio.id !== sol.colaborador_id) {
          throw noEncontrado('Solicitud');
        }
      }
      res.json(leerHistorial(db, 'solicitudes_ausencia', id));
    });

    // Detalle de solicitud: un agente solo puede ver sus propias solicitudes (404 para ajenas)
    routerSolicitudes.get('/:id', (req, res, next) => {
      const id = Number(req.params.id);
      if (Number.isNaN(id)) return next();
      const sol = leerSolicitud(id);
      if (!sol) throw noEncontrado('Solicitud');
      if (req.usuario.rol !== 'admin') {
        const colPropio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
        if (!colPropio || colPropio.id !== sol.colaborador_id) {
          throw noEncontrado('Solicitud');
        }
      }
      res.json(sol);
    });

    app.use('/api/solicitudes', sesion, routerSolicitudes, crearRecurso(db, {
      tabla: 'solicitudes_ausencia',
      nombre: 'Solicitud',
      esquema: {
        colaborador_id: { tipo: 'id', requerido: true, etiqueta: 'Colaborador' },
        tipo: { tipo: 'opcion', requerido: true, opciones: TIPOS_AUSENCIA, etiqueta: 'Tipo' },
        fecha_inicio: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de inicio' },
        fecha_fin: { tipo: 'fecha', requerido: true, etiqueta: 'Fecha de fin' },
        motivo: { tipo: 'texto', max: 500, etiqueta: 'Motivo' },
      },
      seleccion: 'solicitudes_ausencia.*, usuarios.nombre AS colaborador, colaboradores.puesto, colaboradores.departamento',
      desde: `solicitudes_ausencia
        JOIN colaboradores ON colaboradores.id = solicitudes_ausencia.colaborador_id
        JOIN usuarios ON usuarios.id = colaboradores.usuario_id`,
      buscarEn: ['usuarios.nombre', 'solicitudes_ausencia.motivo', 'colaboradores.departamento'],
      ordenables: ['solicitudes_ausencia.fecha_inicio', 'solicitudes_ausencia.creado'],
      ordenDefecto: 'solicitudes_ausencia.creado DESC',
      filtros: ['solicitudes_ausencia.estado', 'solicitudes_ausencia.tipo', 'solicitudes_ausencia.colaborador_id'],
      columnasCsv: [
        { campo: 'id', titulo: 'N.º' },
        { campo: 'colaborador', titulo: 'Colaborador' },
        { campo: 'tipo', titulo: 'Tipo' },
        { campo: 'fecha_inicio', titulo: 'Inicio' },
        { campo: 'fecha_fin', titulo: 'Fin' },
        { campo: 'dias_habiles', titulo: 'Días hábiles' },
        { campo: 'estado', titulo: 'Estado' },
        { campo: 'motivo', titulo: 'Motivo' },
      ],
      reglas: {
        alActualizar: () => {
          throw crearError(409, 'Una solicitud de ausencia no puede modificarse una vez creada; cancélala y crea una nueva si es necesario');
        },
        alEliminar: () => {
          throw crearError(409, 'Las solicitudes de ausencia no se eliminan; cancélalas para conservar el historial');
        },
      },
    }));

    // 3. Resumen de Vacaciones
    app.use('/api/vacaciones-resumen', sesion, (req, res) => {
      const hoy = new Date().toISOString().slice(0, 10);
      const pendientes = db.prepare("SELECT COUNT(*) AS c FROM solicitudes_ausencia WHERE estado = 'pendiente'").get().c;
      const ausentesHoy = db.prepare(`
        SELECT COUNT(DISTINCT colaborador_id) AS c
        FROM solicitudes_ausencia
        WHERE estado = 'aprobada' AND ? BETWEEN fecha_inicio AND fecha_fin
      `).get(hoy).c;
      const diasMes = db.prepare(`
        SELECT COALESCE(SUM(dias_habiles), 0) AS c
        FROM solicitudes_ausencia
        WHERE estado = 'aprobada' AND strftime('%Y-%m', fecha_inicio) = strftime('%Y-%m', 'now')
      `).get().c;

      let miSaldo = null;
      const colPropio = db.prepare('SELECT id FROM colaboradores WHERE usuario_id = ?').get(req.usuario.id);
      if (colPropio) {
        miSaldo = calcularSaldo(db, colPropio.id).saldo;
      }

      res.json({
        pendientes,
        ausentes_hoy: ausentesHoy,
        dias_aprobados_mes: diasMes,
        mi_saldo: miSaldo,
      });
    });

    // 4. Alertas de Vacaciones (solicitudes pendientes con más de 2 días de antigüedad)
    // Decisión de diseño: La gestión y resolución de solicitudes de ausencia pendientes
    // corresponde exclusivamente a la jefatura/administración. Por tanto, se protege esta
    // ruta con requiereRol('admin') para evitar que un agente acceda a nombres, fechas
    // y motivos de ausencias de otros colaboradores.
    app.use('/api/vacaciones-alertas', sesion, requiereRol('admin'), crearAlertas(db, [
      {
        tipo: 'solicitud_pendiente',
        tono: 'aviso',
        icono: 'calendario',
        sql: `SELECT s.id, s.tipo, s.fecha_inicio, s.fecha_fin, s.dias_habiles, u.nombre AS colaborador
              FROM solicitudes_ausencia s
              JOIN colaboradores c ON c.id = s.colaborador_id
              JOIN usuarios u ON u.id = c.usuario_id
              WHERE s.estado = 'pendiente'
                AND s.creado < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-2 days')
              ORDER BY s.creado ASC`,
        titulo: (s) => `Solicitud de ${s.colaborador} pendiente`,
        descripcion: (s) => `${s.tipo.replace(/_/g, ' ')} · ${s.dias_habiles} días (${s.fecha_inicio} al ${s.fecha_fin})`,
        enlace: (s) => `/vacaciones?id=${s.id}`,
      },
    ]));
  },
};
