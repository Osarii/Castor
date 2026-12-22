import { expect, test } from 'bun:test';
import type { EstadoTarea, TareaObjetivo } from '$lib/servicios/objetivos';
import type { EstadoProyectoHoy } from '$lib/servicios/planVivo';
import { candidatosTablero, estadoTareaTablero, etiquetaFase, resumenAlDia, faseEnJuego, filtrosConTareas, ladosTarea, lineaTarea, tituloFase } from './fasesModelo';
import { armarTablero, estadoFase, filtrarTablero, type TareaTablero } from './tableroModelo';

const fases = (...estados: EstadoTarea[]) => estados.map((estado, i) => ({ id: `${i}`, estado, criterio: `Fase ${i}: detalle` }) as TareaObjetivo);
const alDia = (...estados: EstadoTarea[]) => estados.map(e => estadoFase(e));
const proyecto = { id: 'p', nombre: 'Libros' };
const fila = (estados: EstadoTarea[], extra: Partial<TareaTablero['objetivo']> = {}) =>
  armarTablero([proyecto], [{ id: 't', titulo: 'Libros', proyecto, objetivo: { tareas: fases(...estados), ...extra } }]).grupos[0].filas[0];
const resumen = (estado: EstadoProyectoHoy) => ({ estado });

test('la fase que ya arrancó pasa la tarea a trabajando sin esperar el resumen, y al revés', () => {
  expect(estadoTareaTablero(fila(['verificada', 'en_curso']), resumen('atencion'))).toBe('trabajando');
  expect(estadoTareaTablero(fila(['verificada', 'fallida']), resumen('trabajando'))).toBe('atencion');
  expect(estadoTareaTablero(fila(['fallida', 'en_curso']), resumen('atencion'))).toBe('atencion');
});

test('manda el resumen del motor: cierre fallido, pausa y espera', () => {
  expect(estadoTareaTablero(fila(['verificada']), resumen('atencion'))).toBe('atencion');
  expect(estadoTareaTablero(fila(['verificada', 'pendiente']), resumen('pausado'))).toBe('pausado');
  expect(estadoTareaTablero(fila(['pendiente']), resumen('en_espera'))).toBe('en_espera');
  expect(estadoTareaTablero(fila(['pendiente'], { estado: 'esperando_operador' }), resumen('en_espera'))).toBe('atencion');
});

test('un resumen atrasado no ofrece acciones del estado anterior', () => {
  expect(resumenAlDia('trabajando', resumen('atencion'))).toBeUndefined();
  expect(resumenAlDia('terminado', resumen('trabajando'))).toBeUndefined();
  expect(resumenAlDia('atencion', resumen('atencion'))).toEqual(resumen('atencion'));
  expect(resumenAlDia('atencion', resumen('en_espera'))).toEqual(resumen('en_espera'));
});

test('sin resumen el estado sale de las fases', () => {
  const casos: [EstadoTarea[], EstadoProyectoHoy][] = [
    [['esperando_aprobacion'], 'atencion'], [['auditoria_incompleta'], 'atencion'], [['en_curso'], 'trabajando'], [['verificada', 'verificada'], 'terminado'], [['pendiente'], 'en_espera'], [[], 'en_espera'],
  ];
  for (const [estados, esperado] of casos) expect(estadoTareaTablero(fila(estados))).toBe(esperado);
  expect(estadoTareaTablero(fila(['pendiente'], { pausado: true }))).toBe('pausado');
  expect(estadoTareaTablero(fila(['fallida'], { cancelado: true }))).toBe('cancelado');
});

test('la fase en juego es la que espera, la que corre o la próxima', () => {
  expect(faseEnJuego(alDia('verificada', 'en_curso', 'bloqueada'))).toBe(2);
  expect(faseEnJuego(alDia('verificada', 'en_curso', 'pendiente'))).toBe(1);
  expect(faseEnJuego(alDia('verificada', 'pendiente'))).toBe(1);
  expect(faseEnJuego(alDia('verificada'))).toBeUndefined();
  expect(ladosTarea(alDia('verificada', 'parcial', 'pendiente'))).toEqual(['lista', 'atencion', 'pendiente']);
});

