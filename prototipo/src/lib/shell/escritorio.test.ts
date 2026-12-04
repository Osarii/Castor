import { afterEach, expect, test } from 'bun:test';
if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (v:unknown) => v;
const { escritorio, abrirPanel, cerrarPanel, abrirTrabajo, abrirVentanaVacia, cerrarTrabajo, minimizarVentana, mostrarVentana, enfocarVentana, restaurarTrabajo, programarOrganizacion, terminarSalida } = await import('./escritorio.svelte');
const { navegacionPrincipal, enfocarNavegacion, nav, irTarea } = await import('../estado/navegacion.svelte');
const { terminalesUI } = await import('../modulos/terminal/estado.svelte');
const { abrirTerminal, datosPanel } = await import('./escritorio.svelte');
afterEach(() => {
  terminalesUI.solicitudes = [];
  escritorio.trabajos = [{id:'principal',navegacion:navegacionPrincipal,minimizada:false}];
  escritorio.paneles = []; escritorio.orden = ['principal']; escritorio.activa = 'principal'; escritorio.principalMinimizada = false;
  escritorio.salidas = []; escritorio.distribucion = { revision:-1, ids:[] };
  enfocarNavegacion(navegacionPrincipal); navegacionPrincipal.irSeccion('proyectos'); escritorio.aviso = '';
});

test('terminales independientes: abrir, minimizar, restaurar, navegar y cerrar solo una', () => {
  abrirPanel('terminal');
  const primera = escritorio.paneles[0];
  expect(primera.id).toBe('terminal');
  expect(datosPanel(primera.id).nombre).toBe('Nueva terminal');
  const segunda = abrirTerminal({ proveedor: 'codex', cuenta: 'prueba', nombreCuenta: 'Prueba' });
  const solicitud = terminalesUI.solicitudes[1];
  minimizarVentana(primera.id); minimizarVentana(segunda);
  mostrarVentana(primera.id); mostrarVentana(segunda);
  expect(escritorio.paneles).toHaveLength(2);
  expect(escritorio.paneles[0]).toBe(primera);
  expect(terminalesUI.solicitudes[1]).toBe(solicitud);
  expect(datosPanel(segunda).nombre).toBe('Codex · Prueba');
  navegacionPrincipal.irSeccion('ajustes');
  expect(terminalesUI.solicitudes[1]).toBe(solicitud);
  cerrarPanel(primera.id);
  expect(escritorio.paneles.map(p => p.id)).toEqual([segunda]);
  expect(terminalesUI.solicitudes).toEqual([solicitud]);
  abrirPanel('terminal'); abrirPanel('terminal'); abrirPanel('terminal');
  minimizarVentana(segunda);
  abrirPanel('terminal');
  expect(escritorio.paneles).toHaveLength(4);
  expect(terminalesUI.solicitudes).toHaveLength(4);
  expect(escritorio.aviso).toContain('cuatro terminales');
  cerrarPanel(segunda);
  expect(() => abrirTerminal({ repo: '/otro' })).not.toThrow();
});

test('abrir una ventana vacía enfoca su lista y elegir tarea conserva esa ventana', () => {
  navegacionPrincipal.irTarea('p-vacia','ya-abierta');
  const v = abrirVentanaVacia()!;
  expect(escritorio.activa).toBe(v.id);
  expect(v.navegacion.nav.proyecto).toBeNull();
  expect(v.navegacion.nav.tarea).toBeNull();
  v.navegacion.irTarea('p-vacia','elegida');
  expect(v.navegacion.nav.tarea).toBe('elegida');
  expect(escritorio.trabajos).toHaveLength(2);
  const otra = abrirVentanaVacia()!;
  otra.navegacion.irTarea('p-vacia','ya-abierta');
  expect(escritorio.activa).toBe('principal');
  expect(otra.navegacion.nav.tarea).toBeNull();
  abrirVentanaVacia();
  expect(abrirVentanaVacia()).toBeUndefined();
  expect(escritorio.aviso).toContain('4 ventanas');
});

test('revisar una tarea que ya está abierta selecciona Fases en su ventana', () => {
  navegacionPrincipal.irProyecto('roble');
  abrirTrabajo('roble', 'revisar');
  const destino = escritorio.trabajos[1];
  expect(destino.navegacion.nav.pestana).toBe('chat');
  navegacionPrincipal.irTarea('roble', 'revisar', 'fases');
  expect(escritorio.activa).toBe(destino.id);
  expect(destino.navegacion.nav.pestana).toBe('fases');
  expect(navegacionPrincipal.nav.tarea).toBeNull();
  expect(escritorio.trabajos).toHaveLength(2);
});

