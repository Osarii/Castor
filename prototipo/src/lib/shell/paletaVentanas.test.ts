import { expect, test } from 'bun:test';
import { filasVentanas, norm, seleccionarVentana } from './paletaVentanas';

const aplicaciones = [{ id: 'notas', nombre: 'Notas rápidas', icono: 'libro' }] as const;
const proyectos = [{ id: 'p', nombre: 'Árbol' }];
const tareas = [{ id: 'a', titulo: 'Revisión' }, { id: 'b', titulo: 'Revisión' }];
function datos() {
  return {
    trabajos: [
      { id: 'principal', minimizada: false, navegacion: { nav: { proyecto: 'p', tarea: 'a' } } },
      { id: 'segunda', minimizada: true, navegacion: { nav: { proyecto: 'p', tarea: 'b' } } },
    ],
    paneles: [{ id: 'notas', minimizada: true }],
  };
}

test('norm quita diacríticos y pasa a minúsculas', () => {
  expect(norm('Árbol · Revisión Ñandú')).toBe('arbol · revision nandu');
});

test('incluye visibles y minimizadas y distingue títulos repetidos del mismo proyecto', () => {
  const filas = filasVentanas(datos(), aplicaciones, proyectos, tareas);
  expect(filas.map(v => v.id)).toEqual(['principal', 'segunda', 'notas']);
  expect(filas[0].titulo).toBe('Árbol · Revisión');
  expect(filas[1].titulo).toBe(filas[0].titulo);
  expect(filas.map(v => v.detalle)).toEqual(['Ventana 1 · Visible', 'Ventana 2 · Minimizada', 'Minimizada']);
  expect(filas[2]).toMatchObject({ titulo: 'Notas rápidas', icono: 'libro' });
});

test('busca títulos de tarea, proyecto y aplicación sin distinguir acentos ni mayúsculas', () => {
  for (const consulta of [' ARBOL ', 'revision', 'REVISIÓN']) {
    expect(filasVentanas(datos(), aplicaciones, proyectos, tareas, consulta).map(v => v.id)).toEqual(['principal', 'segunda']);
  }
  expect(filasVentanas(datos(), aplicaciones, proyectos, tareas, 'notas rapidas').map(v => v.id)).toEqual(['notas']);
  expect(filasVentanas(datos(), aplicaciones, proyectos, tareas, 'minimizada').map(v => v.id)).toEqual(['segunda', 'notas']);
  expect(filasVentanas(datos(), aplicaciones, proyectos, tareas, 'no existe')).toEqual([]);
});

test('datos faltantes o vacíos dan nombres honestos sin usar IDs como títulos', () => {
  const estado = datos();
  expect(filasVentanas(estado, aplicaciones, proyectos, [])[0].titulo).toBe('Árbol · Tarea sin cargar');
  expect(filasVentanas(estado, aplicaciones, [], tareas)[0].titulo).toBe('Proyecto sin cargar · Revisión');
  expect(filasVentanas(estado, [], [], [])[2].titulo).toBe('Panel sin nombre');
  estado.trabajos[0].navegacion.nav = { proyecto: '', tarea: '' };
  expect(filasVentanas(estado, aplicaciones, proyectos, tareas)[0].titulo).toBe('Área de trabajo');
  expect(filasVentanas(datos(), aplicaciones, [{ id: 'p', nombre: ' ' }], [{ id: 'a', titulo: '' }])[0].titulo).toBe('Proyecto sin cargar · Tarea sin cargar');
  expect(filasVentanas({ trabajos: [], paneles: [] }, aplicaciones, proyectos, tareas)).toEqual([]);
});

test('cerrar retira filas y una selección obsoleta no llama a mostrarVentana', () => {
  const estado = datos();
  const anteriores = filasVentanas(estado, aplicaciones, proyectos, tareas);
  estado.trabajos.pop();
  estado.paneles.pop();
  expect(filasVentanas(estado, aplicaciones, proyectos, tareas).map(v => v.id)).toEqual(['principal']);
  const llamadas: string[] = [];
  for (const fila of anteriores.slice(1)) expect(seleccionarVentana(fila.id, estado, id => llamadas.push(id))).toBe(false);
  expect(llamadas).toEqual([]);
  expect(seleccionarVentana('principal', estado, id => llamadas.push(id))).toBe(true);
  expect(llamadas).toEqual(['principal']);
});

test('recuperar con mostrarVentana conserva la instancia, el destino y la cantidad de ventanas', async () => {
  if (typeof (globalThis as any).$state === 'undefined') (globalThis as any).$state = (v: unknown) => v;
  const { escritorio, abrirVentanaVacia, abrirPanel, minimizarVentana, mostrarVentana, cerrarTrabajo, cerrarPanel } = await import('./escritorio.svelte');
  const { enfocarNavegacion } = await import('../estado/navegacion.svelte');
  const inicial = { ...escritorio, trabajos: [...escritorio.trabajos], paneles: [...escritorio.paneles], orden: [...escritorio.orden], salidas: [...escritorio.salidas] };
  const navegacionInicial = escritorio.trabajos.find(v => v.id === escritorio.activa)?.navegacion ?? escritorio.trabajos[0].navegacion;
  try {
    const ventana = abrirVentanaVacia()!;
    ventana.navegacion.irTarea('paleta-proyecto', 'paleta-tarea', 'diff');
    abrirPanel('notas');
    minimizarVentana(ventana.id); minimizarVentana('notas');
    const cantidad = escritorio.trabajos.length + escritorio.paneles.length;
    for (const id of [ventana.id, 'notas']) {
      const instancia = [...escritorio.trabajos, ...escritorio.paneles].find(v => v.id === id)!;
      expect(seleccionarVentana(id, escritorio, mostrarVentana)).toBe(true);
      expect(instancia.minimizada).toBe(false);
      expect([...escritorio.trabajos, ...escritorio.paneles].find(v => v.id === id)).toBe(instancia);
      expect(escritorio.activa).toBe(id);
      expect(escritorio.trabajos.length + escritorio.paneles.length).toBe(cantidad);
    }
    expect(ventana.navegacion.nav).toMatchObject({ proyecto: 'paleta-proyecto', tarea: 'paleta-tarea', pestana: 'diff' });
    cerrarTrabajo(ventana.id); cerrarPanel('notas');
    expect(seleccionarVentana(ventana.id, escritorio, mostrarVentana)).toBe(false);
    expect(seleccionarVentana('notas', escritorio, mostrarVentana)).toBe(false);
    expect(escritorio.trabajos.length + escritorio.paneles.length).toBe(cantidad - 2);
  } finally {
    Object.assign(escritorio, inicial);
    enfocarNavegacion(navegacionInicial);
  }
});
