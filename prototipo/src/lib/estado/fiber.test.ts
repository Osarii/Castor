import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { iniciarSeguimiento, detenerSeguimiento, fiber } = await import('./fiber.svelte');

test('Fiber reintenta con espera creciente y cancela al dejar de seguir', async () => {
  const ventana = globalThis.window;
  const timeout = globalThis.setTimeout, cancel = globalThis.clearTimeout;
  const timers = new Map<number, { callback: () => void; delay: number }>();
  let id = 0;
  let fallar = true;
  (globalThis as any).window = { __TAURI_INTERNALS__: { invoke: async () => {
    if (fallar) throw new Error('transitorio');
    return { run_id: 'r', project_id: 'p', status: 'RUNNING', progreso: null };
  } } };
  globalThis.setTimeout = ((callback: () => void, delay: number) => {
    timers.set(++id, { callback, delay }); return id;
  }) as unknown as typeof setTimeout;
  globalThis.clearTimeout = ((timer: number) => { timers.delete(timer); }) as typeof clearTimeout;
  const resolver = async () => { for (let i = 0; i < 8; i++) await Promise.resolve(); };
  const siguiente = () => {
    const [key, timer] = [...timers][0]; timers.delete(key); return timer;
  };
  try {
    iniciarSeguimiento();
    await resolver();
    const primero = siguiente();
    expect(primero.delay).toBe(1500);
    primero.callback(); await resolver();
    const segundo = siguiente();
    expect(segundo.delay).toBe(3000);
    fallar = false;
    segundo.callback(); await resolver();
    expect(fiber.activa?.run_id).toBe('r');
    expect(fiber.error).toBeNull();
    expect([...timers.values()][0].delay).toBe(1500);
    detenerSeguimiento();
    expect(timers.size).toBe(0);
  } finally {
    detenerSeguimiento();
    globalThis.setTimeout = timeout; globalThis.clearTimeout = cancel;
    (globalThis as any).window = ventana;
    fiber.activa = null; fiber.error = null;
  }
});
