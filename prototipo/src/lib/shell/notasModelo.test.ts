import { expect, test } from 'bun:test';
import { leerNotas, guardarNotas } from './notasModelo';

test('las notas persisten en el dispositivo y avisan si no se pueden guardar', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  let valor = '';
  Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:() => valor, setItem:(_k:string, texto:string) => { valor = texto; } } });
  try {
    expect(guardarNotas('Revisar fase 2')).toBe(true);
    expect(leerNotas()).toBe('Revisar fase 2');
    Object.defineProperty(globalThis, 'localStorage', { configurable:true, value:{ getItem:() => { throw Error(); }, setItem:() => { throw Error(); } } });
    expect(leerNotas()).toBe('');
    expect(guardarNotas('Sin guardar')).toBe(false);
  } finally {
    if (previo) Object.defineProperty(globalThis, 'localStorage', previo);
    else Reflect.deleteProperty(globalThis, 'localStorage');
  }
});
