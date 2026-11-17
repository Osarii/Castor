import { serviciosEjemplo } from './ejemplo';
import type { Servicios } from './tipos';

export type { Servicios } from './tipos';
export { UMBRAL_CASO } from './tipos';

/** Único punto donde se elige el origen de datos. Cambiar aquí al conectar Tauri. */
export const servicios: Servicios = serviciosEjemplo;
