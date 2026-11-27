import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicios, restablecerServicios, type Servicios } from '$lib/servicios';
import type { AvisoFde } from '$lib/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  avisos,
  avisosPendientes,
  cargarAvisos,
  cerrarBannerAviso,
  conteoAvisosPendientes,
  detenerRealtimeAvisos,
  resolverAvisoActual,
} = await import('./avisos.svelte');

function crearDobleAvisos(): Servicios {
  const lista: AvisoFde[] = [
    {
      id: 'av-1',
      tipo: 'reparaciones',
      trabajoId: 't-1',
      trabajoNombre: 'Trabajo 1',
      cliente: 'Quimera',
      titulo: 'Se agotaron las 3 reparaciones, necesito que decidas',
      detalle: 'El trabajo quedó pausado.',
      cuando: '10:00',
      leido: false,
      resuelto: false,
      acciones: [{ id: 'resolver', etiqueta: 'Marcar como resuelto', primaria: true, resultado: 'Resuelto' }],
    },
  ];
  return {
    async listarDispositivos() { return []; },
    async listarProyectos() { return []; },
    async crearProyecto() { throw new Error('no usado'); },
    async eliminarProyecto() { throw new Error('no usado'); },
    async propuestaPendiente() { return null; },
    async listarReuniones() { return []; },
    async obtenerTranscripcion() { return []; },
    async buscarCasos() { return []; },
    async recientesQuimera() { return []; },
    async aceptarSesion() { return {}; },
    async listarTrabajos() { return []; },
    async obtenerPerfilFde() { throw new Error('no usado'); },
    async aceptarTrabajo() { throw new Error('no usado'); },
    async crearTrabajo() { throw new Error('no usado'); },
    async enviarInstruccionTrabajo() { throw new Error('no usado'); },
    async listarAvisos() { return structuredClone(lista); },
    async resolverAviso(id) {
      const a = lista.find((x) => x.id === id)!;
      a.resuelto = true;
      a.leido = true;
      a.resolucion = 'Resuelto';
      return structuredClone(a);
    },
    async generarCodigoVinculacion() { throw new Error('no usado'); },
    async vincularDispositivo() { throw new Error('no usado'); },
    async desvincularDispositivo() {},
  };
}

describe('estado de avisos (con doble en memoria)', () => {
  beforeEach(() => {
    configurarServicios(crearDobleAvisos());
    avisos.lista = [];
    avisos.cargado = false;
    avisos.bannerActivo = null;
    avisos.error = null;
  });

  afterEach(() => {
    detenerRealtimeAvisos();
    restablecerServicios();
  });

  test('cargarAvisos y resolverAvisoActual actualizan el contador y el banner', async () => {
    await cargarAvisos();
    expect(avisos.cargado).toBe(true);
    expect(conteoAvisosPendientes()).toBe(1);
    avisos.bannerActivo = avisos.lista[0];

    const res = await resolverAvisoActual('av-1', 'resolver');
    expect(res?.resuelto).toBe(true);
    expect(conteoAvisosPendientes()).toBe(0);
    expect(avisosPendientes()).toEqual([]);
    expect(avisos.bannerActivo).toBeNull();

    cerrarBannerAviso();
    expect(avisos.bannerActivo).toBeNull();
  });
});
