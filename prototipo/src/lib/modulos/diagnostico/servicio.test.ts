import { expect, test } from 'bun:test';
import { resumirCuadros } from './modelo';
import { medirAccion, recorrerAcordeones } from './servicio';

test('fps usa tiempo total, conserva el primer cuadro lento y el umbral es estricto', () => {
  expect(resumirCuadros([250, 25, 25])).toEqual({ fps: 10, peor: 250, lentos: 1, cuadros: 3 });
  expect(resumirCuadros([])).toEqual({ fps: 0, peor: 0, lentos: 0, cuadros: 0 });
});

test('muestreo, tres rondas, restauración al cancelar y limpieza de recursos', async () => {
  let id = 0, ahora = 100, enfocado = false, diferir = false;
  const pendientes = new Map<number, FrameRequestCallback>();
  class Boton {
    isConnected = true;
    constructor(public abierta: boolean) {}
    getAttribute() { return String(this.abierta); }
    click() {
      const cambiar = () => this.abierta = !this.abierta;
      if (diferir) queueMicrotask(cambiar); else cambiar();
    }
    focus() { enfocado = true; }
  }
  const botones = [new Boton(false), new Boton(true)];
  const eventos = new Map<string, () => void>();
  const doc = {
    hidden: false, activeElement: new Boton(true),
    querySelector: (s: string) => botones[s.includes('inferior') ? 0 : 1],
    addEventListener: (s: string, fn: () => void) => eventos.set(s, fn),
    removeEventListener: (s: string) => eventos.delete(s),
  };
  const valores: Record<string, unknown> = {
    document: doc, HTMLElement: Boton,
    getComputedStyle: () => ({ getPropertyValue: () => '240ms' }),
    requestAnimationFrame: (fn: FrameRequestCallback) => { pendientes.set(++id, fn); return id; },
    cancelAnimationFrame: (n: number) => pendientes.delete(n),
  };
  const anteriores = Object.fromEntries(Object.keys(valores).map(k => [k, Object.getOwnPropertyDescriptor(globalThis, k)]));
  const avanzar = async (ms = 20) => {
    ahora += ms;
    const callbacks = [...pendientes.values()]; pendientes.clear();
    callbacks.forEach(fn => fn(ahora));
    await Promise.resolve();
  };
  try {
    for (const [k, value] of Object.entries(valores)) Object.defineProperty(globalThis, k, { configurable: true, value });
    let clics = 0;
    const muestra = medirAccion(() => clics++, 300, new AbortController().signal);
    await avanzar(); await avanzar(250); await avanzar(25); await avanzar(25);
    expect(await muestra).toEqual({ fps: 10, peor: 250, lentos: 1, cuadros: 3 });
    expect(clics).toBe(1);
    expect(pendientes.size).toBe(0);

    const filas: string[] = [];
    const corrida = recorrerAcordeones(new AbortController().signal, f => filas.push(f.accion));
    for (let n = 0; n < 250; n++) await avanzar();
    await corrida;
    expect(filas).toHaveLength(12);
    expect(filas[0]).toBe('R1 · Abrir ventanas');
    expect(filas[2]).toBe('R1 · Cerrar atención');
    expect(botones.map(b => b.abierta)).toEqual([false, true]);
    expect(enfocado).toBe(true);

    const controlador = new AbortController();
    const cancelada = recorrerAcordeones(controlador.signal, () => {});
    const rechazo = cancelada.catch(error => error);
    await avanzar();
    expect(botones[0].abierta).toBe(true);
    controlador.abort();
    expect((await rechazo).message).toContain('cancelado');
    expect(botones.map(b => b.abierta)).toEqual([false, true]);
    expect(pendientes.size).toBe(0);
    expect(eventos.size).toBe(0);

    // Cancelar antes de que Svelte publique aria-expanded también restaura la barra.
    diferir = true;
    const inmediato = new AbortController();
    const interrumpida = recorrerAcordeones(inmediato.signal, () => {}).catch(error => error);
    const callbacks = [...pendientes.values()]; pendientes.clear();
    callbacks.forEach(fn => fn(ahora));
    inmediato.abort();
    expect((await interrumpida).message).toContain('cancelado');
    expect(botones.map(b => b.abierta)).toEqual([false, true]);
    expect(pendientes.size).toBe(0);
    diferir = false;

    const oculta = recorrerAcordeones(new AbortController().signal, () => {});
    const rechazoOculta = oculta.catch(error => error);
    await avanzar();
    doc.hidden = true;
    eventos.get('visibilitychange')!();
    expect((await rechazoOculta).message).toContain('cancelado');
    expect(botones.map(b => b.abierta)).toEqual([false, true]);
    expect(pendientes.size).toBe(0);
  } finally {
    for (const k of Object.keys(valores)) {
      if (anteriores[k]) Object.defineProperty(globalThis, k, anteriores[k]!);
      else Reflect.deleteProperty(globalThis, k);
    }
  }
});
