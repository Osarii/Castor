export function porcentajeCargador(valor: number): number {
  return Number.isNaN(valor) ? 0 : Math.round(Math.max(0, Math.min(100, valor)));
}

/** El identificador viene de $props.id(), estable y único por instancia Svelte. */
export function idsCargador(instancia: string) {
  return { degradado: `${instancia}-cargador-degradado`, filtro: `${instancia}-cargador-filtro` };
}
