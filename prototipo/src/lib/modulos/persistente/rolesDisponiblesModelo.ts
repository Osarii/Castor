import { crearConfigRolesPorDefecto, type Agente } from '$lib/util/rolesAgentes';
import type { CuentaCodex, ProveedorCuenta } from '$lib/servicios/cuentasCodex';

export function rolesDisponibles(listas: Partial<Record<ProveedorCuenta, CuentaCodex[]>>, gemini = false, personalizado = false) {
  const confirmados: Agente[] = [];
  let antigravitySinComprobar = false;
  const cuentas: Partial<Record<ProveedorCuenta, string>> = {};
  for (const [proveedor, agente] of [['codex', 'codex'], ['claude', 'claude'], ['agy', 'antigravity']] as const) {
    const lista = listas[proveedor] ?? [];
    const cuenta = lista.find(c => c.elegida && c.sesion_iniciada)
      ?? lista.find(c => c.sesion_iniciada)
      ?? (proveedor === 'agy' ? lista.find(c => c.estado_sesion === 'no_comprobable') : undefined);
    if (!cuenta) continue;
    if (cuenta.sesion_iniciada) confirmados.push(agente);
    else if (proveedor === 'agy') antigravitySinComprobar = true;
    cuentas[proveedor] = cuenta.id;
  }
  if (gemini) confirmados.push('gemini');
  if (personalizado) confirmados.push('personalizado');
  const agentes: Agente[] = antigravitySinComprobar ? [...confirmados, 'antigravity'] : confirmados;
  if (!agentes.length) return { agentes, cuentas, roles: null };
  const disponibles = confirmados.length ? confirmados : agentes;
  const roles = crearConfigRolesPorDefecto();
  roles.implementador.agente = disponibles[0];
  roles.supervisor.agente = disponibles.includes('claude') ? 'claude' : disponibles[0];
  roles.auditor.agente = disponibles.find(a => a !== disponibles[0]) ?? disponibles[0];
  if (roles.auditor.agente === roles.implementador.agente) roles.auditor.esfuerzo = '';
  return { agentes, cuentas, roles };
}
