import { expect, test } from 'bun:test';
import { proyectoSesion, proyectosConCarpeta } from './terminalVistaModelo';

test('usa la carpeta del proyecto y completa las rutas desde el contexto real', () => {
  const proyectos = [{ id: 'a', repo: '/a' }, { id: 'b' }, { id: 'sin-carpeta' }];
  expect(proyectosConCarpeta(proyectos, { a: { repo: '/vieja' }, b: { repo: '/b' } })).toEqual([
    { proyecto: proyectos[0], carpeta: '/a' }, { proyecto: proyectos[1], carpeta: '/b' },
  ]);
});

test('una ruta compartida no atribuye la sesión a un proyecto al azar', () => {
  const proyectos = proyectosConCarpeta([{ id: 'a', repo: '/repo' }, { id: 'b', repo: '/repo' }], {});
  expect(proyectoSesion(proyectos, undefined, '/repo')).toBeUndefined();
  expect(proyectoSesion(proyectos, 'b', '/repo')?.id).toBe('b');
  expect(proyectoSesion(proyectos.slice(0, 1), undefined, '/repo')?.id).toBe('a');
});
