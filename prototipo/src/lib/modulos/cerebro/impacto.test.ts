import { expect, test } from 'bun:test';
import { nombreCambio, resumenImpacto, type InformeImpacto } from './impacto';
test('el resumen prioriza borrados en uso y no promete compatibilidad', () => {
  const informe: InformeImpacto = { base: 'a'.repeat(40), archivos_antes: 1, archivos_despues: 1, referencias_sin_resolver: 0, cambios: [], hallazgos: [], limitaciones: [] };
  expect(resumenImpacto(informe)).toBe('Sin borrados ni cambios de firma identificados.');
  informe.hallazgos = [{ nivel: 'revisar', mensaje: 'Parcial', archivo: null, linea: null }];
  expect(resumenImpacto(informe)).toStartWith('Revisar:');
  informe.hallazgos.push({ nivel: 'rompe', mensaje: 'Borrado en uso', archivo: 'a.ts', linea: 1 });
  expect(resumenImpacto(informe)).toStartWith('Rompe:');
  expect(nombreCambio({ archivo: 'a.ts', simbolo: null, tipo: 'archivo_borrado', usuarios: [], nivel: 'bien' })).toBe('Archivo borrado');
});
