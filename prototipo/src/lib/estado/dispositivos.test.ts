import { beforeEach, describe, expect, test } from 'bun:test';
import { reiniciarDispositivosEjemplo } from '$lib/servicios/ejemplo';
import { generarMatrizQr } from '$lib/util/qr';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  cargarDispositivos,
  celularesVinculados,
  desconectarEscritorio,
  descontarSegundoQr,
  desvincularEquipo,
  dispositivos,
  generarQrVinculacion,
  reconectarEscritorio,
  simularEscaneoQr,
} = await import('./dispositivos.svelte');

describe('vinculación por QR y estado de dispositivos', () => {
  beforeEach(async () => {
    reiniciarDispositivosEjemplo();
    dispositivos.lista = [];
    dispositivos.plegados = [];
    dispositivos.escritorioConectado = true;
    dispositivos.codigoQr = null;
    dispositivos.segundosRestantes = 0;
    dispositivos.vinculando = false;
    dispositivos.recienVinculado = null;
    dispositivos.error = null;
    await cargarDispositivos();
  });

  test('generarQrVinculacion crea un código de un solo uso con cuenta regresiva', async () => {
    const qr = await generarQrVinculacion();
    expect(qr).not.toBeNull();
    expect(qr?.codigo.startsWith('CASTOR-')).toBe(true);
    expect(qr?.cargaQr).toBe(`castor://vincular/${qr?.codigo}`);
    expect(dispositivos.segundosRestantes).toBe(120);

    descontarSegundoQr();
    expect(dispositivos.segundosRestantes).toBe(119);
  });

  test('simularEscaneoQr vincula el celular, marca Conectado y consume el código', async () => {
    desconectarEscritorio();
    expect(dispositivos.escritorioConectado).toBe(false);

    await generarQrVinculacion();
    const movil = await simularEscaneoQr('Celular de prueba');
    expect(movil).not.toBeNull();
    expect(movil?.sistema).toBe('movil');
    expect(movil?.nombre).toBe('Celular de prueba');
    expect(dispositivos.escritorioConectado).toBe(true);
    expect(dispositivos.recienVinculado?.id).toBe(movil?.id);
    expect(dispositivos.codigoQr).toBeNull();
    expect(celularesVinculados().length).toBe(1);
  });

  test('simularEscaneoQr rechaza un código vencido', async () => {
    await generarQrVinculacion();
    dispositivos.segundosRestantes = 0;

    const res = await simularEscaneoQr('Celular');
    expect(res).toBeNull();
    expect(dispositivos.error).toContain('venció');
  });

  test('desvincularEquipo elimina un celular vinculado pero protege el equipo actual', async () => {
    await generarQrVinculacion();
    const movil = await simularEscaneoQr('iPhone de Ana');
    expect(movil).not.toBeNull();

    const okMovil = await desvincularEquipo(movil!.id);
    expect(okMovil).toBe(true);
    expect(celularesVinculados().length).toBe(0);

    const actual = dispositivos.lista.find((d) => d.actual);
    expect(actual).toBeDefined();
    const okActual = await desvincularEquipo(actual!.id);
    expect(okActual).toBe(false);
    expect(dispositivos.error).toContain('No puedes desvincular');
  });

  test('desconectarEscritorio y reconectarEscritorio alternan el modo solo lectura', () => {
    desconectarEscritorio();
    expect(dispositivos.escritorioConectado).toBe(false);
    reconectarEscritorio();
    expect(dispositivos.escritorioConectado).toBe(true);
  });
});

describe('generador local de QR (sin red)', () => {
  test('generarMatrizQr produce una matriz 29×29 determinista con patrones de búsqueda', () => {
    const m1 = generarMatrizQr('castor://vincular/CASTOR-842-K9P');
    const m2 = generarMatrizQr('castor://vincular/CASTOR-842-K9P');

    expect(m1.length).toBe(29);
    expect(m1[0].length).toBe(29);
    expect(m1).toEqual(m2);
    // Centro de los 3 patrones de búsqueda (3,3), (3,25), (25,3)
    expect(m1[3][3]).toBe(true);
    expect(m1[3][25]).toBe(true);
    expect(m1[25][3]).toBe(true);
    // Anillo blanco alrededor del centro del patrón superior izquierdo
    expect(m1[1][1]).toBe(false);
  });
});
