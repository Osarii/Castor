import type { Fondo } from '$lib/shell/fondos';
import type { Pixeles } from '../escritorio/fondoImagenModelo';

export function describirEscenario(fondo: Fondo, mime: string, imagen: Pixeles | null, ventana: Pixeles, dpr: number, tema: string) {
  const tamano = (p: Pixeles) => `${p.ancho} × ${p.alto}`;
  return `${fondo.tipo}${mime ? ` · ${mime}` : ''} · imagen ${imagen ? tamano(imagen) + ' px' : 'no corresponde'} · ${fondo.ajuste} · atenuación ${fondo.atenuacion}% · tema ${tema} · ventana ${tamano(ventana)} CSS px / ${tamano({ ancho: Math.round(ventana.ancho * dpr), alto: Math.round(ventana.alto * dpr) })} físicos · DPR ${dpr}`;
}

/** Solo diagnóstico: reutiliza el recurso mostrado; no lee archivos ni inicia un sondeo. */
export async function dimensionesImagen(url: string): Promise<Pixeles | null> {
  if (!url) return null;
  const imagen = new Image();
  imagen.src = url;
  await imagen.decode();
  return { ancho: imagen.naturalWidth, alto: imagen.naturalHeight };
}
