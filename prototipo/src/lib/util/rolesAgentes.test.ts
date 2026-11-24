import { describe, expect, test } from 'bun:test';
import { AGENTES, ROLES_POR_DEFECTO, auditorIndependiente } from './rolesAgentes';

describe('roles de agentes', () => {
  test('por omisión el auditor ya es independiente', () => {
    expect(auditorIndependiente(ROLES_POR_DEFECTO.implementador, ROLES_POR_DEFECTO.auditor)).toBe('claude');
  });
  test('nunca devuelve al implementador como auditor', () => {
    for (const imp of AGENTES) for (const aud of AGENTES) expect(auditorIndependiente(imp, aud)).not.toBe(imp);
  });
  test('respeta la elección cuando ya es independiente', () => {
    expect(auditorIndependiente('claude', 'antigravity')).toBe('antigravity');
    expect(auditorIndependiente('claude', 'claude')).toBe('codex');
  });
});
