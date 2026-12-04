import { expect, test } from 'bun:test';

test('delegar Atrás o Adelante conserva la vista y las pilas de origen', async () => {
  const { crearNavegacion, alNavegarTarea } = await import('./navegacion.svelte');
  const n = crearNavegacion();
  n.irTarea('proyecto', 'tarea');
  n.irSeccion('hoy');
  try {
    alNavegarTarea(() => true);
    n.retroceder();
    expect(n.nav.seccion).toBe('hoy');
    expect(n.historial).toEqual({ atras: true, adelante: false });
    alNavegarTarea(undefined);
    n.retroceder();
    expect(n.nav.tarea).toBe('tarea');
    n.retroceder();
    alNavegarTarea(() => true);
    n.avanzar();
    expect(n.nav.tarea).toBeNull();
    expect(n.historial).toEqual({ atras: false, adelante: true });
    alNavegarTarea(undefined);
    n.avanzar();
    expect(n.nav.tarea).toBe('tarea');
    n.avanzar();
    expect(n.nav.seccion).toBe('hoy');
  } finally { alNavegarTarea(undefined); }
});

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { nav, historial, irSeccion, irProyecto, irPestana, retroceder, avanzar } = await import('./navegacion.svelte');

test('la fase solicitada pertenece a su ventana y se cancela al navegar', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const a = crearNavegacion(), b = crearNavegacion();
  a.irTarea('fase-p', 'fase-t', 'fases');
  a.nav.fase = 'fase-2';
  expect(b.nav.fase).toBeNull();
  a.irPestana('diff');
  expect(a.nav.fase).toBeNull();
  a.nav.fase = 'fase-3';
  a.retroceder();
  expect(a.nav.fase).toBeNull();
  a.nav.fase = 'fase-4';
  a.irTarea('fase-p', 'otra-tarea');
  expect(a.nav.fase).toBeNull();
});

test('la carga inicial no abre un proyecto después de regresar a la vista principal', async () => {
  const { crearNavegacion, enEntradaInicial } = await import('./navegacion.svelte');
  const n = crearNavegacion();
  expect(enEntradaInicial(n)).toBe(true);
  n.irProyecto('roble');
  n.irSeccion('proyectos');
  const abrirAlCargar = () => { if (enEntradaInicial(n)) n.irProyecto('roble'); };
  abrirAlCargar();
  expect(n.nav.proyecto).toBeNull();
  n.retroceder();
  n.retroceder();
  expect(enEntradaInicial(n)).toBe(false);
});

test('Atrás y Adelante restauran la pestaña y el proyecto', () => {
  irSeccion('proyectos');
  irProyecto('proyecto-1', 'chat');
  irPestana('fases');
  retroceder();
  expect(nav.proyecto).toBe('proyecto-1');
  expect(nav.pestana).toBe('chat');
  expect(historial.adelante).toBe(true);
  avanzar();
  expect(nav.pestana).toBe('fases');
  retroceder();
  retroceder();
  expect(nav.proyecto).toBeNull();
  avanzar();
  expect(nav.proyecto).toBe('proyecto-1');
  irSeccion('hoy');
  expect(historial.adelante).toBe(false);
  avanzar();
  expect(nav.seccion).toBe('hoy');
});

test('Ajustes se abre sin proyecto ni tarea y permite volver a la tarea', async () => {
  const { irTarea } = await import('./navegacion.svelte');
  irTarea('proyecto-1', 'tarea-1', 'fases');
  irSeccion('ajustes');
  expect(nav.seccion).toBe('ajustes');
  expect(nav.proyecto).toBeNull();
  expect(nav.tarea).toBeNull();
  retroceder();
  expect(nav.tarea).toBe('tarea-1');
  expect(nav.pestana).toBe('fases');
});

test('dos ventanas mantienen proyecto, tarea, pestaña e historial independientes', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const a = crearNavegacion(), b = crearNavegacion();
  a.irTarea('aislado-a', 'tarea-a', 'fases');
  b.irTarea('aislado-b', 'tarea-b', 'chat');
  a.irPestana('diff');
  b.irPestana('diseno');
  a.retroceder();
  expect([a.nav.proyecto, a.nav.tarea, a.nav.pestana]).toEqual(['aislado-a','tarea-a','fases']);
  expect([b.nav.proyecto, b.nav.tarea, b.nav.pestana]).toEqual(['aislado-b','tarea-b','diseno']);
  expect(a.historial.adelante).toBe(true);
  expect(b.historial.adelante).toBe(false);
  b.retroceder();
  expect(b.nav.pestana).toBe('chat');
  a.avanzar();
  expect(a.nav.pestana).toBe('diff');
});

test('el shell sigue el foco sin reescribir el contexto de otra ventana', async () => {
  const { crearNavegacion, enfocarNavegacion, navegacionPrincipal, esNavegacionEnfocada } = await import('./navegacion.svelte');
  const a = crearNavegacion(), b = crearNavegacion();
  try {
    a.irTarea('foco-a', 'a'); b.irTarea('foco-b', 'b');
    enfocarNavegacion(a);
    irPestana('fases');
    expect(nav.proyecto).toBe('foco-a');
    enfocarNavegacion(b);
    expect(nav.proyecto).toBe('foco-b');
    expect(esNavegacionEnfocada(b.nav)).toBe(true);
    irPestana('diff');
    expect(a.nav.pestana).toBe('fases');
    expect(b.nav.pestana).toBe('diff');
    a.nav.arbolVisible = false;
    expect(b.nav.arbolVisible).toBe(false);
    b.nav.arbolVisible = true;
  } finally { enfocarNavegacion(navegacionPrincipal); }
});