test('el título de la fase sale completo', () => {
  const largo = 'Estadísticas, equipamiento, combinaciones y El Rey Ahogado de la segunda parte';
  expect(tituloFase({ criterio: `${largo}: Ampliar la partida` })).toBe(largo);
  expect(tituloFase({ criterio: 'Servidor en 127.0.0.1:8080 listo' })).toBe('Servidor en 127.0.0.1:8080 listo');
  expect(tituloFase({ criterio: 'x: y', plan_fase: { titulo: 'Del plan' } as TareaObjetivo['plan_fase'] })).toBe('Del plan');
  expect(tituloFase({ criterio: '  ' })).toBe('Sin criterio definido');
});

test('cada fila dice su estado con texto', () => {
  expect(lineaTarea('atencion', alDia('verificada', 'fallida'))).toEqual({ texto: 'Te necesita, fase 2', tono: 'atencion' });
  expect(lineaTarea('atencion', alDia('verificada')).texto).toBe('Te necesita');
  expect(lineaTarea('trabajando', [], { agente: 'Codex' }).texto).toBe('Codex está trabajando');
  expect(lineaTarea('en_espera', alDia('pendiente'), { ahora: 'Esperando cuota de Codex' }).texto).toBe('Esperando cuota de Codex');
  expect(lineaTarea('en_espera', []).texto).toBe('Sin fases todavía');
});

test('los filtros vacíos se esconden, menos el elegido', () => {
  const cuentas = { todas: 3, necesitan: 0, en_curso: 1, verificadas: 2, fallidas: 0 };
  expect(filtrosConTareas(cuentas, 'todas').map(f => f.id)).toEqual(['todas', 'en_curso', 'verificadas']);
  expect(filtrosConTareas(cuentas, 'fallidas').map(f => f.id)).toEqual(['todas', 'en_curso', 'verificadas', 'fallidas']);
  expect(candidatosTablero([{ id: 'a' }, { id: 'b' }, { id: 'a' }])).toEqual([{ objetivo: 'a', antiguo: false }, { objetivo: 'b', antiguo: false }]);
});

test('toda fila que dice «Te necesita» entra en el filtro del mismo nombre', () => {
  for (const estado of ['fallida', 'fallida_auditoria', 'auditoria_incompleta', 'parcial', 'bloqueada', 'esperando_aprobacion'] as EstadoTarea[]) {
    expect(estadoTareaTablero(fila([estado]))).toBe('atencion');
    expect(fila([estado]).filtros.necesitan).toBe(true);
  }
});

test('una auditoría que el motor ya está repitiendo cuenta como trabajo en curso', () => {
  const tarea = { id: 't', titulo: 'Libros', proyecto, objetivo: { tareas: fases('verificada', 'auditoria_incompleta') } };
  const resumido = { estado: 'trabajando' as const, fases: [{ id: '0', titulo: '', estado: 'verificada' as const }, { id: '1', titulo: '', estado: 'en_curso' as const }] };
  const f = armarTablero([proyecto], [tarea], new Map([['t', resumido]])).grupos[0].filas[0];
  expect(estadoTareaTablero(f, resumido)).toBe('trabajando');
  expect(f.filtros).toMatchObject({ necesitan: false, en_curso: true });
  expect(etiquetaFase('auditoria_incompleta', f.fases[1])).toBe('En revisión');
  expect(etiquetaFase('auditoria_incompleta', 'atencion')).toBe('Auditoría incompleta');
});

test('una tarea en pausa no cuenta como en curso', () => {
  expect(fila(['pendiente'], { estado: 'en_curso', pausado: true }).filtros.en_curso).toBe(false);
  expect(fila(['en_curso'], { estado: 'en_curso', pausado: true }).filtros.en_curso).toBe(true);
  expect(fila(['fallida'], { estado: 'en_curso' }).filtros.en_curso).toBe(false);
});

test('lo que trabaja va después de lo que te necesita y antes del resto', () => {
  const ps = ['listo', 'curso', 'alto'].map(id => ({ id, nombre: id }));
  const estados: EstadoTarea[] = ['verificada', 'en_curso', 'auditoria_incompleta'];
  const tablero = armarTablero(ps, ps.map((p, i) => ({ id: p.id, titulo: p.id, proyecto: p, objetivo: { tareas: fases(estados[i]) } })));
  expect(filtrarTablero(tablero, 'todas', '').grupos.map(g => g.proyecto.id)).toEqual(['alto', 'curso', 'listo']);
});
