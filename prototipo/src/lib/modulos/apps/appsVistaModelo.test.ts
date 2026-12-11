import { expect, test } from 'bun:test';
import type { EstadoObjetivo, EstadoTarea, TareaObjetivo } from '$lib/servicios/objetivos';
import {
  accionPrincipalConManifiesto,
  armarFilasApps,
  esPedidoApp,
  estadoYAccionApp,
  extraerTipoAppDeCriterio,
  formatearComando,
  formatearComandosPreparacion,
  pedidoApp,
  textoConfirmacionEjecucion,
  type TareaAppFuente,
} from './appsVistaModelo';

function fase(id: string, estado: EstadoTarea, criterio: string): TareaObjetivo {
  return {
    id,
    criterio,
    estado,
    intentos: estado === 'pendiente' ? 0 : 1,
    intentos_agente: estado === 'pendiente' ? 0 : 1,
    intentos_totales: estado === 'pendiente' ? 0 : 1,
    motivo: '',
    depende_de: [],
    revision_manual: false,
    archivos_aceptacion: [],
    agentes: [],
  };
}

function tareaApp(parcial: {
  id?: string;
  proyectoId?: string;
  nombre?: string;
  repo?: string;
  estado?: TareaAppFuente['estado'];
  estadoObjetivo?: EstadoObjetivo;
  fases: TareaObjetivo[];
}): TareaAppFuente {
  return {
    id: parcial.id ?? 't-1',
    estado: parcial.estado ?? 'dormida',
    proyecto: {
      id: parcial.proyectoId ?? 'p-1',
      nombre: parcial.nombre ?? 'Mi App',
      repo: parcial.repo,
      subtitulo: '',
    },
    objetivo: {
      estado: parcial.estadoObjetivo ?? 'pausado',
      tareas: parcial.fases,
    },
  };
}

test('incluye proyectos de app sin tareas y permite planificarlos', () => {
  const proyecto = tareaApp({ fases: [] }).proyecto;
  const [fila] = armarFilasApps([], { [proyecto.id]: '/apps/mini-tickets' }, [proyecto]);
  expect(fila.nombre).toBe(proyecto.nombre);
  expect(fila.carpeta).toBe('/apps/mini-tickets');
  expect(fila.estadoTexto).toBe('Sin fases todavía');
  expect(fila.fasesTotal).toBe(0);
  expect(fila.accionPrincipal).toEqual({ id: 'planificar', etiqueta: 'Planificar' });
});

test('no duplica la fila al reconocer el proyecto y sus tareas como app', () => {
  const tarea = tareaApp({ fases: [fase('f1', 'pendiente', pedidoApp('Notas', 'Guardar notas'))] });
  expect(armarFilasApps([tarea], {}, [tarea.proyecto])).toHaveLength(1);
  expect(armarFilasApps([tarea], {}, [tarea.proyecto])[0].tareaPrincipalId).toBe(tarea.id);
  expect(armarFilasApps([], {}, [])).toEqual([]);
});

test('conserva filas de duplicados existentes sin borrar ni fusionar proyectos', () => {
  const proyecto = tareaApp({ fases: [], repo: '/apps/repetida' }).proyecto;
  expect(armarFilasApps([], {}, [proyecto, { ...proyecto, id: 'duplicado' }])).toHaveLength(2);
});

test('el pedido del motor conserva el nombre, el tipo opcional y el alcance escrito para la app', () => {
  expect(pedidoApp('  Registros ', ' Guarda y exporta los registros. ')).toBe(
    'Construir la app «Registros».\n\nGuarda y exporta los registros.',
  );
  expect(pedidoApp('Registros', 'Guarda y exporta.', 'escritorio')).toBe(
    'Construir la app «Registros».\nTipo de app: escritorio\n\nGuarda y exporta.',
  );
});

test('la portada reconoce la marca nueva y la anterior guardadas en el criterio del motor', () => {
  expect(esPedidoApp(pedidoApp('Registros', 'Exportar registros'))).toBe(true);
  expect(esPedidoApp('Construir la app de escritorio «Registros».\n\nExportar registros')).toBe(true);
  expect(esPedidoApp('Revisar documentación de la app de escritorio')).toBe(false);
});

