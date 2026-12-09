export function cacheTemporal<K, V>(leer: (clave: K) => Promise<V>, duracion: number, ahora = Date.now) {
  const entradas = new Map<K, { valor: Promise<V>; vence: number }>();
  function consultar(clave: K, renovar = false): Promise<V> {
    const anterior = entradas.get(clave);
    if (anterior && (anterior.vence === Infinity || (!renovar && anterior.vence > ahora()))) return anterior.valor;
    const entrada = { vence: Infinity, valor: Promise.resolve().then(() => leer(clave)) };
    entradas.set(clave, entrada);
    void entrada.valor.then(() => { entrada.vence = ahora() + duracion; }, () => {
      if (entradas.get(clave) === entrada) entradas.delete(clave);
    });
    return entrada.valor;
  }
  return Object.assign(consultar, { limpiar: () => entradas.clear() });
}
