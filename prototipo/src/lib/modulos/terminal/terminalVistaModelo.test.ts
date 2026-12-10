import { expect, test } from 'bun:test';
import { motivoTerminal, proyectoSesion, proyectosConCarpeta, resumirSesiones } from './terminalVistaModelo';

test('solo una sesión iniciada puede ocupar un proceso en ejecución', () => {
  const solicitud = { clave: 'terminal' };
  expect(resumirSesiones([
    { estado: 'Sin iniciar' }, { solicitud, estado: 'En ejecución' }, { solicitud, estado: 'Terminada' },
  ])).toEqual({ iniciadas: 2, enEjecucion: 1 });
});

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

test('el botón de terminal explica si falta una carpeta, un perfil o espacio para otra sesión', () => {
  const listo = { iniciada: false, limite: false, preparada: true, hayCarpetas: true, elegida: true, cargandoPerfiles: false, faltaPerfil: false };
  expect(motivoTerminal(listo)).toBe('');
  expect(motivoTerminal({ ...listo, hayCarpetas: false })).toContain('carpeta local');
  expect(motivoTerminal({ ...listo, elegida: false })).toContain('Elige un proyecto');
  expect(motivoTerminal({ ...listo, cargandoPerfiles: true })).toContain('se carguen los perfiles');
  expect(motivoTerminal({ ...listo, faltaPerfil: true })).toContain('Elige un perfil');
  expect(motivoTerminal({ ...listo, iniciada: true, limite: true })).toContain('Cierra una sesión');
});
