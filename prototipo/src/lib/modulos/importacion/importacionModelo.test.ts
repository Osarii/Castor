import { expect, test } from 'bun:test';
import type { FasePrevista } from '$lib/servicios/vistaFases';
import {
  agruparHallazgos, alternarFiltroSeveridad, buscarHallazgos, contarHallazgos, hallazgosVisibles,
  objetivosSeleccionados, partesConRutas, progresoGit, recortarComandos, rechazoFases,
  seccionesInforme, tiempoAnalisis, urlGithub, type Hallazgo, type Informe,
} from './importacionModelo';

test('separa el porcentaje real de cada etapa de Git y conserva las etapas sin cifra', () => {
  expect(progresoGit('Contando objetos · 0 %')).toEqual({ etapa: 'Contando objetos', porcentaje: 0 });
  expect(progresoGit(' Comprimiendo objetos · 100 % ')).toEqual({ etapa: 'Comprimiendo objetos', porcentaje: 100 });
  expect(progresoGit('Recibiendo objetos · 40 %')).toEqual({ etapa: 'Recibiendo objetos', porcentaje: 40 });
  expect(progresoGit('Resolviendo diferencias · 2%')).toEqual({ etapa: 'Resolviendo diferencias', porcentaje: 2 });
  expect(progresoGit('Resolviendo deltas · 56 %')).toEqual({ etapa: 'Resolviendo deltas', porcentaje: 56 });
  expect(progresoGit('Preparando la rama de trabajo…')).toEqual({ etapa: 'Preparando la rama de trabajo…' });
  expect(progresoGit('Extrayendo archivos · 101 %').porcentaje).toBeUndefined();
});

test('calcula el tiempo desde el inicio real, sin acumular intervalos', () => {
  expect(tiempoAnalisis(10_000, 9_000)).toBe('00:00');
  expect(tiempoAnalisis(10_000, 72_900)).toBe('01:02');
});

test('acepta únicamente HTTPS de GitHub y normaliza el sufijo de clonación', () => {
  expect(urlGithub(' https://github.com/octocat/Hello-World.git ')).toBe('https://github.com/octocat/Hello-World');
  expect(urlGithub('https://github.com/octocat/Hello-World')).toBe('https://github.com/octocat/Hello-World');
  for (const valor of [
    '/tmp/repo', 'file:///tmp/repo', '--upload-pack=sh', 'git@github.com:u/r', 'https://github.com:443/u/r',
    'https://github.com@otro.net/u/r', 'https://github.com.ejemplo.net/u/r', 'https://github.com/u/r?x=y',
    'https://github.com/u/r#fragmento', 'https://github.com/u/%2e%2e', 'https://github.com/u/..',
    'https://github.com/-u/r', 'https://github.com/u/-r', 'https://github.com/u/r/s', 'https://github.com/u/r/',
  ]) expect(urlGithub(valor)).toBeUndefined();
});

const fases: FasePrevista[] = [
  { id: 'a', titulo: 'A', objetivo: 'Corregir validación', archivos: ['a.rs'], detalle: '', area: 'otro', depende_de: [] },
  { id: 'b', titulo: 'B', objetivo: 'Cubrir el caso límite', archivos: ['b.rs'], detalle: '', area: 'otro' },
  { id: 'c', titulo: 'C', objetivo: 'Actualizar la guía', archivos: ['c.md'], detalle: '', area: 'docs', depende_de: [] },
];

test('exige selección y conserva dependencias explícitas e implícitas', () => {
  expect(objetivosSeleccionados(fases, {}, {}).error).toBeDefined();
  expect(objetivosSeleccionados(fases, { b: true, c: true }, {}).error).toContain('dependencias');
  expect(objetivosSeleccionados(fases, { c: true }, {})).toEqual({ objetivos: { c: 'Actualizar la guía' } });
});

test('acepta solo objetivos seleccionados y respeta ediciones sin cambiar el informe', () => {
  expect(objetivosSeleccionados(fases, { a: true, b: true, desconocida: true }, { b: '  Verificar entrada vacía  ' })).toEqual({
    objetivos: { a: 'Corregir validación', b: 'Verificar entrada vacía' },
  });
  expect(fases[1].objetivo).toBe('Cubrir el caso límite');
  expect(objetivosSeleccionados(fases, { a: true }, { a: ' ' }).error).toBeDefined();
  expect(objetivosSeleccionados(fases, { a: true }, { a: '😀'.repeat(601) }).error).toBeDefined();
});

