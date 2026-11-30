import { expect, test } from 'bun:test';
import { alternarBarra, leerBarraAbierta } from './barraModelo';
import { cargarBarra, guardarBarra } from './barraServicio';

test('la barra empieza abierta y solo acepta el cierre explícito guardado', () => {
  for (const valor of [null, '', 'abierta', '{}', 'false']) expect(leerBarraAbierta(valor)).toBe(true);
  expect(leerBarraAbierta('cerrada')).toBe(false);
  expect(alternarBarra(true)).toBe(false);
  expect(alternarBarra(alternarBarra(false))).toBe(false);
});

test('la preferencia sobrevive una recarga y funciona sin almacenamiento', () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  let valor: string | null = null;
  try {
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, value: {
      getItem: () => valor, setItem: (_clave: string, dato: string) => { valor = dato; },
    } });
    guardarBarra(false); expect(cargarBarra()).toBe(false);
    guardarBarra(true); expect(cargarBarra()).toBe(true);
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, get() { throw new Error('Bloqueado'); } });
    expect(cargarBarra()).toBe(true);
    expect(() => guardarBarra(false)).not.toThrow();
  } finally {
    if (descriptor) Object.defineProperty(globalThis, 'localStorage', descriptor);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});
