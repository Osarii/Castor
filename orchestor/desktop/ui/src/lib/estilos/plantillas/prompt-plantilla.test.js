import { describe, expect, test } from 'bun:test';
import { generarPromptPlantilla } from './prompt-plantilla.js';

const manifiesto = {
  nombre: 'Portafolio',
  version: 1,
  campos: { titulo: { descripcion: 'Título principal', max: 80 }, resumen: { descripcion: '', max: 500 } },
};

describe('generarPromptPlantilla', () => {
  test('pide solo JSON con las claves y límites del manifiesto', () => {
    const p = generarPromptPlantilla(manifiesto);
    expect(p).toContain('[PLANTILLA: PORTAFOLIO]');
    expect(p).toContain('"titulo": "Título principal (máx. 80 caracteres)"');
    expect(p).toContain('"resumen": "texto (máx. 500 caracteres)"');
    expect(p).toContain('No escribas HTML');
  });

  test('añade la directiva del pack cuando se entrega', () => {
    expect(generarPromptPlantilla(manifiesto, '[DIRECCIÓN VISUAL OBLIGATORIA: X]')).toContain('DIRECCIÓN VISUAL');
  });

  test('rechaza un manifiesto inválido', () => {
    expect(() => generarPromptPlantilla(null)).toThrow();
  });
});
