import { expect, test } from 'bun:test';

// Ejecuta el efecto real con un reloj controlado, sin DOM ni WebKit.
const fuente = await Bun.file(new URL('./TrazaAgente.svelte', import.meta.url)).text();
const efecto = fuente.split('$effect(() => {')[1].split('\n  });')[0];
const crear = new Function('visible', 'enVivo', 'reproduciendo', 'requestAnimationFrame', 'cancelAnimationFrame', 'performance',
  new Bun.Transpiler({ loader: 'ts' }).transformSync(`
    let reducido = false, tiempo = 0, ahora = 0, duracion = 1000, PASO_MS = 0;
    const detener = (() => { ${efecto} })();
    return { detener, tiempo: () => tiempo };
  `));

test('la traza oculta no solicita cuadros; la visible avanza y libera su cuadro al pausarse', () => {
  let id = 0;
  const pendientes = new Map<number, FrameRequestCallback>();
  const abrir = (visible: boolean, enVivo = true, reproduciendo = false) => crear(visible, enVivo, reproduciendo,
    (f: FrameRequestCallback) => { pendientes.set(++id, f); return id; },
    (id: number) => pendientes.delete(id), { now: () => 0 });
  abrir(false); expect(pendientes.size).toBe(0);
  abrir(true, false); expect(pendientes.size).toBe(0);
  const activa = abrir(true);
  expect(pendientes.size).toBe(1);
  const [cuadro, avanzar] = [...pendientes.entries()][0];
  pendientes.delete(cuadro); avanzar(16);
  expect(activa.tiempo()).toBe(1016);
  expect(pendientes.size).toBe(1);
  activa.detener(); expect(pendientes.size).toBe(0);
});

test('la reproducción termina sin dejar un cuadro pendiente', () => {
  let avanzar!: FrameRequestCallback;
  const activa = crear(true, false, true, (f: FrameRequestCallback) => { avanzar = f; return 1; }, () => {}, { now: () => 0 });
  avanzar(2000);
  expect(activa.tiempo()).toBe(1000);
});
