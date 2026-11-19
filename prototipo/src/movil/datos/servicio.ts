// Punto de acceso al servicio móvil (en producción siempre usa Supabase).
import { servicioSupabaseMovil } from './supabaseMovil';
import type { ServicioMovil } from './tipos';

let actual: ServicioMovil = servicioSupabaseMovil;

export function obtenerServicioMovil(): ServicioMovil {
  return actual;
}

/** Permite inyectar un doble en memoria exclusivamente desde archivos *.test.ts. */
export function configurarServicioMovil(servicio: ServicioMovil) {
  actual = servicio;
}

export function restablecerServicioMovil() {
  actual = servicioSupabaseMovil;
}
