import { expect, test } from 'bun:test';
import { tareaFases } from './fasesProyectoModelo.test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { crearNavegacion, nav, historial, irSeccion, irProyecto, irPestana, retroceder, avanzar } = await import('./navegacion.svelte');

test('abrir Fases del proyecto resuelve la tarea en la misma navegación', () => {
  const tareas = [tareaFases('unica')];
  const n = crearNavegacion('hoy', () => tareas);
  n.irProyecto('p', 'fases');
  expect(n.nav.tarea).toBe('unica');
  n.irProyecto('p');
  n.irPestana('fases');
  expect(n.nav.tarea).toBe('unica');
});

test('Fases recuerda la elección por proyecto durante la sesión sin compartirla entre navegaciones', () => {
  const tareas = [tareaFases('reposo'), tareaFases('curso', 'trabajando'), tareaFases('otra', 'dormida', '', 'otro')];
  const n = crearNavegacion('hoy', () => tareas);
  n.irProyecto('p', 'fases');
  expect(n.nav.tarea).toBe('curso');
  n.irTarea('p', 'reposo', 'fases');
  n.irProyecto('otro', 'fases');
  expect(n.nav.tarea).toBe('otra');
  n.irProyecto('p');
  n.irPestana('fases');
  expect(n.nav.tarea).toBe('reposo');
  const otra = crearNavegacion('hoy', () => tareas);
  otra.irProyecto('p', 'fases');
  expect(otra.nav.tarea).toBe('curso');
});

test('un enlace explícito de Portada conserva tarea y fase por encima de la elección recordada', () => {
  const n = crearNavegacion('hoy', () => [tareaFases('reposo'), tareaFases('curso', 'trabajando')]);
  n.irTarea('p', 'reposo', 'fases');
  n.irProyecto('p');
  n.irTarea('p', 'curso', 'fases');
  n.nav.fase = 'fase-exacta';
  n.resolverFases();
  expect(n.nav.tarea).toBe('curso');
  expect(n.nav.fase).toBe('fase-exacta');
});

test('los datos tardíos resuelven Fases sin añadir pasos al historial', () => {
  let tareas: ReturnType<typeof tareaFases>[] = [];
  const n = crearNavegacion('hoy', () => tareas);
  n.irProyecto('p', 'fases');
  expect(n.nav.tarea).toBeNull();
  tareas = [tareaFases('cargada')];
  n.resolverFases();
  expect(n.nav.tarea).toBe('cargada');
  n.retroceder();
  expect(n.nav.seccion).toBe('hoy');
  expect(n.nav.proyecto).toBeNull();
});

test('la actividad observada desempata tareas sin una marca general de modificación', () => {
  const tareas = [tareaFases('antigua'), tareaFases('nueva', 'dormida', '2026-12-05')];
  const n = crearNavegacion('hoy', () => tareas);
  n.resolverFases();
  tareas[0].objetivo.revision_plan++;
  n.resolverFases();
  n.irProyecto('p', 'fases');
  expect(n.nav.tarea).toBe('antigua');
});

test('la fase solicitada se cancela al cambiar de tarea o de pestaña', async () => {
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


test('las secciones comparten historial y cierran el menú angosto al navegar', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const n = crearNavegacion('hoy');
  n.alternarMenuMovil();
  n.irSeccion('reuniones');
  expect(n.nav.menuMovil).toBe(false);
  n.irSeccion('reuniones');
  n.irSeccion('terminal');
  n.retroceder();
  expect(n.nav.seccion).toBe('reuniones');
  n.retroceder();
  expect(n.nav.seccion).toBe('hoy');
  n.avanzar();
  n.avanzar();
  expect(n.nav.seccion).toBe('terminal');
});

test('los enlaces directos restauran su pestaña dentro del grupo al retroceder', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const n = crearNavegacion('hoy');
  n.irSeccion('consumo');
  n.irSeccion('ajustes');
  n.irSeccion('tablero');
  expect(n.nav.seccion).toBe('hoy');
  n.retroceder();
  expect(n.nav.seccion).toBe('ajustes');
  n.retroceder();
  expect(n.nav.seccion).toBe('consumo');
});

test('la navegación directa y el historial reabren el acordeón, incluso en la vista ya activa', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const { guardarAcordeon, preferenciasNavegacion } = await import('../shell/preferenciasNavegacion.svelte');
  const n = crearNavegacion('hoy');
  n.irSeccion('notas');
  guardarAcordeon('herramientas', false, 'notas');
  expect(preferenciasNavegacion.acordeones).not.toContain('herramientas');
  n.irSeccion('notas');
  expect(preferenciasNavegacion.acordeones).toContain('herramientas');
  n.irSeccion('concentracion');
  guardarAcordeon('herramientas', false, 'concentracion');
  n.retroceder();
  expect(n.nav.seccion).toBe('notas');
  expect(preferenciasNavegacion.acordeones).toContain('herramientas');
});

test('volver o visitar de nuevo un destino de Hoy solicita revelar la sección', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const navegacion = crearNavegacion('hoy');
  navegacion.irSeccion('en-curso');
  const primera = navegacion.nav.solicitudHoy;
  navegacion.irSeccion('en-curso');
  expect(navegacion.nav.solicitudHoy).toBe(primera + 1);
  navegacion.irSeccion('terminadas-hoy');
  navegacion.retroceder();
  expect(navegacion.nav.seccion).toBe('en-curso');
  expect(navegacion.nav.solicitudHoy).toBe(primera + 3);
  navegacion.avanzar();
  expect(navegacion.nav.seccion).toBe('terminadas-hoy');
  expect(navegacion.nav.solicitudHoy).toBe(primera + 4);
});

test('un destino guardado como diff abre Código en Cambios y se conserva en el historial', async () => {
  const { crearNavegacion } = await import('./navegacion.svelte');
  const n = crearNavegacion('hoy');
  n.irTarea('proyecto', 'tarea', 'diff');
  expect(n.nav.pestana).toBe('codigo');
  expect(n.nav.modoCodigo).toBe('cambios');
  n.irPestana('fases');
  n.nav.fase = 'fase';
  n.irPestana('diff');
  expect(n.nav.faseCodigo).toBe('fase');
  n.irPestana('chat');
  n.retroceder();
  expect(n.nav.modoCodigo).toBe('cambios');
  expect(n.nav.faseCodigo).toBe('fase');
});
test('las categorías de Ajustes y Consumo se recorren con el historial principal', () => {
  const n = crearNavegacion('bot-quimera');
  n.irSeccion('ajustes');
  n.irSeccion('llaves');
  n.irSeccion('cuotas');
  n.irSeccion('consumo');
  expect(n.nav.seccion).toBe('consumo');
  for (const seccion of ['cuotas', 'llaves', 'ajustes', 'bot-quimera'] as const) {
    n.retroceder();
    expect(n.nav.seccion).toBe(seccion);
  }
  n.avanzar();
  expect(n.nav.seccion).toBe('ajustes');
});

test('el historial restaura Coordinar y Conversar como destinos distintos', () => {
  const n = crearNavegacion('hoy');
  n.irSeccion('coordinar');
  expect(n.nav.seccion).toBe('coordinar');
  n.irSeccion('bot-quimera');
  expect(n.nav.seccion).toBe('bot-quimera');
  n.retroceder();
  expect(n.nav.seccion).toBe('coordinar');
  n.retroceder();
  expect(n.nav.seccion).toBe('hoy');
  n.avanzar();
  expect(n.nav.seccion).toBe('coordinar');
  n.avanzar();
  expect(n.nav.seccion).toBe('bot-quimera');
});
