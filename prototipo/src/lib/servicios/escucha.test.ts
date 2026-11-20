import { describe, expect, test } from 'bun:test';
import {
  calcularSha256,
  ETIQUETAS_ESTADO,
  ETIQUETAS_TIPO,
  generarClave,
  parsearComprobante,
  prepararPropuestaMision,
  validarAdjuntos,
  type AdjuntoEscucha,
} from './escucha';

describe('servicio Escucha: claves de seguimiento y seguridad', () => {
  test('genera clave de 64 hex y su hash SHA-256 consistente', async () => {
    const clave = await generarClave();
    expect(clave.token).toHaveLength(64);
    expect(clave.hash).toHaveLength(64);
    const hashEsperado = await calcularSha256(clave.token);
    expect(clave.hash).toBe(hashEsperado);
  });

  test('parsea comprobante JSON válido', () => {
    const valido = JSON.stringify({
      id: '12345678-1234-1234-1234-123456789abc',
      tracking_token: 'a'.repeat(64),
    });
    const parsed = parsearComprobante(valido);
    expect(parsed.id).toBe('12345678-1234-1234-1234-123456789abc');
    expect(parsed.tracking_token).toBe('a'.repeat(64));
  });

  test('rechaza comprobante malformado o con datos inválidos', () => {
    expect(() => parsearComprobante('no-json')).toThrow('no es un archivo JSON válido');
    expect(() => parsearComprobante(JSON.stringify({ id: 'invalido' }))).toThrow(
      'no contiene una referencia y una clave válidas',
    );
    expect(() =>
      parsearComprobante(JSON.stringify({ id: '12345678-1234-1234-1234-123456789abc', tracking_token: 'corto' })),
    ).toThrow('no contiene una referencia y una clave válidas');
    expect(() => parsearComprobante('x'.repeat(5000))).toThrow('demasiado grande');
  });
});

describe('servicio Escucha: validación de adjuntos', () => {
  test('valida adjuntos dentro de límites', async () => {
    const adj: AdjuntoEscucha[] = [
      {
        id: '12345678-1234-1234-1234-123456789abc',
        nombre: 'bitacora.log',
        mime: 'text/plain',
        datos: 'dGV4dG8=',
        tamano: 5,
      },
    ];
    const validados = await validarAdjuntos(adj);
    expect(validados).toHaveLength(1);
    expect(validados[0].nombre).toBe('bitacora.log');
  });

  test('rechaza más de tres adjuntos', async () => {
    const adj: AdjuntoEscucha[] = [1, 2, 3, 4].map((n) => ({
      id: `12345678-1234-1234-1234-123456789ab${n}`,
      nombre: `f${n}.txt`,
      mime: 'text/plain',
      datos: 'dGV4dG8=',
      tamano: 5,
    }));
    await expect(validarAdjuntos(adj)).rejects.toThrow('máximo de tres adjuntos');
  });

  test('rechaza adjuntos que superan 3 MiB en total', async () => {
    const adj: AdjuntoEscucha[] = [
      {
        id: '12345678-1234-1234-1234-123456789abc',
        nombre: 'enorme.txt',
        mime: 'text/plain',
        datos: '',
        tamano: 4 * 1024 * 1024,
      },
    ];
    await expect(validarAdjuntos(adj)).rejects.toThrow('no deben exceder 3 MiB');
  });

  test('rechaza tipos de archivo no permitidos', async () => {
    const adj: AdjuntoEscucha[] = [
      {
        id: '12345678-1234-1234-1234-123456789abc',
        nombre: 'ejecutable.exe',
        mime: 'application/x-msdownload',
        datos: 'dGV4dG8=',
        tamano: 10,
      },
    ];
    await expect(validarAdjuntos(adj)).rejects.toThrow('Tipo de archivo no admitido');
  });

  test('rechaza nombres con rutas relativas', async () => {
    const adj: AdjuntoEscucha[] = [
      {
        id: '12345678-1234-1234-1234-123456789abc',
        nombre: '../archivo.txt',
        mime: 'text/plain',
        datos: 'dGV4dG8=',
        tamano: 10,
      },
    ];
    await expect(validarAdjuntos(adj)).rejects.toThrow('caracteres inválidos');
  });
});

describe('servicio Escucha: preparación de misiones Fiber', () => {
  test('construye la propuesta formal de misión con los datos correctos', async () => {
    const propuesta = await prepararPropuestaMision(
      '12345678-1234-1234-1234-123456789abc',
      'Cierre al abrir catálogo',
      'Corregir desbordamiento en lista de productos.',
      'El catálogo carga 50 productos sin congelarse.',
    );
    expect(propuesta.schema).toBe('castor.crm.mission.v1');
    expect(propuesta.report_id).toBe('12345678-1234-1234-1234-123456789abc');
    expect(propuesta.title).toBe('Cierre al abrir catálogo');
    expect(propuesta.requires_review).toBe(true);
  });

  test('valida longitudes de objetivo y criterios', async () => {
    await expect(
      prepararPropuestaMision('12345678-1234-1234-1234-123456789abc', 'Título', '', 'Criterios'),
    ).rejects.toThrow('El objetivo debe tener entre 1 y 5000');
    await expect(
      prepararPropuestaMision('12345678-1234-1234-1234-123456789abc', 'Título', 'Objetivo', ''),
    ).rejects.toThrow('Los criterios deben tener entre 1 y 3000');
  });
});

describe('servicio Escucha: diccionarios y etiquetas', () => {
  test('mapea estados y tipos a nombres claros en español', () => {
    expect(ETIQUETAS_ESTADO.nuevo).toBe('Nuevo');
    expect(ETIQUETAS_ESTADO.resuelto).toBe('Resuelto');
    expect(ETIQUETAS_TIPO.bug).toBe('Error de software');
    expect(ETIQUETAS_TIPO.recomendacion).toBe('Idea o mejora');
  });
});
