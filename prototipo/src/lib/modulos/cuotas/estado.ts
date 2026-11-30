import { derived, writable } from 'svelte/store';
import type { Lectura, Proveedor } from './modelo';

// Una sola fuente para las tarjetas y el resumen; solo vive durante la sesión.
const estado = writable<{
  cuentas: Record<string, Lectura>;
  ultimas: Partial<Record<Proveedor, Lectura>>;
}>({ cuentas: {}, ultimas: {} });

export const lecturasCuotas = derived(estado, e => e.cuentas);
export const ultimasCuotas = derived(estado, e => e.ultimas);

export function registrarLectura(lectura: Lectura) {
  estado.update(e => ({
    cuentas: { ...e.cuentas, [`${lectura.proveedor}:${lectura.cuenta}`]: lectura },
    ultimas: { ...e.ultimas, [lectura.proveedor]: lectura },
  }));
}
