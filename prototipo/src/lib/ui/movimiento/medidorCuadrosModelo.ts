export function resumirCuadros(interaccion: string, duracionMs: number, intervalosMs: readonly number[]) {
  const ordenados = [...intervalosMs].sort((a, b) => a - b);
  const percentil = (p: number) => ordenados[Math.ceil(p * ordenados.length) - 1] ?? null;
  return {
    interaccion, duracionMs, cuadros: ordenados.length,
    p50Ms: percentil(.5), p95Ms: percentil(.95),
    cuadrosSobre20Ms: ordenados.filter(ms => ms > 20).length,
  };
}
