import { describe, expect, test } from 'bun:test';
import { aplicarEnlaces, claveProyecto, mapaDeEnlaces } from './enlaceProyecto';
import type { Proyecto } from '$lib/tipos';

const p = (id: string, extra: Partial<Proyecto> = {}) => ({ id, ...extra }) as Proyecto;

describe('enlace proyecto ↔ trabajo', () => {
  test('la clave sale de la sesión o del id «proy-…»', () => {
    expect(claveProyecto(p('proy-abc'))).toBe('abc');
    expect(claveProyecto(p('x', { sesion_id: 's1' }))).toBe('s1');
    expect(claveProyecto(p('suelto'))).toBe('suelto');
  });
  test('el enlace más reciente de una clave gana', () => {
    const m = mapaDeEnlaces([
      { trabajo_id: 't2', texto: 'abc', creado: '2026-11-20T10:00:00Z' },
      { trabajo_id: 't1', texto: 'abc', creado: '2026-11-19T10:00:00Z' },
    ]);
    expect(m).toEqual({ abc: 't2' });
  });
  test('aplica trabajo_id solo a proyectos enlazados y respeta el que ya traen', () => {
    const r = aplicarEnlaces([p('proy-abc'), p('proy-zzz'), p('proy-q', { trabajo_id: 'del-servidor' })], { abc: 't1', q: 'otro' });
    expect(r.map((x) => x.trabajo_id)).toEqual(['t1', undefined, 'del-servidor']);
  });
});
