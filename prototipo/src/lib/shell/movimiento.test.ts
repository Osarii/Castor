import { test, expect } from 'bun:test';
import { despuesDePintar, cuadrosVentana, cuadrosRestaurar } from './movimiento';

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

test('la ventana maximizada vuela desde su centro al botón, sin recorte', () => {
  const cuadros = cuadrosVentana(
    { left:120, top:80, width:800, height:600 } as DOMRect,
    { left:450, top:710, width:40, height:36 } as DOMRect,
    { left:300, right:700 } as DOMRect,
  );
  expect(cuadros[0].transform).toBe('translate3d(0, 0, 0) scale(1)');
  expect(cuadros[1].transform).toBe('translate3d(-50px, 348px, 0) scale(0.05)');
  expect(cuadros.every(cuadro => cuadro.opacity == null && cuadro.clipPath == null)).toBe(true);
});

test('si el botón quedó oculto por scroll, el vuelo acaba en el borde visible de la barra', () => {
  const cuadros = cuadrosVentana(
    { left:200, top:100, width:400, height:300 } as DOMRect,
    { left:900, top:600, width:40, height:36 } as DOMRect,
    { left:300, right:700 } as DOMRect,
  );
  expect(cuadros[1].transform).toBe('translate3d(300px, 368px, 0) scale(0.1)');
});

test('minimizar y restaurar vuelan hacia el botón de la barra inferior', () => {
  const ventana = { left:120, top:180, width:800, height:600 } as DOMRect;
  const boton = { left:450, top:820, width:40, height:36 } as DOMRect;
  const salida = cuadrosVentana(ventana, boton, { left:300, right:700 } as DOMRect);
  const entrada = cuadrosRestaurar(ventana, boton);
  expect(salida[1].transform).toBe('translate3d(-50px, 358px, 0) scale(0.05)');
  expect(entrada[0].transform).toBe('translate3d(-22.5px, 161.1px, 0) scale(.6)');
});
