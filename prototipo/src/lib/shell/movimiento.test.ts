import { test, expect } from 'bun:test';
import { cubrirSalida, despuesDePintar } from './movimiento';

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

test('la cobertura nativa sigue la visibilidad del menú de inmediato y se limpia al desmontar', () => {
  const atributos = new Set<string>();
  const nodo = { toggleAttribute: (nombre: string, presente: boolean) => presente ? atributos.add(nombre) : atributos.delete(nombre) } as unknown as HTMLElement;
  const accion = cubrirSalida(nodo, false);
  expect(atributos.has('data-superpuesta')).toBe(false);
  accion.update(true); expect(atributos.has('data-superpuesta')).toBe(true);
  accion.update(false); expect(atributos.has('data-superpuesta')).toBe(false);
  accion.update(true); accion.destroy(); expect(atributos.has('data-superpuesta')).toBe(false);
});

test('cerrar un panel llama a su cierre y devuelve el foco en el mismo gesto', async () => {
  const fuente = await Bun.file(new URL('./VentanaEscritorio.svelte', import.meta.url)).text();
  const cuerpo = fuente.match(/function cerrar\(\) \{([\s\S]*?)\n  \}/)![1];
  const pasos: string[] = [];
  new Function('alCerrar', 'devolverFoco', cuerpo)(() => pasos.push('cerrado'), () => pasos.push('foco'));
  expect(pasos).toEqual(['cerrado', 'foco']);
  expect(fuente).toContain('class:minimizada');
  expect(fuente).toContain('.minimizada { display:none; }');
});