test('trata los IDs del informe como datos y no propiedades heredadas', () => {
  const fase = { ...fases[0], id: '__proto__' };
  expect(objetivosSeleccionados([fase], {}, {}).error).toBeDefined();
  const { objetivos } = objetivosSeleccionados([fase], { ['__proto__']: true }, {});
  expect(Object.hasOwn(objetivos, '__proto__')).toBe(true);
});


test('busca hallazgos por evidencia, categoría o ruta y conserva todos con filtro vacío', () => {
  const registros = [{ archivo: 'src/mod.rs', linea: 2, categoria: 'Error', detalle: 'Índice fuera de rango' }];
  for (const consulta of ['  ERROR ', 'mod.rs', 'ÍNDICE', ' ']) expect(buscarHallazgos(registros, consulta)).toEqual(registros);
  expect(buscarHallazgos(registros, 'README')).toEqual([]);
});

const hallazgosPorSeveridad: Hallazgo[] = [
  { categoria: 'Seguridad', archivo: 'src/lib.rs', linea: 1, detalle: 'Revisar permisos' },
  { categoria: 'Deuda', archivo: 'src/lib.rs', linea: 2, detalle: 'Simplificar estructura', severidad: 'leve' },
  { categoria: 'Error', archivo: 'src/lib.rs', linea: 3, detalle: 'Pérdida de datos', severidad: 'critico' },
  { categoria: 'Rendimiento', archivo: 'src/lib.rs', linea: 4, detalle: 'Carga lenta', severidad: 'medio' },
  { categoria: 'Seguridad', archivo: 'src/auth.rs', linea: 5, detalle: 'Acceso a datos privados', severidad: 'critico' },
  { categoria: 'Error', archivo: 'src/lib.rs', linea: 6, detalle: 'Revisar mensaje', severidad: null },
];

test('ordena por severidad y conserva el orden original de cada grupo', () => {
  const visibles = hallazgosVisibles(hallazgosPorSeveridad, '', null);
  expect(visibles.map(({ hallazgo }) => hallazgo.linea)).toEqual([3, 5, 4, 2, 1, 6]);
  expect(hallazgosPorSeveridad.map(h => h.linea)).toEqual([1, 2, 3, 4, 5, 6]);
});

test('cuenta cada severidad y muestra Sin clasificar en los hallazgos sin severidad', () => {
  expect(contarHallazgos(hallazgosPorSeveridad)).toEqual({ critico: 2, medio: 1, leve: 1, sinClasificar: 2 });
  const visibles = hallazgosVisibles(hallazgosPorSeveridad, '', 'sinClasificar');
  expect(visibles.map(({ clasificacion }) => clasificacion.etiqueta)).toEqual(['Sin clasificar', 'Sin clasificar']);
});

test('combina el filtro de severidad con la búsqueda y lo quita al pulsar de nuevo', () => {
  const filtro = alternarFiltroSeveridad(null, 'critico');
  const visibles = hallazgosVisibles(hallazgosPorSeveridad, 'lib.rs', filtro);
  expect(visibles.map(({ hallazgo }) => hallazgo.linea)).toEqual([3]);
  expect(alternarFiltroSeveridad(filtro, 'medio')).toBe('medio');
  const sinFiltro = alternarFiltroSeveridad(filtro, 'critico');
  expect(sinFiltro).toBeNull();
  expect(hallazgosVisibles(hallazgosPorSeveridad, 'lib.rs', sinFiltro)).toHaveLength(5);
});

test('reconstruye secciones de un informe antiguo en el orden guardado', () => {
  const texto = 'api: bun run api\nbase de datos:\nMigraciones en db/schema.sql\nsql_cli: Disponible\ncobertura_visible: Cliente';
  expect(seccionesInforme(texto)).toEqual([
    { titulo: 'API', puntos: [], comandos: ['bun run api'] },
    { titulo: 'Base de datos', puntos: ['Migraciones en db/schema.sql'], comandos: [] },
    { titulo: 'SQL CLI', puntos: ['Disponible'], comandos: [] },
    { titulo: 'Cobertura visible', puntos: ['Cliente'], comandos: [] },
  ]);
  const parrafo = 'Consultar el README.md.\n\nLa salida se genera al iniciar.';
  expect(seccionesInforme(parrafo)).toEqual([{ titulo: null, puntos: [parrafo], comandos: [] }]);
  expect(seccionesInforme(texto, seccionesInforme(parrafo))).toEqual(seccionesInforme(parrafo));
});

