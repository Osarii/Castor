export interface OpcionesBrilloLinea {
  activo?: boolean;
  segundos?: number;
}

export const DURACION_BRILLO_LINEA = 3.6;

export function normalizarBrilloLinea(opciones: OpcionesBrilloLinea = {}) {
  const segundos = typeof opciones.segundos === 'number' && Number.isFinite(opciones.segundos) && opciones.segundos > 0
    ? opciones.segundos
    : DURACION_BRILLO_LINEA;
  return {
    activo: opciones.activo ?? true,
    segundos,
  };
}

/** Genera fotogramas del haz suave solo con `transform` y `opacity` para `bucleLineal`. */
export function cuadrosBrilloLinea(pasos = 16): Array<{ offset: number; transform: string; opacity: number }> {
  const total = Math.max(2, Math.floor(pasos));
  return Array.from({ length: total + 1 }, (_, i) => {
    const t = i / total;
    const x = -120 + 340 * t;
    const opacidad = Math.sin(Math.PI * t) ** 1.3 * 0.55;
    return {
      offset: t,
      transform: `translateX(${x.toFixed(1)}%)`,
      opacity: Number(opacidad.toFixed(3)),
    };
  });
}

export function debeAnimarBrilloLinea(activo: boolean, puedeAnimar: boolean, documentoOculto: boolean) {
  return activo && puedeAnimar && !documentoOculto;
}
