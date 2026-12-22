import type { CuentaCodex } from '$lib/servicios/cuentasCodex';

/** Cuenta de Claude elegida solo para Conversar. Vacía: se usa la de Ajustes. */
export const CLAVE_CUENTA_CONVERSAR = 'quimera-asistente-cuenta-v1';

export type CuentaClaude = Pick<CuentaCodex, 'id' | 'nombre' | 'sesion_iniciada' | 'predeterminada' | 'elegida'>;
export type OpcionCuenta = { id: string; nombre: string; enUso: boolean };

/** Sin una elección guardada en Ajustes, Quimera usa la predeterminada. */
function cuentaDeAjustes(cuentas: readonly CuentaClaude[]): CuentaClaude | undefined {
  return cuentas.find(c => c.elegida) ?? cuentas.find(c => c.predeterminada);
}

/** Cuentas con la sesión iniciada; la que Conversar usa ahora queda marcada. */
export function opcionesCuenta(cuentas: readonly CuentaClaude[], propia: string): OpcionCuenta[] {
  const enUso = propia || cuentaDeAjustes(cuentas)?.id;
  return cuentas.filter(c => c.sesion_iniciada).map(c => ({ id: c.id, nombre: c.nombre, enUso: c.id === enUso }));
}

/** Elegir la misma cuenta de Ajustes borra la elección propia, para seguir sus cambios. */
export function cuentaParaGuardar(cuentas: readonly CuentaClaude[], id: string): string {
  return cuentaDeAjustes(cuentas)?.id === id ? '' : id;
}
