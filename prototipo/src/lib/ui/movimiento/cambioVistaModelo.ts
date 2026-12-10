export const duracionVista = .128;
export const esperaEsqueleto = 80;
export const entradaCola = { duracion: .10, intervalo: .015, limite: 4 };
export const entradaTarjetas = { duracion: .12, intervalo: .025, limite: 8 };

export function entradasPorSesion() {
  const abiertas = new Set<string>();
  return {
    iniciar(pantalla: string, lista: boolean, reducido: boolean) {
      if (!lista || abiertas.has(pantalla)) return false;
      abiertas.add(pantalla);
      return !reducido;
    },
  };
}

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
