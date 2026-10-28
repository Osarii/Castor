import { crearRecurso } from '../../lib/recurso.js';
import { crearFlujo, rutasFlujo } from '../../lib/estados.js';
import { prepararHistorial } from '../../lib/historial.js';
import { sinTraslapes } from '../../lib/agenda.js';
import { crearError } from '../../lib/errores.js';
import { requiereSesion } from '../../lib/auth.js';

// Módulo citas (catálogo de Castor): reservas por profesional sin traslapes (idea 2 del PDF).
//   /api/profesionales     CRUD de profesionales (nombre, especialidad, activo)
//   /api/citas             CRUD de citas; filtro profesional_id y rango ?desde=&hasta= (AAAA-MM-DD)
//   /api/citas/:id/estado  confirmada → atendida | cancelada | no_asistio
// Si el módulo auth está instalado, las rutas piden sesión; si no, son públicas.
// Ajustes: transiciones de flujoCitas y campos del ESQUEMA_CITA.
export const flujoCitas = crearFlujo({
  tabla: 'citas',
  nombre: 'Cita',
  transiciones: { confirmada: ['atendida', 'cancelada', 'no_asistio'], atendida: [], cancelada: [], no_asistio: [] },
});

const ESQUEMA_CITA = {
  profesional_id: { tipo: 'id', requerido: true, etiqueta: 'Profesional' },
  cliente: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Cliente' },
  telefono: { tipo: 'texto', max: 20, etiqueta: 'Teléfono' },
  inicio: { tipo: 'fechahora', requerido: true, etiqueta: 'Inicio' },
  fin: { tipo: 'fechahora', requerido: true, etiqueta: 'Fin' },
  motivo: { tipo: 'texto', max: 200, etiqueta: 'Motivo' },
};

export default {
  id: 'citas',
  dependencias: [],
  esquema: `
    CREATE TABLE IF NOT EXISTS profesionales (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      especialidad TEXT,
      activo INTEGER NOT NULL DEFAULT 1
    );
    CREATE TABLE IF NOT EXISTS citas (
      id INTEGER PRIMARY KEY,
      profesional_id INTEGER NOT NULL REFERENCES profesionales(id),
      cliente TEXT NOT NULL,
      telefono TEXT,
      inicio TEXT NOT NULL,
      fin TEXT NOT NULL,
      motivo TEXT,
      estado TEXT NOT NULL DEFAULT 'confirmada',
      CHECK (fin > inicio)
    );
    CREATE INDEX IF NOT EXISTS citas_agenda ON citas (profesional_id, inicio);
  `,
  preparar(db) {
    prepararHistorial(db);
  },
  sembrar(db) {
    if (db.prepare('SELECT COUNT(*) AS n FROM profesionales').get().n > 0) return;
    db.exec("INSERT INTO profesionales (nombre, especialidad) VALUES ('Dra. Paula Céspedes', 'Odontología'), ('Dr. Andrés Solís', 'Medicina general')");
    const d = new Date();
    const hoy = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
    const cita = db.prepare('INSERT INTO citas (profesional_id, cliente, telefono, inicio, fin, motivo) VALUES (?, ?, ?, ?, ?, ?)');
    cita.run(1, 'Laura Jiménez', '8888-1234', `${hoy}T08:30`, `${hoy}T09:30`, 'Limpieza');
    cita.run(1, 'Carlos Vega', '8777-4321', `${hoy}T11:00`, `${hoy}T11:30`, 'Revisión');
    cita.run(2, 'Jorge Brenes', '8666-9876', `${hoy}T09:00`, `${hoy}T09:30`, 'Control');
  },
  montar(app, db) {
    const conAuth = db.prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name = 'sesiones'").get();
    const proteger = conAuth ? [requiereSesion(db)] : [];

    app.use('/api/profesionales', ...proteger, crearRecurso(db, {
      tabla: 'profesionales',
      nombre: 'Profesional',
      esquema: {
        nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
        especialidad: { tipo: 'texto', max: 80, etiqueta: 'Especialidad' },
        activo: { tipo: 'booleano', defecto: 1, etiqueta: 'Activo' },
      },
      buscarEn: ['profesionales.nombre', 'profesionales.especialidad'],
      ordenables: ['profesionales.nombre'],
      ordenDefecto: 'profesionales.nombre ASC',
    }));

    // Rango de fechas para la agenda: ?desde=AAAA-MM-DD&hasta=AAAA-MM-DD
    app.use('/api/citas', ...proteger, (req, res, next) => {
      if (req.method !== 'GET' || req.path !== '/' || !(req.query.desde || req.query.hasta)) return next();
      const desde = String(req.query.desde || '0000-01-01');
      const hasta = String(req.query.hasta || '9999-12-31');
      if (!/^\d{4}-\d{2}-\d{2}$/.test(desde) || !/^\d{4}-\d{2}-\d{2}$/.test(hasta)) throw crearError(400, 'Rango de fechas inválido');
      const filtroProfesional = req.query.profesional_id ? 'AND c.profesional_id = ?' : '';
      const datos = db.prepare(`
        SELECT c.*, p.nombre AS profesional FROM citas c JOIN profesionales p ON p.id = c.profesional_id
        WHERE substr(c.inicio, 1, 10) BETWEEN ? AND ? ${filtroProfesional} ORDER BY c.inicio
      `).all(desde, hasta, ...(req.query.profesional_id ? [Number(req.query.profesional_id)] : []));
      return res.json({ datos, total: datos.length, pagina: 1, porPagina: datos.length, paginas: 1 });
    }, rutasFlujo(db, flujoCitas), crearRecurso(db, {
      tabla: 'citas',
      nombre: 'Cita',
      esquema: ESQUEMA_CITA,
      seleccion: 'citas.*, profesionales.nombre AS profesional',
      desde: 'citas JOIN profesionales ON profesionales.id = citas.profesional_id',
      buscarEn: ['citas.cliente', 'citas.telefono', 'profesionales.nombre'],
      ordenables: ['citas.inicio', 'citas.cliente'],
      ordenDefecto: 'citas.inicio ASC',
      filtros: ['citas.profesional_id', 'citas.estado'],
      reglas: {
        ...sinTraslapes({ tabla: 'citas', recurso: 'profesional_id', ignorarEstados: ['cancelada'], mensaje: 'El profesional ya tiene una cita en ese horario' }),
        alEliminar: () => { throw crearError(409, 'Las citas no se eliminan; cancélalas para conservar el historial'); },
      },
    }));
  },
};
