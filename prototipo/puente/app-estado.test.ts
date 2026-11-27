// Pruebas unitarias para la lógica de lanzamiento en el estado de la app Quimera.
import { describe, expect, test } from 'bun:test';
import type { OrigenLanzamientoDb } from '../src/movil/datos/tipos';

function determinarOrigenLanzamiento(
  empresarioId: string,
  fdeId: string | null
): OrigenLanzamientoDb {
  return fdeId && empresarioId === fdeId ? 'proyecto_propio' : 'trabajo';
}

function validarObjetivoLanzamiento(objetivo: string): { ok: boolean; error?: string; limpio?: string } {
  const limpio = (objetivo ?? '').trim();
  if (limpio.length < 1) {
    return { ok: false, error: 'Escribe un objetivo para la misión (mínimo 1 carácter).' };
  }
  if (limpio.length > 1200) {
    return { ok: false, error: 'El objetivo no puede superar los 1200 caracteres.' };
  }
  return { ok: true, limpio };
}

describe('puente/app-estado (lanzamientos de la app)', () => {
  test('determina origen proyecto_propio si empresario_id == fde_id, si no trabajo', () => {
    expect(determinarOrigenLanzamiento('usr-1', 'usr-1')).toBe('proyecto_propio');
    expect(determinarOrigenLanzamiento('emp-2', 'fde-3')).toBe('trabajo');
    expect(determinarOrigenLanzamiento('emp-2', null)).toBe('trabajo');
  });

  test('valida longitud del objetivo entre 1 y 1200 caracteres', () => {
    expect(validarObjetivoLanzamiento('').ok).toBe(false);
    expect(validarObjetivoLanzamiento('   ').ok).toBe(false);
    expect(validarObjetivoLanzamiento('a').ok).toBe(true);

    const exacto1200 = 'x'.repeat(1200);
    expect(validarObjetivoLanzamiento(exacto1200).ok).toBe(true);

    const exceso = 'x'.repeat(1201);
    expect(validarObjetivoLanzamiento(exceso).ok).toBe(false);
  });
});
