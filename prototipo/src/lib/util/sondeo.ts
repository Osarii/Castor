/** Conserva el pedido pendiente aunque el panel se minimice y se restaure. */
export function sinSolapar(consultar: () => unknown | Promise<unknown>) {
  let pendiente: Promise<unknown> | undefined;
  return () => pendiente ??= Promise.resolve().then(consultar).finally(() => { pendiente = undefined; });
}

/** Un solo pedido en vuelo; la espera empieza cuando termina, incluso si falla. */
export function sondear(consultar: () => unknown | Promise<unknown>, ms: number, inmediato = true) {
  let detenido = false;
  let ocupado = false;
  let reloj: ReturnType<typeof setTimeout> | undefined;
  async function leer() {
    if (detenido || ocupado || document.hidden) return;
    ocupado = true;
    try { await consultar(); }
    catch { /* Cada consumidor presenta sus errores; un fallo no duplica el sondeo. */ }
    finally {
      ocupado = false;
      if (!detenido && !document.hidden) reloj = setTimeout(() => void leer(), ms);
    }
  }
  function visibilidad() {
    clearTimeout(reloj);
    if (!document.hidden) void leer();
  }
  document.addEventListener('visibilitychange', visibilidad);
  if (inmediato) void leer();
  else if (!document.hidden) reloj = setTimeout(() => void leer(), ms);
  return () => {
    detenido = true;
    clearTimeout(reloj);
    document.removeEventListener('visibilitychange', visibilidad);
  };
}
