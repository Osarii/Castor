export const duraciones = {
  pulso: .24, control: .28, panel: .42, momento: .60, salida: .30, confirmar: .45,
  get micro() { return this.pulso; },
  get rapido() { return this.control; },
  get medio() { return this.control; },
  get lento() { return this.panel; },
  get entrada() { return this.momento; },
} as const;

export const fundidoReducido = .12;
export const tiemposMomento = {
  superficie: { inicio: 0, dur: duraciones.momento },
  lateral: { inicio: .06, dur: duraciones.panel },
  cabecera: { inicio: .12, dur: duraciones.panel },
  contenido: { inicio: .18, dur: duraciones.momento },
  acciones: { inicio: .18, dur: duraciones.panel },
} as const;

// La respuesta fija la frecuencia natural. La duración CSS fija el intervalo muestreado.
export function resorte(amortiguamiento: number, respuesta: number, duracion: number) {
  const frecuencia = 2 * Math.PI / respuesta;
  return (progreso: number) => {
    if (progreso <= 0) return 0;
    if (progreso >= 1) return 1;
    const tiempo = duracion * progreso * frecuencia;
    const envolvente = Math.exp(-amortiguamiento * tiempo);
    if (amortiguamiento === 1) return 1 - envolvente * (1 + tiempo);
    const frecuenciaAmortiguada = Math.sqrt(1 - amortiguamiento ** 2);
    const fase = tiempo * frecuenciaAmortiguada;
    return 1 - envolvente * (Math.cos(fase) + amortiguamiento * Math.sin(fase) / frecuenciaAmortiguada);
  };
}

export function sentidoPestana<T>(pestanas: readonly T[], anterior: T, siguiente: T) {
  const desde = pestanas.indexOf(anterior), hasta = pestanas.indexOf(siguiente);
  return desde < 0 || hasta < 0 ? 0 : Math.sign(hasta - desde);
}

export function cifraEnMomento(valor: number, fraccion: number) {
  const t = Math.max(0, Math.min(1, fraccion));
  return Math.round(valor * (1 - (1 - t) ** 4));
}
