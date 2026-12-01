import { expect, test } from 'bun:test';
import { resumenSeguridad, type InformeSeguridad } from './seguridad';
test('seguridad no presenta falta de OSV como éxito y prioriza bloqueos', () => {
  const i: InformeSeguridad = { base: 'a'.repeat(40), paquetes: [], hallazgos: [] };
  expect(resumenSeguridad(i)).toContain('No garantiza');
  i.hallazgos.push({ nivel: 'revisar', mensaje: 'Sin red', archivo: null, linea: null });
  expect(resumenSeguridad(i)).toStartWith('Revisar:');
  i.hallazgos.push({ nivel: 'rompe', mensaje: 'Secreto', archivo: 'a.txt', linea: 3 });
  expect(resumenSeguridad(i)).toStartWith('Rompe:');
});
