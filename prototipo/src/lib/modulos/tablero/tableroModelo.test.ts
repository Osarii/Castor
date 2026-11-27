import { expect, test } from 'bun:test';
import { armarTablero, type TareaTablero } from './tableroModelo';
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
  expect(modelo.grupos[0].filas.map(f => f.tarea.titulo)).toEqual(['Título uno', 'Título dos']);
  expect(modelo.grupos[0].filas[0].celdas.map(f => f?.id)).toEqual(['z', 'b', 'a']);
  expect(modelo.grupos[0].filas[1].celdas).toEqual([tareas[2].objetivo.tareas[0], null, null]);
  expect(modelo.grupos[2].filas).toEqual([]);
  expect(modelo.grupos[0].filas[0].celdas[0]).toBe(fases[0]);
  expect(modelo.grupos[0].filas[0].tarea).toBe(tareas[1]);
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
