import { formatearBytes } from './catalogoModelo';

export const MAX_ARCHIVOS_ELEMENTO = 256;
export const MAX_BYTES_ELEMENTO = 4 * 1024 * 1024;

export function estadoTamanoInstalacion(elemento: { archivosCantidad: number; bytesTotales?: number | null }) {
  const demasiadosArchivos = elemento.archivosCantidad > MAX_ARCHIVOS_ELEMENTO;
  const demasiadosBytes = (elemento.bytesTotales ?? 0) > MAX_BYTES_ELEMENTO;
  const deshabilitado = demasiadosArchivos || demasiadosBytes;
  return {
    deshabilitado,
    etiqueta: deshabilitado ? `Demasiado grande para instalar (${elemento.archivosCantidad} archivos)` : '',
    motivo: demasiadosArchivos
      ? `Trae ${elemento.archivosCantidad} archivos; el máximo es ${MAX_ARCHIVOS_ELEMENTO}.`
      : demasiadosBytes ? `Ocupa ${formatearBytes(elemento.bytesTotales!)}; el máximo es 4 MiB.` : '',
  };
}
