import { expect, test } from 'bun:test';
import type { Element } from './service';
import { armarEdicion, avisoIguales, errorAgente, nombreElemento, paraGuardar, pedidoAlAgente, quedoAplicada, type Muestra } from './edicionModelo';

const boton = { node: 1, tag: 'button', selector: '#seguir', text: 'Seguir', computed: { color: 'rgb(0, 0, 0)', padding: '8px' }, details: { own_text: 'Seguir' } } as unknown as Element;
const muestra: Muestra = { texto: 'Seguir', estilos: { color: { regla: '.b.svelte-1', iguales: 4, calculado: 'rgb(255, 0, 0)' } } };

test('una edición lleva solo lo que cambió', () => {
  expect(armarEdicion(boton, 'Seguir ', { padding: '8px' })).toBeNull();
  expect(armarEdicion(boton, 'Continuar', { color: '#ff0000' })).toEqual({ selector: '#seguir', texto: 'Continuar', estilos: { color: '#ff0000' } });
  expect(armarEdicion({ ...boton, details: { own_text: null } }, 'Otro', {})).toBeNull();
});
test('cada estilo se guarda en su regla y avisa si es compartido', () => {
  const edicion = armarEdicion(boton, '', { color: '#ff0000' })!;
  expect(paraGuardar(edicion, muestra)).toEqual({ estilos: { color: { valor: '#ff0000', regla: '.b.svelte-1' } } });
  expect(avisoIguales(muestra)).toBe('También cambian otros 3 iguales en esta página.');
  expect(avisoIguales(null)).toBe('');
});
test('comprueba en la página que el cambio quedó', () => {
  const edicion = armarEdicion(boton, 'Continuar', { color: '#ff0000' })!;
  expect(quedoAplicada(boton, edicion, muestra)).toBe(false);
  expect(quedoAplicada({ ...boton, computed: { color: 'rgb(255, 0, 0)' }, details: { own_text: 'Continuar' } }, edicion, muestra)).toBe(true);
});
test('habla claro', () => {
  expect(nombreElemento({ tag: 'h2' })).toBe('Título');
  expect(nombreElemento({ tag: 'div' })).toBe('Bloque');
  expect(pedidoAlAgente({ selector: 'a', texto: 'Hola', estilos: { color: 'red' } })).toBe('Cambiá el texto a «Hola».\nPoné color en red.');
  expect(errorAgente('RUN_ALREADY_ACTIVE')).toContain('trabajando en una fase');
});
