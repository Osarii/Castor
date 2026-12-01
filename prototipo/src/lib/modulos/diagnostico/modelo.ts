export interface MuestraCuadros { fps: number; peor: number; lentos: number; cuadros: number }

export function resumirCuadros(intervalos: number[]): MuestraCuadros {
  let total = 0, peor = 0, lentos = 0;
  for (const ms of intervalos) {
    total += ms;
    peor = Math.max(peor, ms);
    if (ms > 25) lentos++;
  }
  return { fps: total ? intervalos.length * 1000 / total : 0, peor, lentos, cuadros: intervalos.length };
}
