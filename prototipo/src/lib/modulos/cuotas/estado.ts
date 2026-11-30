import { writable } from 'svelte/store';
import type { Lectura, Proveedor } from './modelo';

// Última lectura explícita por proveedor; no consulta procesos desde el escritorio.
export const ultimasCuotas = writable<Partial<Record<Proveedor, Lectura>>>({});
