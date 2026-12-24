import { medirCamino, posesDeCamino, type OpcionesRecorrido, type Punto } from './caminoModelo';
import { pasos, type Objetivo, type Opciones } from './motor';

type Camino = readonly Punto[] | SVGGeometryElement;

function leer(camino: Camino) {
  if (!('getTotalLength' in camino)) return medirCamino(camino);
  const largo = camino.getTotalLength(), cantidad = Math.max(2, Math.min(240, Math.ceil(largo / 4)));
  return medirCamino(Array.from({ length: cantidad + 1 }, (_, i): Punto => {
    const { x, y } = camino.getPointAtLength(largo * i / cantidad);
    return [x, y];
  }));
}

/**
 * Lleva un elemento por un camino. Los puntos se cuentan en píxeles desde el lugar natural del elemento.
 * `orientar` lo gira hacia donde va; un número suma esos grados. Con movimiento reducido aparece en el final.
 */
export function seguirCamino(objetivo: Objetivo, camino: Camino, opciones: Omit<Opciones, 'curva'> & OpcionesRecorrido = {}) {
  const { desde, hasta, curva, orientar, muestras, ...resto } = opciones;
  return pasos(objetivo, posesDeCamino(leer(camino), { desde, hasta, curva, orientar, muestras }), { ...resto, curva: 'lineal' });
}
