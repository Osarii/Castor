import { expect, test } from 'bun:test';
import type { TareaVisible } from '$lib/estado';
import { claveFilaHoy, colaDeVerificaciones, hitoActivo, resumenDeHoy, trasladosDeHoy, type FilaHoy } from './colaHoyModelo';

test('Hoy ordena los cierres de la semana y conserva la última referencia fuera de la ventana', () => {
  const hoy = new Date(2026, 11, 7, 10);
  const tarea = { id: 't', objetivo: { tareas: [
    { id: 'ayer', estado: 'verificada' }, { id: 'hoy', estado: 'verificada' }, { id: 'anterior', estado: 'verificada' },
    { id: 'curso', estado: 'en_curso' }, { id: 'sin-fecha', estado: 'verificada' },
  ] } } as TareaVisible;
  const filas = { t: { objetivo: NaN, fases: { ayer: +new Date(2026, 11, 6, 10), hoy: +hoy, curso: +hoy, anterior: +new Date(2026, 10, 20) } } };
  expect(colaDeVerificaciones([tarea], filas, hoy).recientes.map(f => f.fase.id)).toEqual(['hoy', 'ayer']);
  const despues = colaDeVerificaciones([tarea], filas, new Date(2026, 11, 20, 10));
  expect(despues.recientes).toEqual([]);
  expect(despues.ultima?.fase.id).toBe('hoy');
  expect(colaDeVerificaciones([tarea], {}, hoy).ultima).toBeUndefined();
});

test('el resumen usa conteos reales en el orden decisión y marcha', () => {
  expect(resumenDeHoy(0, 0)).toEqual([{ valor: 0, etiqueta: 'esperan tu decisión' }, { valor: 0, etiqueta: 'en marcha' }]);
  expect(resumenDeHoy(1, 4)).toEqual([{ valor: 1, etiqueta: 'espera tu decisión' }, { valor: 4, etiqueta: 'en marcha' }]);
  expect(resumenDeHoy(2, 1)[0].etiqueta).toBe('esperan tu decisión');
});

test('una corrida se mueve a decisión cuando entra una compuerta de la misma tarea', () => {
  const origen: FilaHoy = { tarea: 't', fase: 'f', grupo: 'curso' };
  const decision: FilaHoy = { ...origen, fase: 'siguiente', grupo: 'decision' };
  const ajena = { ...decision, tarea: 'otra' };
  const estados = new Map([['t', new Map([['f', 'en_curso']])]]);
  expect(trasladosDeHoy([origen], [ajena, decision], estados).movidas).toEqual(new Map([[claveFilaHoy(decision), origen]]));
  expect(trasladosDeHoy([origen], [ajena, origen], estados).movidas.size).toBe(0);
});

test('el traslado a VERIFIED espera la fecha y conserva la identidad exacta de la fase', () => {
  const origen: FilaHoy = { tarea: 't', fase: 'f', grupo: 'curso' };
  const cierre: FilaHoy = { ...origen, grupo: 'verificada' };
  const ajeno = { ...cierre, tarea: 'otra' };
  const otroCierre = { ...cierre, fase: 'anterior' };
  const curso = { ...origen, fase: 'siguiente' };
  const decision: FilaHoy = { ...curso, grupo: 'decision' };
  const estados = new Map([['t', new Map([['f', 'verificada']])]]);
  const sinFecha = trasladosDeHoy([origen], [ajeno, otroCierre, decision], estados);
  expect(sinFecha.movidas.size).toBe(0);
  expect(sinFecha.esperandoFecha).toEqual([origen]);
  const conFecha = trasladosDeHoy(sinFecha.esperandoFecha, [decision, cierre, ajeno], estados);
  expect(conFecha.movidas).toEqual(new Map([[claveFilaHoy(cierre), origen]]));
  expect(conFecha.esperandoFecha).toEqual([]);
  expect(trasladosDeHoy([origen], [], new Map()).esperandoFecha).toEqual([]);
});

test('los hitos conservan el inicio y usan pasos reales de la corrida', () => {
  const paso = { id: 'uno', tipo: 'lectura', ts: 100, titulo: '', en_curso: true, fallo: false };
  const inicial = hitoActivo([paso]);
  expect(hitoActivo([{ ...paso, ts: 150, fallo: true }], inicial)).toEqual({ inicio: 100, ultimoEn: 150, ultimo: 'Un paso registró un error' });
  expect(hitoActivo([], inicial)).toEqual(inicial);
});
