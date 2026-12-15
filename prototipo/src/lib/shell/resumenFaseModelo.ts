const LIMITE = 140;

/** El inspector muestra un resumen; la consigna completa está en Fases. */
export function resumirObjetivo(texto?: string | null): string | undefined {
  const limpio = texto?.replace(/\s+/g, ' ').trim();
  if (!limpio || limpio.length <= LIMITE) return limpio || undefined;
  const corte = limpio.slice(0, LIMITE);
  return `${corte.slice(0, corte.lastIndexOf(' ') > 0 ? corte.lastIndexOf(' ') : LIMITE).replace(/[\s,;:.]+$/, '')}…`;
}

export function contarCriterios(criterios?: readonly string[] | null): string | undefined {
  const total = criterios?.length ?? 0;
  return total ? `${total} ${total === 1 ? 'criterio' : 'criterios'} · detalle en Fases` : undefined;
}