test('calcula el estado legible y la acción principal de cada app según sus fases reales', () => {
  const planificando = estadoYAccionApp([
    tareaApp({
      estado: 'dormida',
      fases: [fase('f1', 'pendiente', pedidoApp('Notas', 'Crear notas'))],
    }),
  ]);
  expect(planificando.estadoTexto).toBe('Planificando');
  expect(planificando.accionPrincipal).toEqual({ id: 'ver', etiqueta: 'Ver el proyecto', tareaId: 't-1' });

  const trabajando = estadoYAccionApp([
    tareaApp({
      estado: 'trabajando',
      estadoObjetivo: 'en_curso',
      fases: [
        fase('f1', 'verificada', pedidoApp('Notas', 'Base')),
        fase('f2', 'en_curso', 'Pantalla principal'),
        fase('f3', 'pendiente', 'Exportar'),
        fase('f4', 'pendiente', 'Pruebas'),
      ],
    }),
  ]);
  expect(trabajando.estadoTexto).toBe('Trabajando en la fase 2 de 4');
  expect(trabajando.fasesResumen).toBe('1 de 4 fases verificadas');
  expect(trabajando.accionPrincipal).toEqual({ id: 'ver', etiqueta: 'Ver el proyecto', tareaId: 't-1' });

  const esperando = estadoYAccionApp([
    tareaApp({
      id: 't-aprob',
      estado: 'necesita',
      fases: [
        fase('f1', 'verificada', pedidoApp('Notas', 'Base')),
        fase('f2', 'esperando_aprobacion', 'Confirmar diseño'),
      ],
    }),
  ]);
  expect(esperando.estadoTexto).toBe('Espera tu aprobación');
  expect(esperando.accionPrincipal).toEqual({
    id: 'aprobar',
    etiqueta: 'Aprobar lo que espera',
    tareaId: 't-aprob',
    faseId: 'f2',
  });

  const verificada = estadoYAccionApp([
    tareaApp({
      estado: 'hecha',
      estadoObjetivo: 'verificado',
      fases: [fase('f1', 'verificada', pedidoApp('Notas', 'Lista'))],
    }),
  ]);
  expect(verificada.estadoTexto).toBe('Verificada');
  expect(verificada.accionPrincipal).toEqual({ id: 'probar', etiqueta: 'Probar la app' });

  const detenida = estadoYAccionApp([
    tareaApp({
      estado: 'error',
      estadoObjetivo: 'bloqueado',
      fases: [fase('f1', 'fallida', pedidoApp('Notas', 'Falló'))],
    }),
  ]);
  expect(detenida.estadoTexto).toBe('Detenida');
  expect(detenida.accionPrincipal).toEqual({ id: 'ver', etiqueta: 'Ver el proyecto', tareaId: 't-1' });
});

test('arma filas desde tareas reales con la marca vieja y la nueva, y omite tareas que no son apps', () => {
  const filas = armarFilasApps(
    [
      tareaApp({
        id: 't-nueva',
        proyectoId: 'p-web',
        nombre: 'Tienda',
        estado: 'hecha',
        estadoObjetivo: 'verificado',
        fases: [fase('f1', 'verificada', pedidoApp('Tienda', 'Catálogo', 'web'))],
      }),
      tareaApp({
        id: 't-vieja',
        proyectoId: 'p-escritorio',
        nombre: 'Registros',
        repo: '/tmp/registros',
        estado: 'trabajando',
        estadoObjetivo: 'en_curso',
        fases: [fase('f1', 'en_curso', 'Construir la app de escritorio «Registros».\n\nExportar CSV')],
      }),
      tareaApp({
        id: 't-otra',
        proyectoId: 'p-normal',
        nombre: 'Migración',
        fases: [fase('f1', 'pendiente', 'Migrar esquema SQL')],
      }),
    ],
    { 'p-web': '/tmp/tienda' },
  );

  expect(filas.map(f => f.id)).toEqual(['p-web', 'p-escritorio']);
  expect(filas[0].carpeta).toBe('/tmp/tienda');
  expect(filas[0].tipoOStack).toBe('Web');
  expect(filas[0].estadoTexto).toBe('Verificada');
  expect(filas[1].carpeta).toBe('/tmp/registros');
  expect(filas[1].tipoOStack).toBe('Escritorio');
  expect(filas[1].tipoDoctor).toBe('escritorio');
  expect(extraerTipoAppDeCriterio(pedidoApp('Simple', 'Sin tipo'))).toBe('');
});

