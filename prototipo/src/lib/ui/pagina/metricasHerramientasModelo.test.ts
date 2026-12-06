import { expect, test } from 'bun:test';
import { filtrar, type Nota } from '$lib/modulos/cerebro/modelo';
import {
  contarTareasConPreguntas, contarValoresDistintos, resumirCambios, resumirMemoria, resumirReportes, resumirReuniones, ultimaEdicion,
} from './metricasHerramientasModelo';

test('Memorias cuenta notas vigentes, distingue lecciones y deduplica las rutas', () => {
  const notas: Nota[] = [
    { id: '1', tarea: 'tarea', texto: 'Avance', tipo: 'avance', archivos: ['src/app.ts'] },
    { id: '2', tarea: 'tarea', texto: 'Lección', tipo: 'leccion', archivos: ['src/app.ts', 'src/main.ts'], caduca: 250 },
    { id: '3', tarea: 'tarea', texto: 'Lección anterior', tipo: 'leccion', archivos: ['src/viejo.ts'], caduca: 100 },
  ];
  expect(resumirMemoria(filtrar(notas, '', '', 100))).toEqual({ notas: 1, lecciones: 1, archivos: 2 });
  expect(resumirMemoria([])).toEqual({ notas: 0, lecciones: 0, archivos: 0 });
});

test('Preguntas distingue tareas con el mismo identificador en objetivos distintos', () => {
  const pregunta = { objetivo: 'uno', tarea: 'uno', mision: 'm1', titulo: 'Título', pregunta: '¿Cuál es el alcance?' };
  expect(contarTareasConPreguntas([pregunta, { ...pregunta, mision: 'm2' }, { ...pregunta, objetivo: 'dos' }])).toBe(2);
  expect(contarTareasConPreguntas([])).toBe(0);
});

test('Transcripciones distingue clientes únicos de reuniones con ficha consultable', () => {
  const reunion = { cuando: 'Hoy', hora: '09:00', detalle: '', cliente: 'Cliente' };
  expect(resumirReuniones([{ ...reunion, id: 'una' }, reunion, { ...reunion, cliente: '', id: 'dos' }]))
    .toEqual({ total: 3, clientes: 1, consultables: 2 });
});

test('Reportes agrupa los cinco estados sin sumar un reporte dos veces', () => {
  expect(resumirReportes([
    { status: 'nuevo' }, { status: 'en_revision' }, { status: 'planificado' }, { status: 'resuelto' }, { status: 'cerrado' },
  ])).toEqual({ bandeja: 1, seguimiento: 2, resueltos: 1, cerrados: 1 });
});

test('Notas omite la fecha del borrador anterior y compara instantes con desfases horarios', () => {
  const anterior = { id: 'apuntes', fecha: null, texto: '' };
  const reciente = { id: 'reciente', fecha: '2026-01-01T23:00:00-06:00', texto: '' };
  expect(ultimaEdicion([anterior])).toBeNull();
  expect(ultimaEdicion([reciente, anterior, { id: 'otra', fecha: '2026-01-02T00:00:00Z', texto: '' }])).toBe(reciente.fecha);
});

test('Inspector distingue archivos sin seguimiento de rutas protegidas con cambios', () => {
  expect(resumirCambios([
    { ruta: 'uno', estado: ' M', aviso: null },
    { ruta: 'dos', estado: '??', aviso: null },
    { ruta: 'tres', estado: 'UU', aviso: 'Ruta protegida' },
  ])).toEqual({ total: 3, sinSeguimiento: 1, protegidos: 1 });
});

test('cuenta una vez cada valor registrado', () => {
  expect(contarValoresDistintos([])).toBe(0);
  expect(contarValoresDistintos(['skill', 'skill', 'plugin'])).toBe(2);
});
