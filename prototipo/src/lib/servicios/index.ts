import { serviciosReales } from './supabaseEscritorio';
import type { Servicios } from './tipos';

export type { Servicios } from './tipos';
export { UMBRAL_CASO } from './tipos';
export { enTauri } from './supabaseEscritorio';

/** Único punto de acceso a los servicios reales (Supabase + Tauri). */
export let servicios: Servicios = serviciosReales;

/** Permite inyectar un doble en memoria exclusivamente desde archivos *.test.ts. */
export function configurarServicios(doble: Servicios) {
  servicios = doble;
}

export function restablecerServicios() {
  servicios = serviciosReales;
}
