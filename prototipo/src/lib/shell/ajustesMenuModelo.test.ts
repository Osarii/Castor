import { expect, test } from 'bun:test';
import { atajoDeTecla, pantallaActiva, pantallasAjustes, seccionDePantalla, teclasDeAtajo } from './ajustesMenuModelo';
import { pestanaDeAjustes, pestanasAjustes } from './navegacionModelo';

const tecla = (code: string, extra = {}) => ({ code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...extra });

test('cada opción abre una pantalla existente y no repite ids', () => {
  for (const { id } of pestanasAjustes) {
    const pantallas = pantallasAjustes[id];
    if (!pantallas) { expect(pantallaActiva(id, id, {})).toBeUndefined(); continue; }
    expect(new Set(pantallas.map(p => p.id)).size).toBe(pantallas.length);
    expect(pantallaActiva(id, id, {})).toBe(pantallas[0].id);
    expect(pantallaActiva(id, id, { [id]: 'no-existe' })).toBe(pantallas[0].id);
    for (const p of pantallas) expect(pestanaDeAjustes(seccionDePantalla(id, p.id))).toBe(id);
  }
});

test('recuerda la pantalla elegida y Cuotas obedece a la navegación', () => {
  expect(pantallaActiva('ajustes', 'ajustes', { ajustes: 'voz' })).toBe('voz');
  expect(pantallaActiva('cuotas', 'cupos', { cuotas: 'cuotas' })).toBe('cupos');
  expect(seccionDePantalla('cuotas', 'cupos')).toBe('cupos');
  expect(seccionDePantalla('ajustes', 'voz')).toBe('ajustes');
});

test('el atajo pide un modificador y una tecla', () => {
  expect(atajoDeTecla(tecla('Space', { ctrlKey: true, altKey: true }))).toBe('Ctrl+Alt+Space');
  expect(atajoDeTecla(tecla('KeyK', { metaKey: true, shiftKey: true }))).toBe('Shift+Super+K');
  expect(atajoDeTecla(tecla('KeyK', { shiftKey: true }))).toBeUndefined();
  expect(atajoDeTecla(tecla('KeyK'))).toBeUndefined();
  expect(atajoDeTecla(tecla('ControlLeft', { ctrlKey: true }))).toBeUndefined();
  expect(teclasDeAtajo('Ctrl+Alt+Space')).toEqual(['Ctrl', 'Alt', 'Espacio']);
  expect(teclasDeAtajo('')).toEqual([]);
});
