import { expect, test } from 'bun:test';
import { armarTablero, filtrarTablero, type TareaTablero } from './tableroModelo';
import type { TareaObjetivo, EstadoTarea } from '$lib/servicios/objetivos';

const proyectos = [{ id: 'p', nombre: 'Empanadas' }, { id: 'a', nombre: 'Andy' }, { id: 'v', nombre: 'Sin tareas' }];
const fase = (id: string, estado: EstadoTarea): TareaObjetivo => ({
  id, estado, criterio: `Criterio ${id}`, intentos: 0, intentos_agente: 0, intentos_totales: 0,
  depende_de: [], revision_manual: false, archivos_aceptacion: [], agentes: [], motivo: '',
});
const tarea = (id: string, proyecto = proyectos[0], fases: TareaObjetivo[] = []): TareaTablero => ({
  id, titulo: `Título ${id}`, proyecto, objetivo: { tareas: fases },
});

test('agrupa por proyecto y conserva varias tareas y el orden real del plan', () => {
  const fases = [fase('z', 'verificada'), fase('b', 'en_curso'), fase('a', 'pendiente')];
  const tareas = [tarea('andy', proyectos[1], [fase('1', 'esperando_aprobacion')]), tarea('uno', proyectos[0], fases), tarea('dos', proyectos[0], [fase('x', 'bloqueada')])];
  const modelo = armarTablero(proyectos, tareas);
  expect(modelo.columnas).toEqual([1, 2, 3]);
  expect(modelo.grupos.map(g => g.proyecto.id)).toEqual(['p', 'a', 'v']);
  expect(modelo.grupos[0].filas.map(f => f.tarea.titulo)).toEqual(['Título dos', 'Título uno']);
  expect(modelo.grupos[0].filas[1].celdas.map(f => f?.id)).toEqual(['z', 'b', 'a']);
  expect(modelo.grupos[0].filas[0].celdas).toBe(tareas[2].objetivo.tareas);
  expect(modelo.grupos[2].filas).toEqual([]);
  expect(modelo.grupos[0].filas[1].celdas[0]).toBe(fases[0]);
  expect(modelo.grupos[0].filas[1].tarea).toBe(tareas[1]);
});

test('prioriza atención entre proyectos y tareas sin alterar el orden de los empates ni las entradas', () => {
  const tareas = [tarea('normal'), tarea('atención', proyectos[1], [fase('a', 'bloqueada')]), tarea('otra', proyectos[1], [fase('b', 'parcial')])];
  const vista = filtrarTablero(armarTablero(proyectos, tareas), 'todas', '');
  expect(vista.grupos.map(g => g.proyecto.id)).toEqual(['a', 'p']);
  expect(vista.grupos[0].filas.map(f => f.tarea.id)).toEqual(['atención', 'otra']);
  expect(vista.sinTareas.map(p => p.id)).toEqual(['v']);
  expect(tareas.map(t => t.id)).toEqual(['normal', 'atención', 'otra']);
});

test('combina búsqueda sin tildes por proyecto o título con todos los filtros y contadores de tareas', () => {
  const tareas = [
    tarea('panadería', proyectos[0], [fase('v', 'verificada'), fase('c', 'en_curso'), fase('e', 'fallida'), fase('a', 'esperando_aprobacion')]),
    tarea('lista', proyectos[0], [fase('v1', 'verificada'), fase('v2', 'verificada')]),
    tarea('vacía', proyectos[1]),
  ];
  const modelo = armarTablero(proyectos, tareas);
  const vista = filtrarTablero(modelo, 'todas', ' EMPANADAS ');
  expect(vista.resumen).toEqual({ todas: 2, necesitan: 1, en_curso: 1, verificadas: 1, fallidas: 1 });
  for (const filtro of ['necesitan', 'en_curso', 'fallidas'] as const) {
    expect(filtrarTablero(modelo, filtro, 'PANADERIA').grupos[0].filas.map(f => f.tarea.id)).toEqual(['panadería']);
  }
  expect(filtrarTablero(modelo, 'verificadas', '').grupos[0].filas.map(f => f.tarea.id)).toEqual(['lista']);
  expect(filtrarTablero(modelo, 'todas', 'inexistente').grupos).toEqual([]);
  expect(filtrarTablero(modelo, 'en_curso', '').sinTareas).toEqual([]);
  expect(filtrarTablero(modelo, 'todas', 'sin tareas').sinTareas).toEqual([proyectos[2]]);
  expect(vista.grupos[0]).toMatchObject({ cantidad: 2, verificadas: 3, total: 6 });
});

test('el avance solo cuenta fases verificadas y no considera un plan vacío terminado', () => {
  const modelo = armarTablero(proyectos, [tarea('mixta', proyectos[0], [fase('v', 'verificada'), fase('d', 'descartada'), fase('p', 'parcial')]), tarea('vacía')]);
  expect(modelo.grupos[0].filas[0]).toMatchObject({ verificadas: 1, total: 3, filtros: { verificadas: false } });
  expect(modelo.grupos[0].filas[1]).toMatchObject({ verificadas: 0, total: 0, filtros: { verificadas: false } });
});

test('incluye espera del operador sin fases y revisión manual pendiente en atención', () => {
  const espera = tarea('espera');
  espera.objetivo.estado = 'esperando_operador';
  const manual = tarea('manual', proyectos[0], [{ ...fase('m', 'pendiente'), revision_manual: true }]);
  const vista = filtrarTablero(armarTablero(proyectos, [espera, manual]), 'necesitan', '');
  expect(vista.resumen.necesitan).toBe(2);
  expect(vista.grupos[0].filas).toHaveLength(2);
});

test('no inventa fases ni filas para proyectos eliminados y maneja planes vacíos', () => {
  expect(armarTablero([], [])).toEqual({ columnas: [], grupos: [] });
  const modelo = armarTablero(proyectos, [tarea('vacía'), tarea('huérfana', { id: 'otra', nombre: 'Eliminado' }, [fase('f', 'en_curso')])]);
  expect(modelo.columnas).toEqual([]);
  expect(modelo.grupos[0].filas[0].celdas).toEqual([]);
  expect(modelo.grupos[1].filas).toEqual([]);
});

test('las celdas usan todos los estados y criterios del motor sin traducirlos a etapas fijas', () => {
  const estados: EstadoTarea[] = ['pendiente', 'esperando_aprobacion', 'en_curso', 'verificada', 'fallida', 'descartada', 'bloqueada', 'parcial'];
  const fases = estados.map((estado, i) => fase(String(i), estado));
  const modelo = armarTablero(proyectos, [tarea('estados', proyectos[0], fases)]);
  expect(modelo.columnas).toHaveLength(8);
  expect(modelo.grupos[0].filas[0].celdas.map(f => [f?.estado, f?.criterio])).toEqual(fases.map(f => [f.estado, f.criterio]));
  const actualizado = armarTablero(proyectos, [tarea('estados', proyectos[0], [...fases].reverse())]);
  expect(actualizado.grupos[0].filas[0].celdas[0]?.id).toBe('7');
  expect(fases[0].id).toBe('0');
});
