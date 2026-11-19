import { serviciosEjemplo } from './ejemplo';
import { serviciosTauri } from './tauri';
import type { Servicios } from './tipos';

export type { Servicios } from './tipos';
export { UMBRAL_CASO } from './tipos';

/** Único punto donde se elige el origen de datos. */
export const servicios: Servicios = import.meta.env.VITE_CASTOR_DATOS !== 'ejemplo' && typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window ? serviciosTauri : serviciosEjemplo;
