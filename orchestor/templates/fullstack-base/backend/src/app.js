import express from 'express';
import { join } from 'node:path';
import { manejadorErrores, rutaNoEncontrada } from './lib/errores.js';

// Las rutas de la app se montan aquí, antes de rutaNoEncontrada. Para una tabla con CRUD completo:
//   import { crearRecurso } from './lib/recurso.js';
//   app.use('/api/productos', crearRecurso(db, { tabla: 'productos', nombre: 'Producto', esquema: {...}, buscarEn: ['nombre'] }));
// Ver README («Utilidades del backend»).
// En producción (Dockerfile) `frontendDist` apunta al build de Vite y el mismo servidor sirve la SPA.
// `modulos` (ver modulos.js) monta las rutas de cada módulo instalado del catálogo.
export function createApp(db, { frontendDist, modulos = [] } = {}) {
  const app = express();
  if (db) {
    app.locals.db = db;
  }
  app.disable('x-powered-by');
  app.use(express.json({ limit: '1mb' }));

  app.get('/api/health', (req, res) => {
    res.status(200).json({ ok: true });
  });

  for (const modulo of modulos) {
    modulo.montar?.(app, db);
  }

  if (frontendDist) {
    app.use(express.static(frontendDist, { index: false, maxAge: '1h' }));
    app.get(/^(?!\/api\/).*/, (req, res) => res.sendFile(join(frontendDist, 'index.html')));
  }

  app.use(rutaNoEncontrada);
  app.use(manejadorErrores);

  return app;
}
