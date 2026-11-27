import { afterEach, expect, test } from 'bun:test';
import { iniciarNavegacionMovil } from './navegacion';

const ventanaOriginal = Object.getOwnPropertyDescriptor(globalThis, 'window');
const historialOriginal = Object.getOwnPropertyDescriptor(globalThis, 'history');

afterEach(() => {
  if (ventanaOriginal) Object.defineProperty(globalThis, 'window', ventanaOriginal);
  else Reflect.deleteProperty(globalThis, 'window');
  if (historialOriginal) Object.defineProperty(globalThis, 'history', historialOriginal);
  else Reflect.deleteProperty(globalThis, 'history');
});

test('Atrás vuelve del detalle y conserva una entrada en Inicio', () => {
  const escuchas = new Map<string, (evento: { state: unknown }) => void>();
  const entradas: unknown[] = [null];
  let indice = 0;
  const historial = {
    replaceState(estado: unknown) { entradas[indice] = estado; },
    pushState(estado: unknown) { entradas.splice(++indice); entradas.push(estado); },
    back() { indice--; escuchas.get('popstate')?.({ state: entradas[indice] }); },
  };
  Object.defineProperty(globalThis, 'window', { configurable: true, writable: true, value: {
    addEventListener(tipo: string, fn: (evento: { state: unknown }) => void) { escuchas.set(tipo, fn); },
    removeEventListener(tipo: string) { escuchas.delete(tipo); },
  } });
  Object.defineProperty(globalThis, 'history', { configurable: true, writable: true, value: historial });

  const vistas: string[] = [];
  const nav = iniciarNavegacionMovil('fde', 'inicio', (ruta) => vistas.push(ruta));
  nav.ir('trabajos');
  nav.ir('trabajos/uno');
  nav.volver();
  expect(vistas.at(-1)).toBe('trabajos');
  nav.volver();
  expect(vistas.at(-1)).toBe('inicio');
  expect(indice).toBeGreaterThan(0);
  nav.volver();
  expect(vistas.at(-1)).toBe('inicio');
  expect(indice).toBeGreaterThan(0);
  nav.destruir();
});
