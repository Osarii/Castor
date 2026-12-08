import type { Cambio } from './servicio';
import { esGenerado } from '../proyecto/diffModelo';

export type RamaCambios = { carpetas: Map<string, RamaCambios>; archivos: Cambio[] };
const rama = (): RamaCambios => ({ carpetas: new Map(), archivos: [] });

export function arbolCambios(filas: readonly Cambio[]) {
  const principales = rama(), generados = rama();
  for (const archivo of [...filas].sort((a, b) => a.ruta.localeCompare(b.ruta, 'es-CR'))) {
    let nodo = esGenerado(archivo.ruta) ? generados : principales;
    const carpetas = archivo.ruta.split('/').slice(0, -1);
    for (const carpeta of carpetas) {
      let hija = nodo.carpetas.get(carpeta);
      if (!hija) { hija = rama(); nodo.carpetas.set(carpeta, hija); }
      nodo = hija;
    }
    nodo.archivos.push(archivo);
  }
  return { principales, generados };
}

export function marcaCambio(estado: string) {
  if (estado === '??' || estado.includes('A')) return 'Nuevo';
  if (estado.includes('D')) return 'Borrado';
  return 'Modificado';
}
