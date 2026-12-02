import { expect, test } from 'bun:test';
import { servicioObjetivos } from '$lib/servicios/objetivos';

if (typeof (globalThis as any).$state === 'undefined') {
  const state = ((value: unknown) => value) as any;
  state.snapshot = (value: unknown) => value;
  (globalThis as any).$state = state;
}

const { cargarTareas, tareasUI } = await import('./tareas.svelte');

test('cargarTareas comparte la petición activa y permite reintentar tras un fallo', async () => {
  const original = servicioObjetivos.listar;
  const ventana = globalThis.window;
  (globalThis as any).window = { __TAURI_INTERNALS__: {} };
  let resolver!: (value: Awaited<ReturnType<typeof original>>) => void;
  let llamadas = 0;
  servicioObjetivos.listar = async () => {
    llamadas++;
    return new Promise((resolve) => { resolver = resolve; });
  };
  try {
    const primera = cargarTareas();
    const segunda = cargarTareas();
    expect(segunda).toBe(primera);
    expect(llamadas).toBe(1);
    resolver([]);
    await primera;
    expect(tareasUI.cargando).toBe(false);

    const sondeo = cargarTareas();
    const accion = cargarTareas(true);
    resolver([]);
    await sondeo;
    await Promise.resolve();
    expect(llamadas).toBe(3);
    resolver([]);
    await accion;

    servicioObjetivos.listar = async () => { llamadas++; throw new Error('sin conexión'); };
    await cargarTareas();
    expect(tareasUI.error).toBe('sin conexión');
    servicioObjetivos.listar = async () => { llamadas++; return []; };
    await cargarTareas();
    expect(llamadas).toBe(5);
    expect(tareasUI.error).toBe('');
  } finally {
    servicioObjetivos.listar = original;
    (globalThis as any).window = ventana;
  }
});

test('cargarTareas evita reemplazar tareasUI.objetivos cuando la respuesta no cambia', async () => {
  const original = servicioObjetivos.listar;
  const ventana = globalThis.window;
  const objetivosPrevios = tareasUI.objetivos;
  const cargadoPrevio = tareasUI.cargado;
  (globalThis as any).window = { __TAURI_INTERNALS__: {} };
  const muestra = [{
    id: 'obj-1', titulo: 'Objetivo estable', estado: 'en_curso', revision_plan: 1, avisos: [],
    tareas: [{ id: 't1', estado: 'en_curso', intentos: 1, motivo: '', agentes: ['codex'], criterio: '', revision_manual: false }],
  }] as unknown as Awaited<ReturnType<typeof original>>;
  try {
    tareasUI.cargado = false;
    servicioObjetivos.listar = async () => structuredClone(muestra);
    await cargarTareas();
    const refInicial = tareasUI.objetivos;
    expect(refInicial).toHaveLength(1);

    await cargarTareas();
    expect(tareasUI.objetivos).toBe(refInicial);

    servicioObjetivos.listar = async () => structuredClone([{ ...muestra[0], revision_plan: 2 }]);
    await cargarTareas();
    expect(tareasUI.objetivos).not.toBe(refInicial);
    expect(tareasUI.objetivos[0].revision_plan).toBe(2);
  } finally {
    servicioObjetivos.listar = original;
    (globalThis as any).window = ventana;
    tareasUI.objetivos = objetivosPrevios;
    tareasUI.cargado = cargadoPrevio;
  }
});
