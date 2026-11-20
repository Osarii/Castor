import { describe, expect, test, mock } from 'bun:test';
import {
  validarDatosReportePublico,
  validarAdjuntosPublicos,
  parsearComprobante,
  ETIQUETAS_ESTADO,
  ETIQUETAS_TIPO,
  MAX_ADJUNTOS,
  MAX_BYTES_TOTAL,
  servicioEscuchaPublico,
  configurarClienteEscuchaPublico,
  type AdjuntoPublicoEntrada,
  type DatosReportePublico,
} from './escuchaPublico';

describe('escuchaPublico: validación de datos de entrada', () => {
  test('acepta reporte con datos correctos', () => {
    const valido: DatosReportePublico = {
      kind: 'bug',
      title: 'Fallo al exportar reporte',
      description: 'El botón de exportar se queda colgado indefinidamente.',
      steps: '1. Ir a reportes.\n2. Presionar exportar.',
      expected: 'Descarga del archivo JSON.',
      version: '0.1.0',
      platform: 'macOS 15',
      name: 'Tester',
      email: 'test@ejemplo.com',
      consent: true,
    };
    const res = validarDatosReportePublico(valido);
    expect(res.valido).toBe(true);
    expect(res.error).toBeUndefined();
  });

  test('rechaza título faltante, vacío o mayor a 160 caracteres', () => {
    expect(validarDatosReportePublico({ title: '' }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: '   ' }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'a'.repeat(161) }).valido).toBe(false);
  });

  test('rechaza título o descripción con caracteres de control prohibidos', () => {
    expect(validarDatosReportePublico({ title: 'Título con \x07 sonido', description: 'desc' }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'Título ok', description: 'Desc con \x00 byte nulo' }).valido).toBe(false);
  });

  test('rechaza descripción vacía o mayor a 5000 caracteres', () => {
    expect(validarDatosReportePublico({ title: 'Ok', description: '' }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'Ok', description: 'd'.repeat(5001) }).valido).toBe(false);
  });

  test('valida longitudes opcionales: pasos, resultado, version, plataforma, contacto', () => {
    expect(validarDatosReportePublico({ title: 'T', description: 'D', steps: 's'.repeat(5001) }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'T', description: 'D', expected: 'e'.repeat(3001) }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'T', description: 'D', version: 'v'.repeat(81) }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'T', description: 'D', platform: 'p'.repeat(81) }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'T', description: 'D', name: 'n'.repeat(81) }).valido).toBe(false);
    expect(validarDatosReportePublico({ title: 'T', description: 'D', email: 'e'.repeat(121) }).valido).toBe(false);
  });

  test('rechaza tipo de reporte desconocido', () => {
    // @ts-expect-error tipo no permitido
    expect(validarDatosReportePublico({ title: 'T', description: 'D', kind: 'invalido' }).valido).toBe(false);
  });
});

describe('escuchaPublico: validación de adjuntos', () => {
  test('acepta lista vacía o lista válida de hasta 3 adjuntos', () => {
    expect(validarAdjuntosPublicos([]).valido).toBe(true);

    const adj: AdjuntoPublicoEntrada[] = [
      {
        nombre: 'bitacora.txt',
        mime: 'text/plain',
        datos: 'dGV4dG8=',
        tamano: 100,
      },
      {
        nombre: 'captura.png',
        mime: 'image/png',
        datos: 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=',
        tamano: 68,
      },
    ];
    expect(validarAdjuntosPublicos(adj).valido).toBe(true);
  });

  test('rechaza más de 3 adjuntos', () => {
    const adj: AdjuntoPublicoEntrada[] = [1, 2, 3, 4].map((i) => ({
      nombre: `archivo_${i}.txt`,
      mime: 'text/plain',
      datos: 'dGV4dG8=',
      tamano: 10,
    }));
    const res = validarAdjuntosPublicos(adj);
    expect(res.valido).toBe(false);
    expect(res.error).toContain(`máximo de ${MAX_ADJUNTOS}`);
  });

  test('rechaza adjuntos que excedan 3 MiB en total', () => {
    const adj: AdjuntoPublicoEntrada[] = [
      {
        nombre: 'grande.txt',
        mime: 'text/plain',
        datos: '',
        tamano: MAX_BYTES_TOTAL + 1,
      },
    ];
    const res = validarAdjuntosPublicos(adj);
    expect(res.valido).toBe(false);
    expect(res.error).toContain('excede los 3 MiB');
  });

  test('rechaza MIME no permitido o nombres con separadores de ruta', () => {
    const adjMime: AdjuntoPublicoEntrada[] = [
      {
        nombre: 'ejecutable.exe',
        mime: 'application/x-msdownload',
        datos: 'abc',
        tamano: 10,
      },
    ];
    expect(validarAdjuntosPublicos(adjMime).valido).toBe(false);

    const adjRuta: AdjuntoPublicoEntrada[] = [
      {
        nombre: '../inyeccion.txt',
        mime: 'text/plain',
        datos: 'abc',
        tamano: 10,
      },
    ];
    expect(validarAdjuntosPublicos(adjRuta).valido).toBe(false);
  });
});

