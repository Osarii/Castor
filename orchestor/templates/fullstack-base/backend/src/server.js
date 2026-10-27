import { existsSync, readFileSync } from 'node:fs';
import { createApp } from './app.js';
import { openDatabase } from './db.js';
import { cargarModulos, prepararModulos } from './modulos.js';

// Configuración por variables de entorno (ver .env.example):
//   PORT           puerto HTTP (3000)
//   DB_PATH        archivo SQLite; sin valor la base vive en memoria y se pierde al reiniciar
//   FRONTEND_DIST  carpeta del build de Vite para servir la app desde este mismo servidor
const PORT = process.env.PORT || 3000;
const db = openDatabase(process.env.DB_PATH || ':memory:');
const modulos = await cargarModulos();
prepararModulos(db, modulos, { conDatos: true });
const seed = readFileSync(new URL('./seed.sql', import.meta.url), 'utf8');
db.exec(seed);

const frontendDist = process.env.FRONTEND_DIST && existsSync(process.env.FRONTEND_DIST) ? process.env.FRONTEND_DIST : undefined;
const app = createApp(db, { frontendDist, modulos });

app.listen(PORT, () => {
  console.log(`Backend escuchando en puerto ${PORT}${frontendDist ? ' (sirviendo el frontend)' : ''}; módulos: ${modulos.map((m) => m.id).join(', ') || 'ninguno'}`);
});
