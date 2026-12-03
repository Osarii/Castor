import { expect, test } from 'bun:test';
import { alternarBarra, CLAVE_ATENCION, leerBarraAbierta, textoVentanas } from './barraModelo';
import { cargarBarra, guardarBarra } from './barraServicio';

test('el contador de ventanas usa singular solo para una', () => {
  expect(textoVentanas(0)).toBe('0 ventanas');
  expect(textoVentanas(1)).toBe('1 ventana');
  expect(textoVentanas(2)).toBe('2 ventanas');
});

test('la barra empieza plegada y respeta la apertura guardada', () => {
  for (const valor of [null, '', 'cerrada', '{}', 'false']) expect(leerBarraAbierta(valor)).toBe(false);
  expect(leerBarraAbierta('abierta')).toBe(true);
  expect(alternarBarra(true)).toBe(false);
  expect(alternarBarra(alternarBarra(false))).toBe(false);
});

test('la preferencia sobrevive una recarga y funciona sin almacenamiento', () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  const valores = new Map<string, string>();
  try {
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, value: {
      getItem: (clave: string) => valores.get(clave) ?? null,
      setItem: (clave: string, dato: string) => { valores.set(clave, dato); },
    } });
    expect(cargarBarra()).toBe(false);
    expect(cargarBarra(CLAVE_ATENCION)).toBe(false);
    guardarBarra(true); expect(cargarBarra()).toBe(true);
    expect(cargarBarra(CLAVE_ATENCION)).toBe(false);
    guardarBarra(true, CLAVE_ATENCION);
    expect(cargarBarra(CLAVE_ATENCION)).toBe(true);
    guardarBarra(false); expect(cargarBarra()).toBe(false);
    expect(cargarBarra(CLAVE_ATENCION)).toBe(true);
    guardarBarra(false, CLAVE_ATENCION);
    expect(cargarBarra(CLAVE_ATENCION)).toBe(false);
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, get() { throw new Error('Bloqueado'); } });
    expect(cargarBarra()).toBe(false);
    expect(() => guardarBarra(false)).not.toThrow();
    expect(cargarBarra(CLAVE_ATENCION)).toBe(false);
    expect(() => guardarBarra(false, CLAVE_ATENCION)).not.toThrow();
  } finally {
    if (descriptor) Object.defineProperty(globalThis, 'localStorage', descriptor);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});
