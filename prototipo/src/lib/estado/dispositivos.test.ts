import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicios, restablecerServicios, type Servicios } from '$lib/servicios';
import type { Dispositivo } from '$lib/tipos';
import { generarMatrizQr } from '$lib/util/qr';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  cargarDispositivos,
  desconectarEscritorio,
  descontarSegundoQr,
  desvincularEquipo,
  dispositivos,
  generarQrVinculacion,
  reconectarEscritorio,
} = await import('./dispositivos.svelte');

function crearDobleDispositivos(): Servicios {
  const lista: Dispositivo[] = [
    { id: 'movil-1', nombre: 'iPhone', sistema: 'movil', detalle: 'Vinculado', enLinea: true },
  ];
  return {
    async listarDispositivos() { return structuredClone(lista); },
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
    async listarAvisos() { return []; },
    async resolverAviso() { throw new Error('no usado'); },
    async generarCodigoVinculacion() {
      return { codigo: 'K7M4P9X2', cargaQr: 'K7M4P9X2', expiraEnSeg: 120, creadoEn: Date.now() };
    },
    async vincularDispositivo() { throw new Error('no usado'); },
    async desvincularDispositivo(id) {
      const idx = lista.findIndex((d) => d.id === id);
      if (idx !== -1) lista.splice(idx, 1);
    },
  };
}

describe('estado de dispositivos y QR local (con doble en memoria)', () => {
  beforeEach(async () => {
    configurarServicios(crearDobleDispositivos());
    dispositivos.lista = [];
    dispositivos.plegados = [];
    dispositivos.escritorioConectado = true;
    dispositivos.codigoQr = null;
    dispositivos.segundosRestantes = 0;
    dispositivos.error = null;
    await cargarDispositivos();
  });

  afterEach(() => {
    restablecerServicios();
  });

  test('generarQrVinculacion, descontarSegundoQr y desvincularEquipo funcionan', async () => {
    const qr = await generarQrVinculacion();
    expect(qr?.codigo).toBe('K7M4P9X2');
    expect(dispositivos.segundosRestantes).toBe(120);
    descontarSegundoQr();
    expect(dispositivos.segundosRestantes).toBe(119);

    expect(await desvincularEquipo('movil-1')).toBe(true);
    expect(dispositivos.lista.length).toBe(0);

    desconectarEscritorio();
    expect(dispositivos.escritorioConectado).toBe(false);
    reconectarEscritorio();
    expect(dispositivos.escritorioConectado).toBe(true);
  });

  test('generarMatrizQr produce una matriz 29×29 determinista con patrones de búsqueda', () => {
    const m1 = generarMatrizQr('K7M4P9X2');
    const m2 = generarMatrizQr('K7M4P9X2');
    expect(m1.length).toBe(29);
    expect(m1[0].length).toBe(29);
    expect(m1).toEqual(m2);
    expect(m1[3][3]).toBe(true);
    expect(m1[3][25]).toBe(true);
    expect(m1[25][3]).toBe(true);
    expect(m1[1][1]).toBe(false);
  });
});
