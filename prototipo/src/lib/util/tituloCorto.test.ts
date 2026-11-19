import { describe, expect, test } from 'bun:test';
import { tituloCorto } from './tituloCorto';

describe('tituloCorto', () => {
  test('devuelve vacío para cadenas vacías o solo espacios', () => {
    expect(tituloCorto('')).toBe('');
    expect(tituloCorto('   \n\t  ')).toBe('');
  });

  test('mantiene un texto corto sin agregar puntos suspensivos y capitaliza la primera letra', () => {
    expect(tituloCorto('control de inventario diario')).toBe('Control de inventario diario');
  });

  test('quita muletillas iniciales encadenadas y corta en límite de palabra sin partir palabras', () => {
    const entrada =
      'Hola, buenas, el problema es el siguiente tengo local pero tengo problemas con las facturas de proveedores todos los meses';
    const res = tituloCorto(entrada);
    expect(res.length).toBeLessThanOrEqual(60);
    expect(res.endsWith('…')).toBe(true);
    expect(res.startsWith('Tengo local')).toBe(true);
    // Verifica que la última palabra antes de «…» exista completa en el texto original
    const sinPuntos = res.slice(0, -1);
    const ultimaPalabra = sinPuntos.split(' ').pop() ?? '';
    expect(entrada.toLowerCase().split(/\s+/)).toContain(ultimaPalabra.toLowerCase());
  });

  test('toma solo la primera frase cuando hay puntuación', () => {
    const res = tituloCorto('Falla el cierre de caja. Además quiero revisar los turnos del personal.');
    expect(res).toBe('Falla el cierre de caja');
    expect(res.endsWith('…')).toBe(false);
  });

  test('limpia comillas envolventes y saltos de línea', () => {
    const res = tituloCorto('  «Hola,\n\n  necesito ordenar\tlos pedidos del almacén»  ');
    expect(res).toBe('Necesito ordenar los pedidos del almacén');
  });

  test('nunca corta a media palabra en textos largos sin puntuación', () => {
    const entrada =
      'El problema es el siguiente tengo local pero tengo problemas con las facturas y cobranzas pendientes';
    const res = tituloCorto(entrada, 45);
    expect(res.length).toBeLessThanOrEqual(45);
    expect(res.endsWith('…')).toBe(true);
    expect(res).not.toContain('fac…');
    const palabrasEntrada = entrada.toLowerCase().split(/\s+/);
    const palabrasResultado = res.slice(0, -1).toLowerCase().split(/\s+/);
    for (const p of palabrasResultado) {
      expect(palabrasEntrada).toContain(p);
    }
  });
});
