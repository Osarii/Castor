import express from 'express';

export function createApp(db) {
  const app = express();
  if (db) {
    app.locals.db = db;
  }
  app.use(express.json());

  app.get('/api/health', (req, res) => {
    res.status(200).json({ ok: true });
  });

  app.use((req, res) => {
    res.status(404).json({ error: 'Ruta no encontrada' });
  });

  app.use((err, req, res, next) => {
    const status = err.status || err.statusCode || 500;
    res.status(status).json({ error: err.message || 'Error interno del servidor' });
  });

  return app;
}
