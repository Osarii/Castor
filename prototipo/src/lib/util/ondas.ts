/** Barras de una onda de audio, deterministas (no aleatorias en cada carga). */
export function ondas(n: number, semilla: number, hablando: (i: number) => boolean): number[] {
  let s = semilla;
  return Array.from({ length: n }, (_, i) => {
    s = (s * 9301 + 49297) % 233280;
    const v = s / 233280;
    return hablando(i) ? 25 + v * 75 : 6 + v * 8;
  });
}
