import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicios, restablecerServicios, servicios, type Servicios } from '$lib/servicios';
import type { Propuesta, Proyecto } from '$lib/tipos';
import { nav } from './navegacion.svelte';
import { chats } from './chats.svelte';
import { normalizarErrorServidor } from './servidor';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  cargarProyectos,
  crearDesdePropuesta,
  crearProyectoPropio,
  eliminarProyecto,
  propuesta,
  proyectos,
  reintentarCargaServidor,
} = await import('./proyectos.svelte');

const proyectoPrueba: Proyecto = {
  id: 'farmacia',
  nombre: 'Farmacia San Rafael',
  iniciales: 'FS',
  color: '#7cb342',
  estado: 'nuevo',
  estadoTexto: 'Nuevo',
  subtitulo: 'Propuesta lista',
  x: 0,
  y: 0,
  resumen: { texto: 'Resumen', pasos: 1, filas: [] },
  etapas: [],
  dispositivo: 'Esta Mac',
  tareas: [],
};

const propuestaPrueba: Propuesta = {
  transcripcion: 'tx-1',
  cuando: 'hoy',
  datos: [{ paso: '1', dt: 'Cliente', dd: 'Farmacia San Rafael', nota: '' }],
  proyecto: proyectoPrueba,
};

function crearDobleServicios(fallarAceptar = false, errorListar: any = null): Servicios {
  const lista: Proyecto[] = [];
  return {
    async listarDispositivos() { return []; },
    async listarProyectos() {
      if (errorListar) throw errorListar;
      return [...lista];
    },
    async eliminarProyecto(id) {
      const i = lista.findIndex((p) => p.id === id);
      if (i < 0) throw new Error('Proyecto no encontrado');
      lista.splice(i, 1);
    },
    async crearProyecto(datos) {
      const p: Proyecto = {
        id: `proy-${datos.nombre.toLowerCase().replace(/\s+/g, '-')}`,
        nombre: datos.nombre,
        iniciales: datos.nombre.slice(0, 2).toUpperCase(),
        color: '#7cb342',
        estado: 'nuevo',
        estadoTexto: 'Proyecto creado',
        subtitulo: 'Proyecto creado',
        x: 0,
        y: 0,
        resumen: { texto: datos.nombre, pasos: 0, filas: [] },
        etapas: [],
        dispositivo: 'Esta Mac',
        tareas: [],
        repo: datos.repo,
        base_commit: datos.base_commit,
      };
      lista.unshift(p);
      return p;
    },
    async propuestaPendiente() { return structuredClone(propuestaPrueba); },
    async listarReuniones() { return []; },
    async obtenerTranscripcion() { return []; },
    async buscarCasos() { return []; },
    async aceptarSesion(id) {
      if (fallarAceptar) throw new Error('Sesión descartada o conflicto');
      if (!lista.some((p) => p.id === proyectoPrueba.id)) lista.unshift(structuredClone(proyectoPrueba));
      return { id, estado: 'aceptada' };
    },
    async listarTrabajos() { return []; },
    async obtenerPerfilFde() { throw new Error('no usado'); },
    async aceptarTrabajo() { throw new Error('no usado'); },
    async crearTrabajo() { throw new Error('no usado'); },
    async enviarInstruccionTrabajo() { throw new Error('no usado'); },
    async listarAvisos() { return []; },
    async resolverAviso() { throw new Error('no usado'); },
    async generarCodigoVinculacion() { throw new Error('no usado'); },
    async vincularDispositivo() { throw new Error('no usado'); },
    async desvincularDispositivo() {},
  };
}

