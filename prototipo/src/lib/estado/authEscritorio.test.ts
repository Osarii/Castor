import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { construirCargaQr, extraerCodigoQr, generarCodigoSeguro } from '$lib/util/codigoQr';
import type { DispositivoReal, ServicioAuthEscritorio } from './authEscritorio.svelte';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  actualizarCuentaRegresivaQr,
  authFde,
  cerrarSesionEscritorio,
  configurarServicioAuthEscritorio,
  desvincularDispositivoReal,
  entrarFdeEscritorio,
  generarCodigoQrReal,
  restablecerServicioAuthEscritorio,
  verificarCanjeCodigo,
} = await import('./authEscritorio.svelte');

function crearDobleEscritorio(opciones?: { rol?: 'fde' | 'empresario'; urlMovil?: string }) {
  let usado = false;
  let ultimoCodigo = '';
  const dispositivos: DispositivoReal[] = [];

  const servicio: ServicioAuthEscritorio = {
    configurado: true,
    urlMovil: opciones?.urlMovil ?? 'https://quimera.example/movil.html',
    async obtenerSesionFde() { return null; },
    async iniciarSesionFde(correo) {
      if ((opciones?.rol ?? 'fde') !== 'fde') {
        throw new Error('Esta cuenta no tiene rol de consultor FDE.');
      }
      return { id: 'fde-1', correo, nombre: 'Consultor FDE' };
    },
    async cerrarSesion() {},
    async guardarCodigo(_uid, codigo) {
      ultimoCodigo = codigo;
      usado = false;
    },
    async consultarCodigoUsado(codigo) {
      return codigo === ultimoCodigo && usado;
    },
    async listarDispositivos() {
      return [...dispositivos];
    },
    async eliminarDispositivo(id) {
      const idx = dispositivos.findIndex((d) => d.id === id);
      if (idx !== -1) dispositivos.splice(idx, 1);
    },
  };

  return {
    servicio,
    marcarCanjeado() {
      usado = true;
      dispositivos.unshift({ id: 'dev-1', nombre: 'iPhone', vinculado: new Date().toISOString() });
    },
  };
}

describe('utilidades criptográficas de código QR', () => {
  test('generarCodigoSeguro crea 8 caracteres sin ambiguos (0, O, 1, I)', () => {
    for (let i = 0; i < 20; i++) {
      const c = generarCodigoSeguro();
      expect(c.length).toBe(8);
      expect(/[01OI]/.test(c)).toBe(false);
    }
  });

  test('construirCargaQr usa solo el código cuando la URL no cabe en el QR', () => {
    const larga = 'https://un-dominio-muy-largo-de-prueba.trycloudflare.com/movil.html';
    expect(construirCargaQr('K7M4P9X2', larga)).toBe('K7M4P9X2');
    expect(new TextEncoder().encode(construirCargaQr('K7M4P9X2', 'https://c.app/m')).length).toBeLessThanOrEqual(53);
  });

  test('construirCargaQr y extraerCodigoQr funcionan con URL y con código directo', () => {
    const url = construirCargaQr('K7M4P9X2', 'https://quimera.example/movil.html');
    expect(url).toBe('https://quimera.example/movil.html?c=K7M4P9X2');
    expect(extraerCodigoQr(url)).toBe('K7M4P9X2');

    expect(construirCargaQr('K7M4P9X2', '')).toBe('K7M4P9X2');
    expect(extraerCodigoQr('k7m4-p9x2')).toBe('K7M4P9X2');
    expect(extraerCodigoQr('123')).toBeNull();
  });
});

describe('login FDE de escritorio y vinculación QR real (doble en memoria)', () => {
  beforeEach(() => {
    authFde.configurado = true;
    authFde.cargando = false;
    authFde.usuario = null;
    authFde.codigoActivo = null;
    authFde.segundosRestantes = 0;
    authFde.recienVinculado = false;
    authFde.dispositivosReales = [];
    authFde.error = null;
  });

  afterEach(() => {
    restablecerServicioAuthEscritorio();
  });

  test('rechaza cuentas sin rol FDE con mensaje claro', async () => {
    const doble = crearDobleEscritorio({ rol: 'empresario' });
    configurarServicioAuthEscritorio(doble.servicio);

    const ok = await entrarFdeEscritorio('cliente@negocio.com', 'secreta123');
    expect(ok).toBe(false);
    expect(authFde.usuario).toBeNull();
    expect(authFde.error).toContain('rol de consultor FDE');
  });

  test('genera código, detecta vencimiento, detecta canje y desvincula dispositivo', async () => {
    const doble = crearDobleEscritorio();
    configurarServicioAuthEscritorio(doble.servicio);

    expect(await entrarFdeEscritorio('fde@quimera.example', 'secreta123')).toBe(true);
    const codigo = await generarCodigoQrReal();
    expect(codigo?.length).toBe(8);
    expect(authFde.codigoActivo?.cargaQr).toContain(`?c=${codigo}`);
    expect(authFde.segundosRestantes).toBe(120);

    // Simula vencimiento moviendo expiraMs al pasado
    authFde.codigoActivo!.expiraMs = Date.now() - 1000;
    actualizarCuentaRegresivaQr();
    expect(authFde.segundosRestantes).toBe(0);

    // Genera uno nuevo y detecta el canje
    await generarCodigoQrReal();
    expect(await verificarCanjeCodigo()).toBe(false);

    doble.marcarCanjeado();
    expect(await verificarCanjeCodigo()).toBe(true);
    expect(authFde.recienVinculado).toBe(true);
    expect(authFde.dispositivosReales.length).toBe(1);

    expect(await desvincularDispositivoReal('dev-1')).toBe(true);
    expect(authFde.dispositivosReales.length).toBe(0);

    await cerrarSesionEscritorio();
    expect(authFde.usuario).toBeNull();
  });
});
