import { expect, test } from 'bun:test';
import { prepararRunasSvelteEnBun } from '$lib/test/runesBun';
import { servicioObjetivos } from '$lib/servicios/objetivos';

prepararRunasSvelteEnBun();

const { cargarTareas, leerDatosTablero, observarTablero, sondearTareas, tareasUI } = await import('./tareas.svelte');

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

test('el tablero usa la misma lectura versionada y deja de pedirse cuando se cierra', async () => {
  const original = servicioObjetivos.listarSiCambio;
  const ventana = globalThis.window;
  const lectura = { objetivo_id: 'o', fase_id: 'f', mision: null, avance: null, revisando: false, notas: [] };
  const solicitudes: (string[] | undefined)[] = [];
  (globalThis as any).window = { __TAURI_INTERNALS__: {} };
  servicioObjetivos.listarSiCambio = async (_version, tablero) => {
    solicitudes.push(tablero);
    return { version: 'igual', objetivos: null, tablero: tablero ? [structuredClone(lectura)] : undefined };
  };
  const cerrar = observarTablero('proyecto-de-prueba');
  try {
    await sondearTareas();
    expect(solicitudes).toEqual([[]]);
    expect(leerDatosTablero()).toEqual([lectura]);
    lectura.revisando = true;
    await sondearTareas();
    expect(solicitudes).toEqual([[], []]);
    expect(leerDatosTablero()[0].revisando).toBe(true);
    cerrar();
    await sondearTareas();
    expect(solicitudes).toEqual([[], [], undefined]);
    expect(leerDatosTablero()).toEqual([]);
  } finally {
    cerrar();
    servicioObjetivos.listarSiCambio = original;
    (globalThis as any).window = ventana;
  }
});

test('un proyecto sin chat en esta instalación muestra las fases guardadas de su carpeta', async () => {
  const { proyectos } = await import('./proyectos.svelte');
  const { chats } = await import('./chats.svelte');
  const { idsObjetivosProyecto, tareasVisibles } = await import('./tareas.svelte');
  const antes = [proyectos.lista, tareasUI.objetivos, chats.porProyecto, chats.contextos] as const;
  const objetivo = { id: 'obj-libros', titulo: 'Libros', estado: 'pausado', revision_plan: 1, avisos: [], tareas: [{
    id: 'fase-1', estado: 'verificada', intentos: 1, motivo: '', agentes: ['codex'],
    variantes: [{ agente: 'codex', manifiesto: { project: { repo: '/apps/libros' } } }],
  }] };
  try {
    proyectos.lista = [{ id: 'libros', nombre: 'Libros', repo: '/apps/libros' }] as unknown as typeof proyectos.lista;
    tareasUI.objetivos = [objetivo] as unknown as typeof tareasUI.objetivos;
    chats.porProyecto = {};
    chats.contextos = {};
    expect(idsObjetivosProyecto('libros')).toEqual(['obj-libros']);
    expect(tareasVisibles().map(t => [t.proyecto.id, t.id])).toEqual([['libros', 'obj-libros']]);
    chats.contextos = { libros: { importacion: { id: 'obj-libros', estado: 'listo' } } } as unknown as typeof chats.contextos;
    expect(tareasVisibles()).toEqual([]);
  } finally {
    [proyectos.lista, tareasUI.objetivos, chats.porProyecto, chats.contextos] = antes;
  }
});