describe('escuchaPublico: parseo de comprobantes JSON', () => {
  test('parsea comprobante legítimo de 64 caracteres hex', () => {
    const jsonStr = JSON.stringify({
      id: '87654321-4321-4321-4321-cba987654321',
      tracking_token: 'f'.repeat(64),
    });
    const parsed = parsearComprobante(jsonStr);
    expect(parsed.id).toBe('87654321-4321-4321-4321-cba987654321');
    expect(parsed.tracking_token).toBe('f'.repeat(64));
  });

  test('rechaza comprobante no JSON, mal formado o con token de longitud inválida', () => {
    expect(() => parsearComprobante('{ mal json')).toThrow('no es un archivo JSON válido');
    expect(() => parsearComprobante(JSON.stringify({ id: 'invalido' }))).toThrow('no contiene una referencia y una clave válidas');
    expect(() => parsearComprobante(JSON.stringify({ id: '87654321-4321-4321-4321-cba987654321', tracking_token: '123' }))).toThrow('no contiene una referencia y una clave válidas');
  });
});

describe('escuchaPublico: etiquetas de tipo y estado', () => {
  test('mapea estados y tipos a nombres claros en español', () => {
    expect(ETIQUETAS_ESTADO.nuevo).toBe('Nuevo');
    expect(ETIQUETAS_ESTADO.en_revision).toBe('En revisión');
    expect(ETIQUETAS_ESTADO.resuelto).toBe('Resuelto');
    expect(ETIQUETAS_TIPO.bug).toBe('Error de software');
    expect(ETIQUETAS_TIPO.recomendacion).toBe('Idea o mejora');
    expect(ETIQUETAS_TIPO.experiencia).toBe('Experiencia de uso');
  });
});

describe('escuchaPublico: llamadas a Edge Function y RPC', () => {
  test('enviarReporte valida campos antes de invocar la función', async () => {
    await expect(
      servicioEscuchaPublico.enviarReporte({
        kind: 'bug',
        title: '',
        description: '',
      }),
    ).rejects.toThrow('El título del reporte es obligatorio');
  });

  test('consultarSeguimiento valida formato de ID y clave antes de llamar a RPC', async () => {
    await expect(servicioEscuchaPublico.consultarSeguimiento('id-invalido', '1234567890123456')).rejects.toThrow('UUID válido');
    await expect(servicioEscuchaPublico.consultarSeguimiento('12345678-1234-1234-1234-123456789abc', 'corta')).rejects.toThrow('clave privada');
  });

  test('enviarReporte invoca Edge Function y devuelve comprobante', async () => {
    const idPrueba = '12345678-1234-1234-1234-123456789abc';
    const tokenPrueba = 'e'.repeat(64);

    const mockDb = {
      functions: {
        invoke: mock(async () => ({
          data: { id: idPrueba, tracking_token: tokenPrueba },
          error: null,
        })),
      },
    };

    configurarClienteEscuchaPublico(mockDb);
    try {
      const res = await servicioEscuchaPublico.enviarReporte({
        kind: 'bug',
        title: 'Error de prueba',
        description: 'Descripción válida de prueba.',
      });
      expect(res.id).toBe(idPrueba);
      expect(res.tracking_token).toBe(tokenPrueba);
    } finally {
      configurarClienteEscuchaPublico(null);
    }
  });

  test('consultarSeguimiento procesa la respuesta devuelta por la función RPC', async () => {
    const idPrueba = '12345678-1234-1234-1234-123456789abc';
    const clavePrueba = 'a'.repeat(64);

    const mockDb = {
      rpc: mock(async () => ({
        data: [
          {
            id: idPrueba,
            title: 'Reporte de prueba',
            kind: 'bug',
            status: 'nuevo',
            history: [{ status: 'nuevo', at: '2026-11-20T12:00:00Z' }],
            creado: '2026-11-20T12:00:00Z',
            actualizado: '2026-11-20T12:00:00Z',
          },
        ],
        error: null,
      })),
    };

    configurarClienteEscuchaPublico(mockDb);
    try {
      const res = await servicioEscuchaPublico.consultarSeguimiento(idPrueba, clavePrueba);
      expect(res.id).toBe(idPrueba);
      expect(res.title).toBe('Reporte de prueba');
      expect(res.status).toBe('nuevo');
      expect(res.history).toHaveLength(1);
    } finally {
      configurarClienteEscuchaPublico(null);
    }
  });
});
