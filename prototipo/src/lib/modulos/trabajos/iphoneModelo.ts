import type { EstadoIphone } from '$lib/servicios/iphone';

export type PasoIphone = 'sin_tailscale' | 'aprobar' | 'codigo' | 'vinculado' | 'inicio';

/** Una sola cosa por vez: lo que se puede hacer ahora mismo para vincular el iPhone. */
export function pasoIphone(estado: EstadoIphone, hayCodigo: boolean): PasoIphone {
  if (estado.solicitud) return 'aprobar';
  if (!estado.direccion) return 'sin_tailscale';
  if (hayCodigo && estado.segundos_codigo) return 'codigo';
  return estado.telefonos.length ? 'vinculado' : 'inicio';
}

export function tiempoRestante(segundos: number) {
  const s = Math.max(0, Math.floor(segundos));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, '0')}`;
}

export function ultimaVez(vistoEn: number, ahora = Date.now() / 1000) {
  const s = Math.max(0, ahora - vistoEn);
  if (s < 60) return 'Conectado ahora';
  if (s < 3600) return `Visto hace ${Math.floor(s / 60)} min`;
  if (s < 86_400) return `Visto hace ${Math.floor(s / 3600)} h`;
  return `Visto el ${new Date(vistoEn * 1000).toLocaleDateString('es-CR')}`;
}
