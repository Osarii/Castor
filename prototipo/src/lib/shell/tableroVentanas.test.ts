import { expect, test } from 'bun:test';

if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (value: unknown) => value;
const { escritorio, abrirPanel, abrirTrabajo, abrirTareaTablero, minimizarVentana, cerrarPanel } = await import('./escritorio.svelte');
const { navegacionPrincipal, enfocarNavegacion } = await import('$lib/estado/navegacion.svelte');

test('Tablero reutiliza su panel y abre la fase en la ventana que ya contiene la tarea', () => {
  const anterior = { trabajos: escritorio.trabajos, paneles: escritorio.paneles, orden: escritorio.orden, activa: escritorio.activa, principalMinimizada: escritorio.principalMinimizada, organizar: escritorio.organizar };
  try {
    escritorio.trabajos = [{ id: 'principal', navegacion: navegacionPrincipal, minimizada: false }];
    escritorio.paneles = [];
    navegacionPrincipal.irProyecto('principal-tablero');
    abrirPanel('tablero');
    minimizarVentana('tablero');
    abrirPanel('tablero');
    expect(escritorio.paneles).toEqual([{ id: 'tablero', minimizada: false }]);
    abrirTrabajo('proyecto-tablero', 'tarea-tablero');
    const ventana = escritorio.trabajos[1];
    ventana.navegacion.irPestana('diff');
    minimizarVentana(ventana.id);
    abrirPanel('tablero');
    abrirTareaTablero('proyecto-tablero', 'tarea-tablero', 'fase-2');
    expect(escritorio.trabajos).toHaveLength(2);
    expect(escritorio.activa).toBe(ventana.id);
    expect(ventana.minimizada).toBe(false);
    expect([ventana.navegacion.nav.pestana, ventana.navegacion.nav.fase]).toEqual(['fases', 'fase-2']);
    expect(navegacionPrincipal.nav.proyecto).toBe('principal-tablero');
    abrirTareaTablero('nuevo-proyecto', 'nueva-tarea', 'fase-nueva');
    expect(escritorio.activa).toBe('principal');
    expect([navegacionPrincipal.nav.tarea, navegacionPrincipal.nav.fase]).toEqual(['nueva-tarea', 'fase-nueva']);
    expect(ventana.navegacion.nav.tarea).toBe('tarea-tablero');
    cerrarPanel('tablero');
    expect(escritorio.paneles).toHaveLength(0);
  } finally {
    Object.assign(escritorio, anterior);
    navegacionPrincipal.irSeccion('proyectos');
    enfocarNavegacion(navegacionPrincipal);
  }
});
