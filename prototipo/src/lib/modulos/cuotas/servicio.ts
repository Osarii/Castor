import { ultimasCuotas } from './estado';
import { invoke } from '@tauri-apps/api/core';
import { idCuentaCodexValido } from '$lib/servicios/cuentasCodex';
import type { CuentaCuota, Lectura, Proveedor } from './modelo';

export function crearServicioCuotas(invocar: typeof invoke = invoke) {
  return {
    listar: () => invocar<CuentaCuota[]>('cuotas_cuentas'),
    async consultar(proveedor: Proveedor, cuenta: string) {
      if (!['codex', 'claude', 'agy'].includes(proveedor) || !idCuentaCodexValido(cuenta)) throw new Error('Cuenta o proveedor inválido.');
      const lectura = await invocar<Lectura>('cuota_cuenta', { proveedor, cuenta });
      if (lectura.proveedor !== proveedor || lectura.cuenta !== cuenta) throw new Error('La respuesta no corresponde a esta cuenta.');
      ultimasCuotas.update(actual => ({ ...actual, [proveedor]: lectura }));
      return lectura;
    },
  };
}
export const servicioCuotas = crearServicioCuotas();
