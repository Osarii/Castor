import { describe, expect, test, mock } from 'bun:test';
import {
  esTauri,
  extraerMensajeError,
  llamarComando,
  estadoServicios,
  listarProyectos,
  listarMisiones,
  detalleMision,
  validarManifiesto,
  crearMision,
  cancelarMision,
  configurarPuenteCastor,
  obtenerConfiguracion,
  guardarConfiguracionOllama,
  probarConexionOllama,
} from './api.js';

describe('Adaptador UI (Tauri + Web HTTP)', () => {
  test('detecta entorno no-Tauri en el navegador estándar', () => {
    expect(esTauri()).toBe(false);
  });

  test('extraerMensajeError maneja strings, objetos con mensaje, y fallos genéricos', () => {
    expect(extraerMensajeError('Error simple')).toBe('Error simple');
    expect(extraerMensajeError({ mensaje: 'Mensaje de error tipado' })).toBe('Mensaje de error tipado');
    expect(extraerMensajeError({ message: 'Error en JS standard' })).toBe('Error en JS standard');
    expect(extraerMensajeError(null)).toContain('Error desconocido');
  });

  test('en modo web ejecuta llamadas POST a /api/:comando con body JSON', async () => {
    const fetchMock = mock(async (url, opts) => {
      expect(url).toBe('/api/estado_servicios');
      expect(opts.method).toBe('POST');
      expect(opts.headers['Content-Type']).toBe('application/json');
      return {
        ok: true,
        json: async () => ({
          motor: { estado: 'ok' },
          castor: { estado: 'ok' },
          pc: { accesible: true },
        }),
      };
    });

    globalThis.fetch = fetchMock;

    const res = await estadoServicios();
    expect(res.motor.estado).toBe('ok');
    expect(fetchMock).toHaveBeenCalled();
  });

  test('propaga errores de respuesta HTTP en modo web', async () => {
    globalThis.fetch = mock(async () => ({
      ok: false,
      status: 401,
      json: async () => ({ codigo: 'no_autorizado', mensaje: 'Se requiere token' }),
    }));

    expect(listarProyectos()).rejects.toThrow('Se requiere token');
  });

  test('el 401 web anuncia que se requiere acceso', async () => {
    const previous = globalThis.window;
    const windowMock = new EventTarget();
    globalThis.window = windowMock;
    let avisos = 0;
    windowMock.addEventListener('weir:unauthorized', () => avisos++);
    globalThis.fetch = mock(async () => ({ ok: false, status: 401, json: async () => ({ mensaje: 'Acceso requerido' }) }));
    try {
      await expect(listarProyectos()).rejects.toThrow('Acceso requerido');
      expect(avisos).toBe(1);
    } finally {
      globalThis.window = previous;
    }
  });

  test('funciones de comandos preparan los argumentos correctos', async () => {
    let llamadas = [];
    globalThis.fetch = mock(async (url, opts) => {
      llamadas.push({ url, body: JSON.parse(opts.body) });
      return { ok: true, json: async () => ({ ok: true }) };
    });

    await listarMisiones('proy-1');
    await detalleMision('mis-1');
    await validarManifiesto('{}');
    await crearMision('{"id":"test"}');
    await cancelarMision('mis-1');
    await configurarPuenteCastor(true);
    await obtenerConfiguracion();
    await guardarConfiguracionOllama('http://100.64.0.1:11434');
    await probarConexionOllama('http://100.64.0.1:11434');

    expect(llamadas).toEqual([
      { url: '/api/listar_misiones', body: { proyecto: 'proy-1' } },
      { url: '/api/detalle_mision', body: { id: 'mis-1' } },
      { url: '/api/validar_manifiesto', body: { manifiesto: '{}' } },
      { url: '/api/crear_mision', body: { manifiesto: '{"id":"test"}' } },
      { url: '/api/cancelar_mision', body: { id: 'mis-1' } },
      { url: '/api/configurar_puente_castor', body: { activo: true } },
      { url: '/api/obtener_configuracion', body: {} },
      { url: '/api/guardar_configuracion_ollama', body: { url: 'http://100.64.0.1:11434' } },
      { url: '/api/probar_conexion_ollama', body: { url: 'http://100.64.0.1:11434' } },
    ]);
  });
});

test('objetivos envía acción y datos al motor sin decidir resultados en el cliente', async () => {
  const { objetivos } = await import('./api.js');
  const anterior = globalThis.fetch;
  try {
    globalThis.fetch = mock(async (url, opts) => {
      expect(url).toBe('/api/objetivos');
      expect(opts.method).toBe('POST');
      expect(opts.credentials).toBe('same-origin');
      expect(JSON.parse(opts.body)).toEqual({ accion: 'aprobar_tarea', datos: { id: 'objetivo', tarea: 'a' } });
      return { ok: true, json: async () => ({ id: 'objetivo', pausado: true }) };
    });
    expect((await objetivos('aprobar_tarea', { id: 'objetivo', tarea: 'a' })).pausado).toBe(true);
  } finally { globalThis.fetch = anterior; }
});