test('solo abrir, cerrar, minimizar y restaurar solicitan mosaico, tanto trabajo como paneles', () => {
  let revision = escritorio.organizar;
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(revision);
  minimizarVentana('tablero'); expect(escritorio.organizar).toBe(++revision);
  minimizarVentana('tablero'); expect(escritorio.organizar).toBe(revision);
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  expect(escritorio.salidas).toEqual([]);
  cerrarPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  const v = abrirVentanaVacia()!; expect(escritorio.organizar).toBe(++revision);
  enfocarVentana('principal'); mostrarVentana(v.id); expect(escritorio.organizar).toBe(revision);
  minimizarVentana(v.id); expect(escritorio.organizar).toBe(++revision);
  mostrarVentana(v.id); expect(escritorio.organizar).toBe(++revision);
  cerrarTrabajo(v.id); expect(escritorio.organizar).toBe(++revision);
  cerrarTrabajo(v.id); cerrarPanel('tablero'); minimizarVentana('inexistente');
  expect(escritorio.organizar).toBe(revision);
});

test('el mosaico se publica una vez tras pintar la entrada y espera todos los vuelos de salida', () => {
  const raf = globalThis.requestAnimationFrame, cancelar = globalThis.cancelAnimationFrame;
  const pendientes = new Map<number, FrameRequestCallback>();
  let id = 0;
  globalThis.requestAnimationFrame = fn => { pendientes.set(++id, fn); return id; };
  globalThis.cancelAnimationFrame = id => { pendientes.delete(id); };
  const pintar = () => { const lote = [...pendientes.values()]; pendientes.clear(); lote.forEach(fn => fn(0)); };
  try {
    // También el arranque publica un mosaico de la sesión restaurada.
    const inicial = escritorio.distribucion;
    programarOrganizacion(); pintar(); expect(escritorio.distribucion).toBe(inicial);
    pintar(); expect(escritorio.distribucion.ids).toEqual(['principal']);
    const anterior = escritorio.distribucion;
    abrirPanel('notas');
    const cancelarEntrada = programarOrganizacion();
    expect(escritorio.distribucion).toBe(anterior);
    pintar(); expect(escritorio.distribucion).toBe(anterior);
    // Una segunda apertura cancela y agrupa la publicación pendiente.
    abrirPanel('ajustes'); cancelarEntrada(); programarOrganizacion();
    pintar(); expect(escritorio.distribucion).toBe(anterior);
    pintar(); expect(escritorio.distribucion.ids).toEqual(['principal','notas','ajustes']);
    const abierta = escritorio.distribucion;
    pintar(); expect(escritorio.distribucion).toBe(abierta);
    minimizarVentana('notas'); minimizarVentana('ajustes'); programarOrganizacion();
    pintar(); pintar(); expect(escritorio.distribucion).toBe(abierta);
    terminarSalida('notas'); programarOrganizacion();
    pintar(); pintar(); expect(escritorio.distribucion).toBe(abierta);
    terminarSalida('ajustes'); programarOrganizacion();
    pintar(); expect(escritorio.distribucion).toBe(abierta);
    pintar(); expect(escritorio.distribucion.ids).toEqual(['principal']);
    mostrarVentana('notas'); programarOrganizacion(); pintar(); pintar();
    expect(escritorio.distribucion.ids).toEqual(['principal','notas']);
    cerrarPanel('notas'); programarOrganizacion(); pintar(); pintar();
    expect(escritorio.distribucion.ids).toEqual(['principal']);
    // Organizar explícitamente invalida el ajuste aunque no cambien las visibles.
    escritorio.organizar++; programarOrganizacion(); pintar(); pintar();
    expect(escritorio.distribucion.revision).toBe(escritorio.organizar);
    const final = escritorio.distribucion;
    const desmontar = programarOrganizacion(); desmontar(); pintar(); pintar();
    expect(escritorio.distribucion).toBe(final);
  } finally { globalThis.requestAnimationFrame = raf; globalThis.cancelAnimationFrame = cancelar; }
});

test('revertir o cerrar durante minimizar libera el reparto pendiente', () => {
  abrirPanel('notas'); minimizarVentana('notas');
  expect(escritorio.salidas).toEqual(['notas']);
  mostrarVentana('notas'); expect(escritorio.salidas).toEqual([]);
  terminarSalida('notas'); expect(escritorio.salidas).toEqual([]);
  minimizarVentana('notas'); cerrarPanel('notas'); expect(escritorio.salidas).toEqual([]);
  const v = abrirVentanaVacia()!;
  minimizarVentana(v.id); cerrarTrabajo(v.id); expect(escritorio.salidas).toEqual([]);
});

test('abrir, enfocar, minimizar, restaurar y cerrar conservan el destino', () => {
  navegacionPrincipal.irTarea('gestor-p','principal');
  abrirTrabajo('gestor-p','segunda');
  const v = escritorio.trabajos[1];
  v.navegacion.irPestana('diff');
  minimizarVentana(v.id);
  expect(v.minimizada).toBe(true);
  expect(escritorio.activa).toBe('principal');
  abrirTrabajo('gestor-p','segunda');
  expect(escritorio.trabajos).toHaveLength(2);
  expect(v.minimizada).toBe(false);
  expect(nav.tarea).toBe('segunda');
  expect(v.navegacion.nav.pestana).toBe('diff');
  expect(navegacionPrincipal.nav.tarea).toBe('principal');
  cerrarTrabajo('principal'); expect(escritorio.trabajos).toHaveLength(2);
  cerrarTrabajo(v.id); expect(escritorio.trabajos).toHaveLength(1);
  expect(escritorio.activa).toBe('principal');
});

