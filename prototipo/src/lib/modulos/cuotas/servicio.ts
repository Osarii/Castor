import { registrarLectura } from './estado';
import { invoke } from '@tauri-apps/api/core';
import { idCuentaCodexValido } from '$lib/servicios/cuentasCodex';
import type { CuentaCuota, Lectura, Proveedor } from './modelo';
import { cacheTemporal } from '$lib/util/cacheTemporal';

export function crearServicioCuotas(invocar: typeof invoke = invoke, ahora = Date.now) {
  async function consultar(proveedor: Proveedor, cuenta: string) {
    if (!['codex', 'claude', 'agy'].includes(proveedor) || !idCuentaCodexValido(cuenta)) throw new Error('Cuenta o proveedor inválido.');
    const lectura = await invocar<Lectura>('cuota_cuenta', { proveedor, cuenta });
    if (lectura.proveedor !== proveedor || lectura.cuenta !== cuenta) throw new Error('La respuesta no corresponde a esta cuenta.');
    registrarLectura(lectura);
    return lectura;
  }
  const cache = cacheTemporal(async (clave: string) => {
    const [proveedor, cuenta] = clave.split(':');
    return consultar(proveedor as Proveedor, cuenta);
  }, 60_000, ahora);
  return {
    listar: () => invocar<CuentaCuota[]>('cuotas_cuentas'),
    consultar,
    async consultarEnSegundoPlano(proveedor: Proveedor, cuenta: string) {
      if (!['codex', 'claude', 'agy'].includes(proveedor) || !idCuentaCodexValido(cuenta)) throw new Error('Cuenta o proveedor inválido.');
      return cache(`${proveedor}:${cuenta}`);
    },
  };
}
export const servicioCuotas = crearServicioCuotas();