describe('aceptar sesión y crear proyecto (con doble en memoria)', () => {
  beforeEach(() => {
    configurarServicios(crearDobleServicios());
    proyectos.lista = [];
    proyectos.cargado = false;
    proyectos.error = null;
    propuesta.datos = structuredClone(propuestaPrueba);
    propuesta.fase = 'lista';
    propuesta.pasosHechos = [];
    propuesta.error = null;
  });

  afterEach(() => {
    restablecerServicios();
  });

  test('servicios.aceptarSesion registra el proyecto en el doble', async () => {
    const res = await servicios.aceptarSesion('farmacia');
    expect(res).toEqual({ id: 'farmacia', estado: 'aceptada' });
    const listado = await servicios.listarProyectos();
    expect(listado.some((p) => p.id === 'farmacia')).toBe(true);
  });

  test('crearDesdePropuesta llama a aceptarSesion y recarga proyectos', async () => {
    await crearDesdePropuesta();
    expect(propuesta.fase).toBe('creada');
    expect(propuesta.error).toBeNull();
    expect(proyectos.lista.some((p) => p.id === 'farmacia')).toBe(true);
  });

  test('si aceptarSesion falla, muestra el error y no marca creada', async () => {
    configurarServicios(crearDobleServicios(true));
    await crearDesdePropuesta();
    expect(propuesta.fase).toBe('lista');
    expect(propuesta.error).toContain('Sesión descartada o conflicto');
  });

  test('crearProyectoPropio crea proyecto propio, recarga y abre chat y lienzo', async () => {
    const creado = await crearProyectoPropio({
      nombre: 'Taller Mecánico',
      repo: '/home/user/taller',
      base_commit: 'main',
    });

    expect(creado.nombre).toBe('Taller Mecánico');
    expect(creado.repo).toBe('/home/user/taller');
    expect(creado.base_commit).toBe('main');
    expect(proyectos.lista.some((p) => p.id === creado.id)).toBe(true);
    expect(nav.seccion).toBe('proyectos');
    expect(nav.proyecto).toBe(creado.id);
    expect(nav.pestana).toBe('lienzo');
    expect(chats.activoProyectoId).toBe(creado.id);
    expect(chats.porProyecto[creado.id]).toBeDefined();
  });

  test('eliminarProyecto borra primero sus tareas y no borra el proyecto si una falla', async () => {
    const creado = await crearProyectoPropio({ nombre: 'Para Borrar' });
    const borradas: string[] = [];
    await expect(eliminarProyecto(creado.id, ['t1', 't2'], async (t) => { if (t === 't2') throw new Error('agente trabajando'); borradas.push(t); })).rejects.toThrow('agente trabajando');
    expect(proyectos.lista.some((p) => p.id === creado.id)).toBe(true);
    await eliminarProyecto(creado.id, ['t3'], async (t) => { borradas.push(t); });
    expect(borradas).toEqual(['t1', 't3']);
    expect(proyectos.lista.some((p) => p.id === creado.id)).toBe(false);
  });

  test('dos intentos con la misma carpeta reutilizan un proyecto incluso tras reiniciar la lista', async () => {
    const primero = await crearProyectoPropio({ nombre: 'Mini Tickets', repo: '/apps/mini-tickets' }, false);
    proyectos.lista = [];
    const segundo = await crearProyectoPropio({ nombre: 'Otro nombre', repo: '/apps/mini-tickets/' }, false, undefined, primero.id);
    expect(segundo.id).toBe(primero.id);
    expect(await servicios.listarProyectos()).toHaveLength(1);
  });

  test('serializa dos creaciones simultáneas de la misma carpeta', async () => {
    const resultados = await Promise.all([
      crearProyectoPropio({ nombre: 'Primero', repo: '/apps/mini-tickets' }, false),
      crearProyectoPropio({ nombre: 'Segundo', repo: '/apps/mini-tickets' }, false),
    ]);
    expect(resultados[0].id).toBe(resultados[1].id);
    expect(await servicios.listarProyectos()).toHaveLength(1);
  });

  test('prefiere el id del borrador entre duplicados existentes y no elimina ninguno', async () => {
    const primero = await servicios.crearProyecto({ nombre: 'Uno', repo: '/apps/repetida' });
    const segundo = await servicios.crearProyecto({ nombre: 'Dos', repo: '/apps/repetida' });
    const recuperado = await crearProyectoPropio({ nombre: 'Reintento', repo: '/apps/repetida' }, false, undefined, primero.id);
    expect(recuperado.id).toBe(primero.id);
    expect((await servicios.listarProyectos()).map(p => p.id).sort()).toEqual([primero.id, segundo.id].sort());
  });

  test('si no puede consultar proyectos no crea a ciegas', async () => {
    const doble = crearDobleServicios(false, new Error('Sin conexión'));
    let creados = 0;
    doble.crearProyecto = async () => { creados++; return proyectoPrueba; };
    configurarServicios(doble);
    await expect(crearProyectoPropio({ nombre: 'Reintento', repo: '/apps/repetida' }, false)).rejects.toThrow('Sin conexión');
    expect(creados).toBe(0);
  });

  test('distingue vacío de verdad de fallo en cargarProyectos', async () => {
    // Vacío de verdad: servidor responde 200 con lista vacía
    configurarServicios(crearDobleServicios(false, null));
    const exito = await cargarProyectos();
    expect(exito).toBe(true);
    expect(proyectos.cargado).toBe(true);
    expect(proyectos.error).toBeNull();
    expect(proyectos.lista.length).toBe(0);

    // Falló: servidor no responde (sin_conexion)
    configurarServicios(crearDobleServicios(false, { tipo: 'sin_conexion', mensaje: 'connection refused' }));
    const exitoFallo = await cargarProyectos();
    expect(exitoFallo).toBe(false);
    expect(proyectos.cargado).toBe(true);
    expect(proyectos.error).not.toBeNull();
    expect(proyectos.error?.tipo).toBe('sin_conexion');
    expect(proyectos.lista.length).toBe(0);
  });

  test('maneja error de sin_token y permite reintentar', async () => {
    configurarServicios(crearDobleServicios(false, { tipo: 'sin_token', mensaje: 'Guarda el token de Quimera' }));
    await cargarProyectos();
    expect(proyectos.error?.tipo).toBe('sin_token');

    // Al reintentar con el servidor recuperado, limpia el error
    configurarServicios(crearDobleServicios(false, null));
    await reintentarCargaServidor();
    expect(proyectos.error).toBeNull();
  });

  test('normalizarErrorServidor traduce distintos orígenes de error', () => {
    expect(normalizarErrorServidor({ tipo: 'sin_conexion', mensaje: 'err' }).tipo).toBe('sin_conexion');
    expect(normalizarErrorServidor({ tipo: 'sin_token', mensaje: 'err' }).tipo).toBe('sin_token');
    expect(normalizarErrorServidor({ tipo: 'no_autorizado', mensaje: 'err' }).tipo).toBe('no_autorizado');
    expect(normalizarErrorServidor({ tipo: 'servidor', mensaje: 'err' }).tipo).toBe('servidor');
    expect(normalizarErrorServidor(new Error('Failed to fetch')).tipo).toBe('sin_conexion');
  });
});
