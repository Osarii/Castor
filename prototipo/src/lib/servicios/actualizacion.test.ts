import { describe, expect, test, mock } from 'bun:test';
import {
  ServicioActualizacion,
  type ActualizacionTauri,
  type ClienteUpdater,
  type EstadoActualizacion,
  type EventoDescarga,
} from './actualizacion';

describe('ServicioActualizacion', () => {
  test('inicia en fase inactiva', () => {
    const servicio = new ServicioActualizacion();
    expect(servicio.obtenerEstado().fase).toBe('inactivo');
  });

  test('notifica que está al día si check() retorna null', async () => {
    const mockCliente: ClienteUpdater = {
      check: mock(async () => null),
      relaunch: mock(async () => {}),
    };

    const servicio = new ServicioActualizacion(mockCliente);
    const estados: string[] = [];
    servicio.suscribir((e) => estados.push(e.fase));

    const res = await servicio.buscarActualizacion();
    expect(res.fase).toBe('al_dia');
    expect(mockCliente.check).toHaveBeenCalledTimes(1);
    expect(estados).toContain('buscando');
    expect(estados).toContain('al_dia');
  });

  test('notifica versión disponible sin descargarla automáticamente', async () => {
    const fakeUpdate: ActualizacionTauri = {
      version: '0.1.1',
      currentVersion: '0.1.0',
      date: '2026-11-22',
      body: 'Novedades de la versión 0.1.1',
      downloadAndInstall: mock(async () => {}),
    };

    const mockCliente: ClienteUpdater = {
      check: mock(async () => fakeUpdate),
      relaunch: mock(async () => {}),
    };

    const servicio = new ServicioActualizacion(mockCliente);
    const res = await servicio.buscarActualizacion();

    expect(res.fase).toBe('disponible');
    expect(res.disponible?.version).toBe('0.1.1');
    expect(res.disponible?.notas).toBe('Novedades de la versión 0.1.1');
    // Aseguramos que NO se llamó a downloadAndInstall durante la búsqueda
    expect(fakeUpdate.downloadAndInstall).toHaveBeenCalledTimes(0);
  });

  test('gestiona progreso de descarga, instalación y reinicio', async () => {
    let cbProgreso: ((e: EventoDescarga) => void) | undefined;

    const fakeUpdate: ActualizacionTauri = {
      version: '0.1.2',
      currentVersion: '0.1.0',
      downloadAndInstall: mock(async (onProgress) => {
        cbProgreso = onProgress;
        if (cbProgreso) {
          cbProgreso({ event: 'Started', data: { contentLength: 1000 } });
          cbProgreso({ event: 'Progress', data: { chunkLength: 500 } });
          cbProgreso({ event: 'Progress', data: { chunkLength: 500 } });
          cbProgreso({ event: 'Finished' });
        }
      }),
    };

    const mockCliente: ClienteUpdater = {
      check: mock(async () => fakeUpdate),
      relaunch: mock(async () => {}),
    };

    const servicio = new ServicioActualizacion(mockCliente);
    await servicio.buscarActualizacion();

    const estados: EstadoActualizacion[] = [];
    servicio.suscribir((e) => estados.push({ ...e }));

    await servicio.descargarEInstalar();

    expect(fakeUpdate.downloadAndInstall).toHaveBeenCalledTimes(1);
    expect(mockCliente.relaunch).toHaveBeenCalledTimes(1);

    const fases = estados.map((e) => e.fase);
    expect(fases).toContain('descargando');
    expect(fases).toContain('instalando');

    // Comprobamos que el cálculo de porcentaje llegó al 100%
    const estadosDescarga = estados.filter((e) => e.fase === 'descargando' && e.progreso);
    const ultimoProgreso = estadosDescarga[estadosDescarga.length - 1]?.progreso;
    expect(ultimoProgreso?.porcentaje).toBe(100);
    expect(ultimoProgreso?.bytesDescargados).toBe(1000);
  });

  test('captura error real en la búsqueda y deja usar la app', async () => {
    const mockCliente: ClienteUpdater = {
      check: mock(async () => {
        throw new Error('Error de red: no se pudo alcanzar GitHub Releases');
      }),
      relaunch: mock(async () => {}),
    };

    const servicio = new ServicioActualizacion(mockCliente);
    const res = await servicio.buscarActualizacion();

    expect(res.fase).toBe('error');
    expect(res.error).toContain('Error de red');
    expect(servicio.obtenerEstado().fase).toBe('error');

    // Descartar aviso para continuar trabajando
    servicio.descartarAviso();
    expect(servicio.obtenerEstado().fase).toBe('inactivo');
  });

  test('captura error real durante la descarga e instalación', async () => {
    const fakeUpdate: ActualizacionTauri = {
      version: '0.2.0',
      downloadAndInstall: mock(async () => {
        throw new Error('Firma de paquete inválida o archivo corrupto');
      }),
    };

    const mockCliente: ClienteUpdater = {
      check: mock(async () => fakeUpdate),
      relaunch: mock(async () => {}),
    };

    const servicio = new ServicioActualizacion(mockCliente);
    await servicio.buscarActualizacion();

    await expect(servicio.descargarEInstalar()).rejects.toThrow('Firma de paquete inválida');
    expect(servicio.obtenerEstado().fase).toBe('error');
    expect(servicio.obtenerEstado().error).toContain('Firma de paquete inválida');
  });
  test('sin versión para esta plataforma no se muestra como error', async () => {
    const servicio = new ServicioActualizacion({
      check: async () => { throw new Error('None of the fallback platforms `["darwin-x86_64"]` were found in the response `platforms` object'); },
      relaunch: async () => {},
    });
    const estado = await servicio.buscarActualizacion();
    expect(estado.fase).toBe('sin_version');
  });
});