test('muestra el encabezado de limitación con tilde también en informes guardados', () => {
  const seccion = { titulo: 'Limitación', puntos: ['Requiere MySQL.'], comandos: [] };
  expect(seccionesInforme('limitacion: Requiere MySQL.')).toEqual([seccion]);
  expect(seccionesInforme('', [{ ...seccion, titulo: 'Limitacion' }])).toEqual([seccion]);
});

test('aceptar el plan importado abre Fases sin pedirle al motor que lo despache', async () => {
  const implementacion = await Bun.file(new URL('./estadoImportacion.svelte.ts', import.meta.url)).text();
  expect(implementacion).toContain("invoke<ObjetivoPersistente>('aceptar_plan_importacion'");
  expect(implementacion).toContain("irTarea(proyecto.id, objetivo.id, 'fases')");
  expect(implementacion).not.toContain('servicioObjetivos.continuar');
});

test('separa y recorta cinco comandos en total sin dejar fuera los puntos', () => {
  const secciones = seccionesInforme(
    'cobertura visible: Cliente\ncomandos:\nnpm run verify:ui\nnpm run verify:a\nnpm run verify:b\nnpm run verify:c\n./verify.sh\nlimitaciones:\npytest\ngo test ./...\nSin red',
  );
  const recorte = recortarComandos(secciones, false);
  expect(recorte.adicionales).toBe(2);
  expect(recorte.visibles.flatMap(s => s.comandos)).toEqual([
    'npm run verify:ui', 'npm run verify:a', 'npm run verify:b', 'npm run verify:c', './verify.sh',
  ]);
  expect(recorte.visibles[2].puntos).toEqual(['Sin red']);
  expect(recortarComandos(secciones, true).visibles).toEqual(secciones);
});

test('separa rutas copiables y conserva la puntuación de la evidencia', () => {
  const texto = 'Ver README.md, db/schema.sql y /api/salud. Abrir https://localhost:5173.';
  const partes = partesConRutas(texto);
  expect(partes.filter(p => p.ruta).map(p => p.texto)).toEqual([
    'README.md', 'db/schema.sql', '/api/salud', 'https://localhost:5173',
  ]);
  expect(partes.map(p => p.texto).join('')).toBe(texto);
});

test('agrupa hallazgos por gravedad y permite buscar por archivo y línea', () => {
  const hallazgos = ['Deuda', 'Rendimiento', 'Error', 'Accesibilidad', 'Seguridad', 'Error'].map((categoria, indice) => ({
    categoria, archivo: 'src/lib.rs', linea: indice + 1, detalle: 'Evidencia',
  }));
  const grupos = agruparHallazgos(hallazgos, '');
  expect(grupos.map(grupo => [grupo.categoria, grupo.hallazgos.length])).toEqual([
    ['Error', 2], ['Seguridad', 1], ['Rendimiento', 1], ['Accesibilidad', 1], ['Deuda', 1],
  ]);
  expect(agruparHallazgos(hallazgos, 'lib.rs:3').flatMap(grupo => grupo.hallazgos)).toEqual([hallazgos[2]]);
});

test('distingue las fases rechazadas de una revisión sin propuestas', () => {
  const informe: Informe = { resumen: '', stack: [], ejecucion: '', pruebas: '', hallazgos: [], fases: [] };
  expect(rechazoFases(informe)).toBeUndefined();
  expect(rechazoFases({ ...informe, fases_descartadas: 1 })).toContain('vuelve a analizar para verlo');
  expect(rechazoFases({ ...informe, fases_descartadas: 2, motivo_fases: 'Agrega una fase de integración.' }))
    .toBe('El agente propuso 2 fases, pero el plan no pasó la revisión: agrega una fase de integración. Vuelve a analizar o elige otro agente.');
});

test('no confunde nombres de tecnologías con rutas', () => {
  const texto = 'Node.js 22.12 o superior y Vue.js; ver README.md y src/main.js';
  expect(partesConRutas(texto).filter(p => p.ruta).map(p => p.texto)).toEqual(['README.md', 'src/main.js']);
  expect(partesConRutas(texto).map(p => p.texto).join('')).toBe(texto);
});
