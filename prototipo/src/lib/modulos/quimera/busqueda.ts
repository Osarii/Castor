import type { Caso } from '$lib/tipos';

type ResultadoBusqueda =
  | { tipo: 'resultados'; casos: Caso[] }
  | { tipo: 'error'; mensaje: string };

export type RespuestaBusqueda = { consulta: string } & ResultadoBusqueda;

type EstadoBusqueda = ResultadoBusqueda
  | { tipo: 'sin-consulta' }
  | { tipo: 'buscando' }
  | { tipo: 'sin-coincidencias'; consulta: string };

export function estadoBusqueda(consulta: string, respuesta: RespuestaBusqueda | null): EstadoBusqueda {
  if (!consulta) return { tipo: 'sin-consulta' };
  if (respuesta?.consulta !== consulta) return { tipo: 'buscando' };
  if (respuesta.tipo === 'resultados' && respuesta.casos.length === 0) {
    return { tipo: 'sin-coincidencias', consulta };
  }
  return respuesta;
}
