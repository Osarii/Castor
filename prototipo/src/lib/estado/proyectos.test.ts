import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicios, restablecerServicios, servicios, type Servicios } from '$lib/servicios';
import type { Propuesta, Proyecto } from '$lib/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const { crearDesdePropuesta, propuesta, proyectos } = await import('./proyectos.svelte');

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

function crearDobleServicios(fallarAceptar = false): Servicios {
  const lista: Proyecto[] = [];
  return {
    async listarDispositivos() { return []; },
    async listarProyectos() { return [...lista]; },
    async propuestaPendiente() { return structuredClone(propuestaPrueba); },
    async listarReuniones() { return []; },
    async obtenerTranscripcion() { return []; },
    async buscarCasos() { return []; },
    async recientesCastor() { return []; },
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
});
