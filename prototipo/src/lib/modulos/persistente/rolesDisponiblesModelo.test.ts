import { expect, test } from 'bun:test';
import type { CuentaCodex } from '$lib/servicios/cuentasCodex';
import { rolesDisponibles } from './rolesDisponiblesModelo';

const cuenta: CuentaCodex = {
  id: 'predeterminada', nombre: '', ruta: '', predeterminada: true,
  elegida: false, sesion_iniciada: true, detalle: '',
};

test('un proveedor autenticado cubre los tres roles y conserva la cuenta elegida', () => {
  const { roles, cuentas } = rolesDisponibles({
    claude: [cuenta, { ...cuenta, id: 'equipo', elegida: true }],
    codex: [{ ...cuenta, sesion_iniciada: false }],
  });
  expect(Object.values(roles ?? {}).map(r => r.agente)).toEqual(['claude', 'claude', 'claude']);
  expect(cuentas).toEqual({ claude: 'equipo' });
});

test('dos proveedores disponibles conservan el auditor distinto', () => {
  const { roles } = rolesDisponibles({ codex: [cuenta], claude: [cuenta] });
  expect(roles?.implementador.agente).toBe('codex');
  expect(roles?.auditor.agente).toBe('claude');
  expect(rolesDisponibles({}).roles).toBeNull();
});

test('Antigravity sin sesión comprobable queda disponible para elegir sin desplazar una sesión confirmada', () => {
  const agy: CuentaCodex = { ...cuenta, sesion_iniciada: false, estado_sesion: 'no_comprobable' };
  const { agentes, roles } = rolesDisponibles({ codex: [cuenta], agy: [agy] });
  expect(agentes).toEqual(['codex', 'antigravity']);
  expect(roles?.auditor.agente).toBe('codex');
  expect(rolesDisponibles({ agy: [agy] }).roles?.implementador.agente).toBe('antigravity');
});
