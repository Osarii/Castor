import express from 'express';
import { createHash, randomBytes, scryptSync, timingSafeEqual } from 'node:crypto';
import { crearError } from './errores.js';
import { validar } from './validar.js';

// Usuarios, sesiones y roles.
//   prepararAuth(db)                         crea las tablas usuarios y sesiones si no existen
//   crearUsuario(db, { nombre, correo, clave, rol })
//   app.use('/api/auth', rutasAuth(db))      POST /login, POST /logout, GET /yo
//   app.use('/api/x', requiereSesion(db), requiereRol('admin', 'agente'), router)
// La contraseña se guarda con scrypt y sal; el token de sesión solo se guarda como SHA-256.
const HORAS_SESION = 8;
const INTENTOS_MAXIMOS = 5;
const VENTANA_INTENTOS_MS = 15 * 60 * 1000;

export function prepararAuth(db) {
  db.exec(`
    CREATE TABLE IF NOT EXISTS usuarios (
      id INTEGER PRIMARY KEY,
      nombre TEXT NOT NULL,
      correo TEXT NOT NULL UNIQUE,
      rol TEXT NOT NULL,
      clave TEXT NOT NULL,
      activo INTEGER NOT NULL DEFAULT 1
    );
    CREATE TABLE IF NOT EXISTS sesiones (
      token TEXT PRIMARY KEY,
      usuario_id INTEGER NOT NULL REFERENCES usuarios(id) ON DELETE CASCADE,
      expira TEXT NOT NULL
    );
  `);
}

export function hashearClave(clave) {
  const sal = randomBytes(16);
  const hash = scryptSync(clave, sal, 64);
  return `scrypt$${sal.toString('hex')}$${hash.toString('hex')}`;
}

export function verificarClave(clave, guardada) {
  const [tipo, salHex, hashHex] = String(guardada).split('$');
  if (tipo !== 'scrypt' || !salHex || !hashHex) return false;
  const esperado = Buffer.from(hashHex, 'hex');
  const calculado = scryptSync(String(clave), Buffer.from(salHex, 'hex'), esperado.length);
  return timingSafeEqual(esperado, calculado);
}

const huella = (token) => createHash('sha256').update(token).digest('hex');
const publico = ({ id, nombre, correo, rol }) => ({ id, nombre, correo, rol });

export function crearUsuario(db, datos) {
  const limpio = validar(datos, {
    nombre: { tipo: 'texto', requerido: true, max: 80, etiqueta: 'Nombre' },
    correo: { tipo: 'correo', requerido: true, etiqueta: 'Correo' },
    clave: { tipo: 'texto', requerido: true, min: 8, etiqueta: 'Contraseña' },
    rol: { tipo: 'texto', requerido: true, etiqueta: 'Rol' },
  });
  const fila = db.prepare('INSERT INTO usuarios (nombre, correo, rol, clave) VALUES (?, ?, ?, ?) RETURNING id, nombre, correo, rol')
    .get(limpio.nombre, limpio.correo.toLowerCase(), limpio.rol, hashearClave(limpio.clave));
  return fila;
}

function leerToken(req) {
  const cabecera = req.headers.authorization || '';
  return cabecera.startsWith('Bearer ') ? cabecera.slice(7).trim() : null;
}

export function requiereSesion(db) {
  return (req, res, next) => {
    const token = leerToken(req);
    if (!token) return next(crearError(401, 'Inicia sesión para continuar'));
    const fila = db.prepare(`
      SELECT u.id, u.nombre, u.correo, u.rol, s.expira FROM sesiones s
      JOIN usuarios u ON u.id = s.usuario_id
      WHERE s.token = ? AND u.activo = 1
    `).get(huella(token));
    if (!fila || Date.parse(fila.expira) < Date.now()) return next(crearError(401, 'La sesión expiró; inicia sesión de nuevo'));
    req.usuario = publico(fila);
    return next();
  };
}

export function requiereRol(...roles) {
  return (req, res, next) => {
    if (!req.usuario) return next(crearError(401, 'Inicia sesión para continuar'));
    if (!roles.includes(req.usuario.rol)) return next(crearError(403, 'Tu rol no tiene permiso para esta acción'));
    return next();
  };
}

export function rutasAuth(db) {
  const router = express.Router();
  const intentos = new Map();

  router.post('/login', (req, res) => {
    const { correo, clave } = validar(req.body, {
      correo: { tipo: 'correo', requerido: true, etiqueta: 'Correo' },
      clave: { tipo: 'texto', requerido: true, etiqueta: 'Contraseña' },
    });
    const clave_ = correo.toLowerCase();
    const previo = intentos.get(clave_);
    if (previo && previo.cantidad >= INTENTOS_MAXIMOS && Date.now() - previo.desde < VENTANA_INTENTOS_MS) {
      throw crearError(429, 'Demasiados intentos; espera unos minutos');
    }
    const usuario = db.prepare('SELECT * FROM usuarios WHERE correo = ? AND activo = 1').get(clave_);
    if (!usuario || !verificarClave(clave, usuario.clave)) {
      const actual = previo && Date.now() - previo.desde < VENTANA_INTENTOS_MS ? previo : { cantidad: 0, desde: Date.now() };
      intentos.set(clave_, { ...actual, cantidad: actual.cantidad + 1 });
      throw crearError(401, 'Correo o contraseña incorrectos');
    }
    intentos.delete(clave_);
    const token = randomBytes(32).toString('hex');
    const expira = new Date(Date.now() + HORAS_SESION * 3600 * 1000).toISOString();
    db.prepare('DELETE FROM sesiones WHERE expira < ?').run(new Date().toISOString());
    db.prepare('INSERT INTO sesiones (token, usuario_id, expira) VALUES (?, ?, ?)').run(huella(token), usuario.id, expira);
    res.json({ token, usuario: publico(usuario), expira });
  });

  router.post('/logout', (req, res) => {
    const token = leerToken(req);
    if (token) db.prepare('DELETE FROM sesiones WHERE token = ?').run(huella(token));
    res.status(204).end();
  });

  router.get('/yo', requiereSesion(db), (req, res) => {
    res.json({ usuario: req.usuario });
  });

  return router;
}
