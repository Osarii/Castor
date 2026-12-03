import { expect, test } from 'bun:test';
import { leerAgenteTraza } from './trazaAgente';

test('normaliza proveedores, roles y espacios del título', () => {
  expect(leerAgenteTraza('codex · implementer')).toEqual({ nombre: 'Codex', rol: 'implementador' });
  expect(leerAgenteTraza('  CLAUDE\t· SUPERVISOR  ')).toEqual({ nombre: 'Claude', rol: 'supervisor' });
  expect(leerAgenteTraza('claude·auditor')).toEqual({ nombre: 'Claude', rol: 'auditor' });
  expect(leerAgenteTraza('agy · verificador')).toEqual({ nombre: 'Antigravity', rol: 'verificador' });
  expect(leerAgenteTraza('antigravity · ejecutor')).toEqual({ nombre: 'Antigravity', rol: 'ejecutor' });
});

test('conserva el agente reconocido cuando el rol es desconocido', () => {
  expect(leerAgenteTraza('codex · coordinador')).toEqual({ nombre: 'Codex', rol: undefined });
  expect(leerAgenteTraza('claude · constructor')).toEqual({ nombre: 'Claude', rol: undefined });
});

test('omite etiquetas de títulos sin atribución reconocible', () => {
  for (const titulo of [null, undefined, '', ' ', 'Lectura', 'otro · auditor', 'constructor · auditor',
    '· auditor', 'codex ·', 'codex', 'codex - auditor', 'codex · auditor · nota']) {
    expect(leerAgenteTraza(titulo)).toBeUndefined();
  }
});
