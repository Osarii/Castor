export function cuadrosOrbe(limite: number, pintar: (ahora: number, quieto: boolean) => void, fps = 60) {
  const INTERVALO_MS = Math.max(0, 1000 / fps - .5);
  let ultimo = -Infinity;
  let tiempo = 0;
  let pendiente = true;
  return {
    invalidar() { pendiente = true; },
    cuadro(ahora: number, quieto: boolean) {
      const animar = !quieto && tiempo < limite;
      if ((!animar && !pendiente) || ahora - ultimo < INTERVALO_MS) return animar || pendiente;
      if (animar && Number.isFinite(ultimo)) tiempo += Math.min((ahora - ultimo) / 1000, .1);
      ultimo = ahora;
      pendiente = false;
      pintar(ahora, !animar);
      return animar && tiempo < limite;
    },
  };
}
