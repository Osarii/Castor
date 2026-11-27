import { expect, test } from 'bun:test';
import { compartirCompletados } from './eventosAgente';
if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (v: unknown) => v;
const { reservasDiseno, reservarDiseno, liberarDiseno } = await import('./reservas.svelte');

test('otra ventana no roba ni libera la sesión de diseño del mismo proyecto', () => {
  reservarDiseno('p','a'); reservarDiseno('p','b'); reservarDiseno('q','b');
  expect(reservasDiseno.p).toBe('a'); expect(reservasDiseno.q).toBe('b');
  liberarDiseno('p','b'); expect(reservasDiseno.p).toBe('a');
  liberarDiseno('p','a'); reservarDiseno('p','b'); expect(reservasDiseno.p).toBe('b');
  liberarDiseno('p','b'); liberarDiseno('q','b');
});

test('las ventanas comparten una escucha y la última libera incluso una apertura pendiente', async () => {
  let aperturas = 0, cierres = 0;
  let emitir!: (p:string) => void, completar!: (fn:() => void) => void;
  const suscribir = compartirCompletados(fn => { aperturas++; emitir = fn; return new Promise(resolve => completar=resolve); });
  const a:string[] = [], b:string[] = [];
  const salirA = suscribir(p => a.push(p)), salirB = suscribir(p => b.push(p));
  expect(aperturas).toBe(1);
  emitir('p'); expect(a).toEqual(['p']); expect(b).toEqual(['p']);
  salirA(); emitir('q'); expect(a).toEqual(['p']); expect(b).toEqual(['p','q']);
  salirB(); completar(() => cierres++); await Promise.resolve(); await Promise.resolve();
  expect(cierres).toBe(1);
  const salirC = suscribir(() => {}); expect(aperturas).toBe(2);
  completar(() => cierres++); salirC(); await Promise.resolve(); await Promise.resolve();
  expect(cierres).toBe(2);
});
