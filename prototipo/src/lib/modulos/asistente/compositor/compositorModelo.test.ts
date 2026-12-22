import { expect, test } from 'bun:test';
import {
  NOTA_PRIVACIDAD,
  chipsPortada,
  esErrorSesion,
  estadoAvisoSesion,
  etiquetaProveedor,
  etiquetaSelectorProveedor,
} from './compositorModelo';

test('formatea etiquetas de proveedor y estado vacío del selector', () => {
  expect(etiquetaProveedor('claude', '2.1.4')).toBe('Claude Code 2.1.4');
  expect(etiquetaProveedor('claude', '')).toBe('Claude Code');
  expect(etiquetaProveedor('codex', '2.1.4')).toBe('Codex');

  expect(etiquetaSelectorProveedor('', [], '', false)).toBe('Sin sesión de IA');
  expect(etiquetaSelectorProveedor('', [], '', true)).toBe('Comprobando…');
  expect(etiquetaSelectorProveedor('claude', ['claude', 'codex'], '2.1', false)).toBe('Claude Code 2.1');
  expect(etiquetaSelectorProveedor('codex', ['codex'], '', true)).toBe('Codex');
  expect(etiquetaSelectorProveedor('claude', ['claude'], '2.1', false, 'trabajo')).toBe('Claude Code 2.1 · trabajo');
});

test('el aviso de sesión aparece solo al comprobar, sin foco o ante problema de sesión', () => {
  expect(
    estadoAvisoSesion({ comprobando: false, ocupado: false, hayProveedor: true, error: '', avisoFoco: false }),
  ).toBeNull();

  expect(
    estadoAvisoSesion({ comprobando: false, ocupado: false, hayProveedor: true, error: 'Error de red', avisoFoco: false }),
  ).toBeNull();

  expect(
    estadoAvisoSesion({ comprobando: true, ocupado: false, hayProveedor: false, error: '', avisoFoco: false }),
  ).toEqual({ texto: 'Comprobando sesión de IA…', mostrarBoton: false, esProblema: false });

  expect(
    estadoAvisoSesion({ comprobando: false, ocupado: false, hayProveedor: false, error: '', avisoFoco: false }),
  ).toEqual({ texto: 'No hay una sesión de IA disponible.', mostrarBoton: true, esProblema: true });

  expect(
    estadoAvisoSesion({
      comprobando: false,
      ocupado: false,
      hayProveedor: true,
      error: 'Inicia sesión en Claude Code para continuar.',
      avisoFoco: false,
    }),
  ).toEqual({ texto: 'No hay una sesión de IA disponible.', mostrarBoton: true, esProblema: true });

  expect(
    estadoAvisoSesion({ comprobando: false, ocupado: false, hayProveedor: false, error: '', avisoFoco: true }),
  ).toEqual({ texto: 'Vuelve a Quimera para comprobar la sesión.', mostrarBoton: true, esProblema: true });

  expect(esErrorSesion('No se encontró proveedor activo')).toBe(true);
  expect(esErrorSesion('Error de formato')).toBe(false);
});

test('combina sugerencias reales primero y acciones después con tope de seis chips', () => {
  expect(chipsPortada([], false)).toEqual([
    { tipo: 'accion', accion: 'buscar', texto: 'Buscar proyectos y tareas', icono: 'buscar' },
  ]);

  expect(chipsPortada([], true).map(c => c.texto)).toEqual([
    'Buscar proyectos y tareas',
    'Resumir el trabajo visible',
    'Preparar una tarea',
  ]);

  const cincoReales = [
    { texto: '¿Qué tareas me necesitan?' },
    { texto: 'Resume «A»', proyecto: 'a' },
    { texto: 'Resume «B»', proyecto: 'b' },
    { texto: 'Resume «C»', proyecto: 'c' },
    { texto: 'Extra ignorada' },
  ];
  const resultado = chipsPortada(cincoReales, true);
  expect(resultado).toHaveLength(6);
  expect(resultado.map(c => c.texto)).toEqual([
    '¿Qué tareas me necesitan?',
    'Resume «A»',
    'Resume «B»',
    'Resume «C»',
    'Buscar proyectos y tareas',
    'Resumir el trabajo visible',
  ]);
  expect(resultado[0]).toEqual({ tipo: 'sugerencia', texto: '¿Qué tareas me necesitan?', icono: 'onda', proyecto: undefined });
  expect(resultado[1]).toEqual({ tipo: 'sugerencia', texto: 'Resume «A»', icono: 'maletin', proyecto: 'a' });
  expect(NOTA_PRIVACIDAD).toContain('nombres y estados de los proyectos y tareas visibles');
});