test('formatea comandos legibles desde argv y arma texto de confirmación sin JSON', () => {
  expect(formatearComando(['bun', 'run', 'dev'])).toBe('bun run dev');
  expect(formatearComando(['python3', '-m', 'http.server', 'mi carpeta'])).toBe('python3 -m http.server "mi carpeta"');
  expect(formatearComandosPreparacion([['bun', 'install', '--frozen-lockfile'], ['bun', 'run', 'build']])).toBe(
    'bun install --frozen-lockfile && bun run build',
  );
  expect(textoConfirmacionEjecucion('probar', 'bun run dev', false)).toBe(
    'Se ejecutará `bun run dev` en aislamiento, sin red',
  );
  expect(textoConfirmacionEjecucion('probar', 'bun run dev', true)).toBe(
    'Se ejecutará `bun run dev` en aislamiento, con red',
  );
  expect(textoConfirmacionEjecucion('probar_tests', 'bun test', true)).toBe(
    'Se ejecutará `bun test` en aislamiento, sin red',
  );
});

test('oculta Probar cuando no hay manifiesto quimera-app.json y mantiene el inspector limpio', async () => {
  const [fila] = armarFilasApps([
    tareaApp({
      estado: 'hecha',
      estadoObjetivo: 'verificado',
      fases: [fase('f1', 'verificada', pedidoApp('Caja', 'Punto de venta'))],
    }),
  ]);
  expect(accionPrincipalConManifiesto(fila, true)).toEqual({ id: 'probar', etiqueta: 'Probar la app' });
  expect(accionPrincipalConManifiesto(fila, false)).toEqual({
    id: 'ver',
    etiqueta: 'Ver el proyecto',
    tareaId: 't-1',
  });

  const probarFuente = await Bun.file(new URL('./ProbarApp.svelte', import.meta.url)).text();
  expect(probarFuente).toContain('Esta app todavía no declara cómo se prueba.');
  expect(probarFuente).toContain('confirmado: true');
  expect(probarFuente).not.toContain('JSON.stringify');

  const inspectorFuente = await Bun.file(new URL('./InspectorApp.svelte', import.meta.url)).text();
  expect(inspectorFuente).toContain('Revisar dependencias');
  expect(inspectorFuente).not.toContain('<h3>Doctor</h3>');

  const panelFuente = await Bun.file(new URL('./Panel.svelte', import.meta.url)).text();
  expect(panelFuente).not.toContain('TarjetaMetrica');
  expect(panelFuente).not.toContain('PestanasSeccion');
  expect(panelFuente).not.toContain('Tarjeta');
});

test('la fila Apps existe en la lista de fuentes y se marca activa cuando la vista es apps', async () => {
  const principal = await Bun.file(new URL('../../shell/Principal.svelte', import.meta.url)).text();
  const fuentes = await Bun.file(new URL('../../shell/ListaFuentes.svelte', import.meta.url)).text();

  expect(principal).toContain("{ id: 'apps', nombre: 'Apps', icono: 'ventanas' as const }");
  expect(principal).toContain('nuevaApp={() => creandoApp = true}');
  expect(principal).toContain("nav.seccion === 'actividad' ? 'hoy' : nav.seccion");

  expect(fuentes).toContain("if (fila.id === 'apps')");
  expect(fuentes).toContain("text: 'Nueva app'");
  expect(fuentes).toContain("aria-current={activa === fila.id ? 'page' : undefined}");
});
