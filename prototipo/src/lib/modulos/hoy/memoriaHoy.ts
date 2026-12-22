import { authFde } from '$lib/estado/authEscritorio.svelte';

/** Conserva la última lectura mientras la app está abierta, para que volver a Hoy no empiece de cero. Cada cuenta ve solo lo suyo. */
export function memoriaHoy<T>() {
  let guardado: { cuenta: string | undefined; valor: T } | undefined;
  const cuenta = () => authFde.usuario?.id;
  return {
    leer: () => guardado && guardado.cuenta === cuenta() ? guardado.valor : undefined,
    guardar(valor: T) { guardado = { cuenta: cuenta(), valor }; },
  };
}
