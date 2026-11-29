import { expect, test } from 'bun:test';
import { elegirProveedor, estadoAsistente, proveedoresValidos, resumirContexto, validarRespuesta } from './modelo';
const c = { proyectos: ['Uno'], tareas: [{ nombre: 'Prueba', estado: 'pausa' }], ventanas: ['principal'] };
test('acepta solo acciones cerradas y destinos de la captura', () => {
  for (const a of [{ tipo: 'shell', comando: 'rm' }, { tipo: 'organizar', ruta: '/tmp' }, { tipo: 'vista', vista: 'terminal' }, { tipo: 'proyecto', proyecto: 1 }, { tipo: 'tarea', tarea: -1 }, { tipo: 'cerrar', ventana: 0.2 }, { tipo: 'tema', tema: 'system' }, { tipo: 'buscar', texto: '' }, { tipo: 'borrador', proyecto: 0, titulo: 'x', criterio: 'x', iniciar: true }]) {
    expect(() => validarRespuesta({ texto: 'x', acciones: [a] }, c)).toThrow();
  }
  expect(validarRespuesta({ texto: 'x', acciones: [{ tipo: 'proyecto', proyecto: 0 }, { tipo: 'tema', tema: 'claro' }] }, c).acciones).toHaveLength(2);
});
test('rechaza exceso, propiedades heredadas y texto de control', () => {
  for (const v of [null, [], { texto: 'x', acciones: [], ejecutar: true }, { texto: '\u0000', acciones: [] }, { texto: 'x', acciones: Array(9).fill({ tipo: 'organizar' }) }, { texto: 'é'.repeat(3001), acciones: [] }, { texto: 'x', acciones: [{ tipo: 'constructor' }] }]) expect(() => validarRespuesta(v, c)).toThrow();
});
test('recuerda solamente una elección disponible y no ofrece proveedores inventados', () => {
  expect(elegirProveedor(['codex', 'claude'], 'claude')).toBe('claude');
  expect(elegirProveedor(['codex'], 'claude')).toBe('codex');
  expect(elegirProveedor([], 'codex')).toBe('');
  expect(proveedoresValidos(['codex', 'agy', 'shell', 'claude', 'codex'])).toEqual(['codex', 'claude']);
});
test('estados de mascota y cancelación vuelven a reposo', () => {
  expect(estadoAsistente(false, false)).toBe('reposo');
  expect(estadoAsistente(true, false)).toBe('pensando');
  expect(estadoAsistente(false, true)).toBe('respondiendo');
  expect(estadoAsistente(false, false, true)).toBe('escuchando');
  expect(estadoAsistente(false, false)).toBe('reposo');
});
test('el resumen usa los estados reales de la captura', () => {
  expect(resumirContexto(c)).toContain('1 proyectos, 1 tareas y 1 ventanas');
  expect(resumirContexto(c)).toContain('pausa: 1');
  expect(resumirContexto({ proyectos: [], tareas: [], ventanas: [] })).not.toContain('Tareas por estado');
});
