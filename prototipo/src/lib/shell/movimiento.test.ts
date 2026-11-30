import { test, expect } from 'bun:test';
import { despuesDePintar } from './movimiento';

test('el contenido espera una pintura y se puede cancelar antes de cada cuadro', () => {
  const raf = globalThis.requestAnimationFrame, cancelar = globalThis.cancelAnimationFrame;
  const pendientes = new Map<number, FrameRequestCallback>();
  let id = 0, montadas = 0;
  globalThis.requestAnimationFrame = fn => { pendientes.set(++id, fn); return id; };
  globalThis.cancelAnimationFrame = id => { pendientes.delete(id); };
  const pintar = () => { const lote = [...pendientes.values()]; pendientes.clear(); lote.forEach(fn => fn(0)); };
  try {
    despuesDePintar(() => montadas++);
    expect(montadas).toBe(0); pintar(); expect(montadas).toBe(0); pintar(); expect(montadas).toBe(1);
    const antes = despuesDePintar(() => montadas++); antes(); pintar(); pintar(); expect(montadas).toBe(1);
    const despues = despuesDePintar(() => montadas++); pintar(); despues(); pintar(); expect(montadas).toBe(1);
  } finally { globalThis.requestAnimationFrame = raf; globalThis.cancelAnimationFrame = cancelar; }
});

test('terminar o cancelar la salida cierra una vez y no oculta una ventana restaurada', async () => {
  const fuente = await Bun.file(new URL('./VentanaEscritorio.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function finalizarSalida\(\) \{([\s\S]*?)\n  \}/)![1];
  const ejecutar = new Function('minimizada', 'estado', 'alCerrar', 'devolverFoco', 'terminarSalida', `
    let cerrando = estado, oculta = false; const id = 'notas';
    function finalizarSalida() {${cuerpo}}
    finalizarSalida(); finalizarSalida(); return { cerrando, oculta };
  `);
  let cierres = 0, foco = 0;
  const liberadas: string[] = [];
  expect(ejecutar(false, true, () => cierres++, () => foco++, (id: string) => liberadas.push(id)))
    .toEqual({ cerrando:false, oculta:false });
  expect([cierres, foco]).toEqual([1, 1]);
  expect(ejecutar(true, false, () => {}, () => {}, (id: string) => liberadas.push(id)).oculta).toBe(true);
  expect(liberadas).toEqual(['notas', 'notas']);
  expect(ejecutar(false, false, () => {}, () => {}, () => {}).oculta).toBe(false);
});