test('árbol, avisos y navegación local enfocan la tarea abierta sin reemplazar la ventana de origen', () => {
  navegacionPrincipal.irTarea('gestor-q','uno');
  abrirTrabajo('gestor-q','dos');
  const v = escritorio.trabajos[1]; v.navegacion.irPestana('fases');
  enfocarVentana('principal');
  irTarea('gestor-q','dos');
  expect(escritorio.activa).toBe(v.id);
  expect(navegacionPrincipal.nav.tarea).toBe('uno');
  expect(v.navegacion.nav.pestana).toBe('fases');
  v.navegacion.irTarea('gestor-q','uno');
  expect(escritorio.activa).toBe('principal');
  expect(v.navegacion.nav.tarea).toBe('dos');
  mostrarVentana(v.id); irTarea('gestor-q','tres');
  expect(v.navegacion.nav.tarea).toBe('tres');
  expect(navegacionPrincipal.nav.tarea).toBe('uno');
});

test('el máximo de cuatro no cambia tareas existentes ni crea ventanas ocultas', () => {
  for (let i=0; i<4; i++) abrirTrabajo('limite',`t-${i}`);
  expect(escritorio.trabajos).toHaveLength(4);
  expect(escritorio.aviso).toContain('4 ventanas');
  const activa = escritorio.activa;
  abrirTrabajo('limite','t-0');
  expect(escritorio.trabajos).toHaveLength(4);
  expect(escritorio.activa).not.toBe(activa);
});

test('minimizar y cerrar activan solo una ventana visible', () => {
  abrirPanel('ajustes'); abrirPanel('reuniones');
  minimizarVentana('reuniones'); expect(escritorio.activa).toBe('ajustes');
  minimizarVentana('ajustes'); expect(escritorio.activa).toBe('principal');
  minimizarVentana('principal'); expect(escritorio.activa).toBe('');
  cerrarPanel('reuniones'); expect(escritorio.activa).toBe('');
});

test('restaurar recupera tareas y pestañas independientes, incluidas las minimizadas', () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis,'localStorage');
  Object.defineProperty(globalThis,'localStorage',{configurable:true,value:{getItem:() => JSON.stringify([
    {id:'principal',proyecto:'persistido-p',tarea:'persistida-a',pestana:'fases',minimizada:false},
    {id:'trabajo-restaurada',proyecto:'persistido-q',tarea:'persistida-b',pestana:'diseno',minimizada:true},
    {id:'trabajo-vacia',proyecto:null,tarea:null,pestana:'lienzo',minimizada:false},
  ])}});
  try {
    restaurarTrabajo();
    expect(escritorio.trabajos).toHaveLength(3);
    const [a,b] = escritorio.trabajos;
    expect([a.navegacion.nav.proyecto,a.navegacion.nav.tarea,a.navegacion.nav.pestana]).toEqual(['persistido-p','persistida-a','fases']);
    expect([b.navegacion.nav.proyecto,b.navegacion.nav.tarea,b.navegacion.nav.pestana]).toEqual(['persistido-q','persistida-b','diseno']);
    expect(b.minimizada).toBe(true);
    const vacia = escritorio.trabajos[2];
    expect(vacia.navegacion.nav.proyecto).toBeNull();
    expect(vacia.navegacion.nav.tarea).toBeNull();
    expect(escritorio.activa).toBe(vacia.id);
    mostrarVentana(b.id); expect(b.navegacion.nav.pestana).toBe('diseno');
    expect(a.navegacion.nav.pestana).toBe('fases');
  } finally { if (previo) Object.defineProperty(globalThis,'localStorage',previo); else Reflect.deleteProperty(globalThis,'localStorage'); }
});

test('navegar desde el árbol restaura el contexto válido después de cerrar la última ventana visible', () => {
  abrirTrabajo('cerrar','ultima');
  const id = escritorio.trabajos[1].id;
  minimizarVentana('principal'); cerrarTrabajo(id);
  expect(escritorio.activa).toBe('');
  navegacionPrincipal.irProyecto('desde-arbol');
  expect(escritorio.activa).toBe('principal');
  expect(escritorio.trabajos[0].minimizada).toBe(false);
  expect(nav.proyecto).toBe('desde-arbol');
});

test('datosPanel devuelve un descriptor seguro para un ID desconocido', () => {
  expect(datosPanel('panel-retirado')).toEqual({ id: 'panel-retirado', nombre: 'panel-retirado', icono: 'panel', estado: undefined });
});
