import { afterEach, expect, test } from 'bun:test';
if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (v:unknown) => v;
const { escritorio, abrirPanel, cerrarPanel, abrirTrabajo, abrirVentanaVacia, cerrarTrabajo, minimizarVentana, mostrarVentana, enfocarVentana, restaurarTrabajo } = await import('./escritorio.svelte');
const { navegacionPrincipal, enfocarNavegacion, nav, irTarea } = await import('../estado/navegacion.svelte');
afterEach(() => {
  escritorio.trabajos = [{id:'principal',navegacion:navegacionPrincipal,minimizada:false}];
  escritorio.paneles = []; escritorio.orden = ['principal']; escritorio.activa = 'principal'; escritorio.principalMinimizada = false;
  enfocarNavegacion(navegacionPrincipal); navegacionPrincipal.irSeccion('proyectos'); escritorio.aviso = '';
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

test('paneles y trabajo reorganizan al cambiar visibilidad, pero enfocar conserva el ajuste manual', () => {
  let revision = escritorio.organizar;
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(revision);
  minimizarVentana('tablero'); expect(escritorio.organizar).toBe(++revision);
  abrirPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  cerrarPanel('tablero'); expect(escritorio.organizar).toBe(++revision);
  const v = abrirVentanaVacia()!; expect(escritorio.organizar).toBe(++revision);
  enfocarVentana('principal'); mostrarVentana(v.id); expect(escritorio.organizar).toBe(revision);
  minimizarVentana(v.id); expect(escritorio.organizar).toBe(++revision);
  mostrarVentana(v.id); expect(escritorio.organizar).toBe(++revision);
  cerrarTrabajo(v.id); expect(escritorio.organizar).toBe(++revision);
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
