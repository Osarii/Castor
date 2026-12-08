import { expect, test } from 'bun:test';
import { comandoProyecto, direccionPredeterminada, direccionProyecto, estadoVistaPrevia, nombreArchivoCorto } from './vistaPreviaModelo';

test('distingue una vista por abrir, conectando, sin servidor y lista', () => {
  expect(estadoVistaPrevia(false, false, false)).toBe('sin-proyecto');
  expect(estadoVistaPrevia(false, false, true)).toBe('conectando');
  expect(estadoVistaPrevia(true, false, true)).toBe('conectando');
  expect(estadoVistaPrevia(true, false, false)).toBe('sin-servidor');
  expect(estadoVistaPrevia(true, true, true)).toBe('lista');
});

test('prefiere una dirección local documentada y conserva el puerto esperado del stack', () => {
  expect(direccionProyecto('Abre `http://localhost:8080/app`.', ['Next.js'])).toBe('http://localhost:8080/app');
  expect(direccionProyecto('Abre http://[::1]:8080/app.', [])).toBe('http://[::1]:8080/app');
  expect(direccionProyecto('Visita `localhost:4321/docs`.', ['Next.js'])).toBe('http://localhost:4321/docs');
  expect(direccionProyecto('Abre localhost:4321.ejemplo.com o http://localhost:65536.', [])).toBe(direccionPredeterminada);
  expect(direccionProyecto('Arranca el servidor.', ['Next.js'], 'npm run dev -- --port=4321')).toBe('http://127.0.0.1:4321');
  expect(direccionProyecto('Abre https://quimera.example/', ['Next.js'])).toBe('http://127.0.0.1:3000');
  expect(direccionProyecto('Abre http://localhost@quimera.example/', [])).toBe(direccionPredeterminada);
  expect(direccionProyecto('Abre http://nombre@localhost:5173/', [])).toBe(direccionPredeterminada);
});

test('usa el comando del informe o la detección y distingue la ausencia de dato', () => {
  expect(comandoProyecto('En la carpeta, ejecuta `pnpm dev`.', 'npm run dev')).toBe('pnpm dev');
  expect(comandoProyecto('Ejecuta `npm run dev -- --port 4321`.', 'npm run dev')).toBe('npm run dev -- --port 4321');
  expect(comandoProyecto('Ejecuta `npm run dev -- --port 4321 && otro`.', 'npm run dev')).toBe('npm run dev');
  expect(comandoProyecto('Ejecuta el servidor en la terminal.', ' npm run dev ')).toBe('npm run dev');
  expect(comandoProyecto('No se encontró un comando.', '')).toBe('');
});

test('recorta rutas largas preservando el nombre del archivo', () => {
  expect(nombreArchivoCorto('src/App.svelte')).toBe('src/App.svelte');
  expect(nombreArchivoCorto('src/lib/proyecto/vistas/App.svelte')).toBe('src/l…/vistas/App.svelte');
});
