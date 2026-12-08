export const duracionVista = .128;
export const esperaEsqueleto = 80;
export const entradaCola = { duracion: .10, intervalo: .015, limite: 4 };

export function demoraEsqueleto(esperaMs: number) {
  return Math.max(0, esperaEsqueleto - esperaMs);
}

export function retrasoFila(indice: number, esperaMs: number, reducido: boolean) {
  return !reducido && demoraEsqueleto(esperaMs) === 0 && indice >= 0 && indice < 8
    ? indice * .025 : undefined;
}

export function cambiosVigentes() {
  let anterior: AbortController | undefined;
  return {
    iniciar() {
      anterior?.abort();
      anterior = new AbortController();
      return anterior.signal;
    },
    cancelar() { anterior?.abort(); },
  };
}
