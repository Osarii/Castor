import express from 'express';
import { prepararAuth, crearUsuario, rutasAuth, requiereSesion, requiereRol, hashearClave } from '../../lib/auth.js';
import { crearRecurso } from '../../lib/recurso.js';
import { crearError } from '../../lib/errores.js';
import { validar } from '../../lib/validar.js';

// Módulo auth (catálogo de Castor): usuarios, sesión y roles.
//   /api/auth/login · /api/auth/logout · /api/auth/yo
//   /api/usuarios   (solo admin) listar, crear, cambiar nombre, rol o estado activo, restablecer clave
// Los roles válidos se ajustan en ROLES. Los demás módulos protegen sus rutas con requiereSesion(db).
export const ROLES = ['admin', 'agente'];

const ESQUEMA_USUARIO = {
  nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
  correo: { tipo: 'correo', requerido: true, etiqueta: 'Correo' },
  rol: { tipo: 'opcion', requerido: true, opciones: ROLES, etiqueta: 'Rol' },
  activo: { tipo: 'booleano', defecto: 1, etiqueta: 'Activo' },
};

export default {
  id: 'auth',
  dependencias: [],
  preparar(db) {
    prepararAuth(db);
  },
  sembrar(db) {
    const hay = db.prepare('SELECT COUNT(*) AS n FROM usuarios').get().n;
    if (hay > 0) return;
    // Usuarios de demostración: cambia las claves antes de publicar la app.
    crearUsuario(db, { nombre: 'Daniela Mora', correo: 'admin@correo.cr', clave: 'clave-admin-1', rol: 'admin' });
    crearUsuario(db, { nombre: 'Esteban Rojas', correo: 'agente@correo.cr', clave: 'clave-agente-1', rol: 'agente' });
  },
  montar(app, db) {
    app.use('/api/auth', rutasAuth(db));

    const usuarios = express.Router();
    usuarios.use(requiereSesion(db), requiereRol('admin'));
    usuarios.post('/', (req, res) => {
      const datos = validar(req.body, { ...ESQUEMA_USUARIO, clave: { tipo: 'texto', requerido: true, min: 8, etiqueta: 'Contraseña' } });
      res.status(201).json(crearUsuario(db, datos));
    });
    usuarios.post('/:id/clave', (req, res) => {
      const { clave } = validar(req.body, { clave: { tipo: 'texto', requerido: true, min: 8, etiqueta: 'Contraseña' } });
      const r = db.prepare('UPDATE usuarios SET clave = ? WHERE id = ?').run(hashearClave(clave), Number(req.params.id));
      if (r.changes === 0) throw crearError(404, 'Usuario no encontrado');
      db.prepare('DELETE FROM sesiones WHERE usuario_id = ?').run(Number(req.params.id));
      res.status(204).end();
    });
    usuarios.use(crearRecurso(db, {
      tabla: 'usuarios',
      nombre: 'Usuario',
      esquema: ESQUEMA_USUARIO,
      seleccion: 'usuarios.id, usuarios.nombre, usuarios.correo, usuarios.rol, usuarios.activo',
      buscarEn: ['usuarios.nombre', 'usuarios.correo'],
      ordenables: ['usuarios.nombre', 'usuarios.rol'],
      ordenDefecto: 'usuarios.nombre ASC',
      filtros: ['usuarios.rol'],
      columnasCsv: [{ campo: 'nombre', titulo: 'Nombre' }, { campo: 'correo', titulo: 'Correo' }, { campo: 'rol', titulo: 'Rol' }],
      reglas: {
        alActualizar: (_db, id, datos, actual) => {
          const quedanAdmins = db.prepare("SELECT COUNT(*) AS n FROM usuarios WHERE rol = 'admin' AND activo = 1 AND id <> ?").get(id).n;
          if (actual.rol === 'admin' && (datos.rol && datos.rol !== 'admin' || datos.activo === 0) && quedanAdmins === 0) {
            throw crearError(409, 'Debe quedar al menos un administrador activo');
          }
        },
        alEliminar: () => { throw crearError(409, 'Los usuarios no se eliminan; desactívalos para conservar su historial'); },
      },
    }));
    app.use('/api/usuarios', usuarios);
  },
};
