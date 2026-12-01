import { describe, expect, test } from 'bun:test';
import { agruparArchivos, filtrarArchivos, relacionesArchivo, type Indice } from './directorio';
const indice: Indice = {
  commit: 'a'.repeat(40), archivos: ['src/Panel.svelte', 'src/valor.ts', 'ajeno.py'],
  relaciones: [{ desde: 'src/Panel.svelte', hacia: 'src/valor.ts', tipo: 'import' }],
  parcial: false, omitidos: 0, sin_resolver: 0,
};
describe('directorio inteligente', () => {
  test('filtra las rutas y muestra relaciones en ambas direcciones', () => {
    expect(filtrarArchivos(indice, ' PANEL ')).toEqual(['src/Panel.svelte']);
    expect(relacionesArchivo(indice, 'src/Panel.svelte')).toEqual(indice.relaciones);
    expect(relacionesArchivo(indice, 'src/valor.ts')).toEqual(indice.relaciones);
    expect(relacionesArchivo(indice, 'ajeno.py')).toEqual([]);
    expect(filtrarArchivos(indice, 'sin coincidencia')).toEqual([]);
    expect(agruparArchivos(indice.archivos)).toEqual([
      { carpeta: 'src', rutas: ['src/Panel.svelte', 'src/valor.ts'] },
      { carpeta: '', rutas: ['ajeno.py'] },
    ]);
  });
});
