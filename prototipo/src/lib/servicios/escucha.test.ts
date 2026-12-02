import { describe, expect, test } from 'bun:test';
import {
  calcularSha256,
  crearBlobDescarga,
  decodificarBase64,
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

describe('servicio Escucha: descarga y decodificación de adjuntos', () => {
  test('preserva bytes binarios PNG (>= 0x80) sin recodificar en UTF-8', async () => {
    const firmaPng = new Uint8Array([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0xff, 0x00, 0xfe]);
    const base64 = btoa(String.fromCharCode(...firmaPng));
    const decodificado = decodificarBase64(base64);
    expect(Array.from(decodificado)).toEqual(Array.from(firmaPng));

    const blob = crearBlobDescarga(decodificado, 'image/png');
    expect(blob.type).toBe('image/png');
    const bytesBlob = new Uint8Array(await blob.arrayBuffer());
    expect(Array.from(bytesBlob)).toEqual(Array.from(firmaPng));
  });

  test('preserva texto UTF-8 con acentos y caracteres no ASCII', async () => {
    const original = '¡Error en año nuevo! ñáéíóú €';
    const utf8 = new TextEncoder().encode(original);
    const base64 = btoa(String.fromCharCode(...utf8));
    const blob = crearBlobDescarga(decodificarBase64(base64), 'text/plain;charset=utf-8');
    expect(await blob.text()).toBe(original);
  });

  test('lanza error claro ante base64 truncado o inválido', () => {
    expect(() => decodificarBase64('%%%no-es-base64%%%')).toThrow('no es válido');
  });

  test('serializa objetos JSON como antes', async () => {
    const blob = crearBlobDescarga({ ok: true });
    expect(blob.type).toStartWith('application/json');
    expect(JSON.parse(await blob.text())).toEqual({ ok: true });
  });
});
