import { describe, expect, test } from 'bun:test';
import {
  AGENTES,
  ROLES_POR_DEFECTO,
  aplicarRolesAManifiesto,
  auditorIndependiente,
  crearConfigRolesPorDefecto,
  normalizarConfigModelo,
  validarConfigModelo,
  validarConfigRolesMision,
  validarNombreModelo,
} from './rolesAgentes';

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

  test('crea valores por defecto sensatos y válidos', () => {
    const def = crearConfigRolesPorDefecto();
    expect(def.supervisor.agente).toBe('claude');
    expect(def.implementador.agente).toBe('codex');
    expect(def.auditor.agente).toBe('claude');
    expect(def.supervisor.esfuerzo).toBe('medium');
    expect(def.implementador.esfuerzo).toBe('high');
    expect(def.auditor.esfuerzo).toBe('high');
    expect(validarConfigRolesMision(def).ok).toBe(true);
  });

  test('valida nombres de modelo con las mismas reglas estrictas del motor', () => {
    expect(validarNombreModelo('claude-sonnet-4-6')).toBe(true);
    expect(validarNombreModelo('gpt-5.4')).toBe(true);
    expect(validarNombreModelo('gemini:3.1_pro')).toBe(true);
    expect(validarNombreModelo('')).toBe(false);
    expect(validarNombreModelo('--evil')).toBe(false);
    expect(validarNombreModelo('modelo con espacio')).toBe(false);
    expect(validarNombreModelo('a'.repeat(65))).toBe(false);
  });

  test('valida ConfigModelo y rechaza esfuerzo o modelo inválidos', () => {
    expect(validarConfigModelo(undefined).ok).toBe(true);
    expect(validarConfigModelo({ modelo: 'gpt-5.4', esfuerzo: 'high' }).ok).toBe(true);
    expect(validarConfigModelo({ modelo: '--flag' }).ok).toBe(false);
    expect(validarConfigModelo({ esfuerzo: 'turbo' }).ok).toBe(false);
  });

  test('normalizarConfigModelo omite campos vacíos', () => {
    expect(normalizarConfigModelo({ modelo: '   ', esfuerzo: '' })).toBeUndefined();
    expect(normalizarConfigModelo({ modelo: ' gpt-5.4 ', esfuerzo: '' })).toEqual({ modelo: 'gpt-5.4' });
    expect(normalizarConfigModelo({ modelo: '', esfuerzo: 'xhigh' })).toEqual({ esfuerzo: 'xhigh' });
  });

  test('aplicarRolesAManifiesto inyecta supervisor, auditor, implementador y ConfigModelo por rol', () => {
    const base = {
      schema: 'orchestor.mission/v1',
      project: { id: 'p1', repo: '/tmp/repo', base_commit: 'a'.repeat(40) },
      objective: 'Hacer algo',
      authorized_files: ['src/a.ts'],
      assignments: [{ id: 'principal', agent: 'codex', write_scope: ['src/a.ts'] }],
    };
    const roles = crearConfigRolesPorDefecto();
    roles.supervisor = { agente: 'claude', modelo: 'claude-opus-4-6', esfuerzo: 'max' };
    roles.implementador = { agente: 'antigravity', modelo: 'gemini-3.1-pro', esfuerzo: 'high' };
    roles.auditor = { agente: 'antigravity', modelo: '', esfuerzo: 'medium' };

    const res = aplicarRolesAManifiesto(base, roles);
    expect(res.supervisor).toBe('claude');
    expect(res.auditor).toBe('claude'); // independencia forzada
    expect(res.supervisor_config).toEqual({ modelo: 'claude-opus-4-6', esfuerzo: 'max' });
    expect(res.auditor_config).toEqual({ esfuerzo: 'medium' });
    expect(res.assignments).toEqual([
      {
        id: 'principal',
        agent: 'antigravity',
        write_scope: ['src/a.ts'],
        config: { modelo: 'gemini-3.1-pro', esfuerzo: 'high' },
      },
    ]);
  });
});
