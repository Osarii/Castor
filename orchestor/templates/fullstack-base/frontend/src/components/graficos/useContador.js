import { useEffect, useState } from 'react';
import { prefiereMenosMovimiento } from './escalas.js';

// Anima un número desde 0 hasta `objetivo` (easing de salida). Respeta prefers-reduced-motion.
// En pruebas (jsdom no tiene matchMedia) o sin requestAnimationFrame devuelve el valor final de inmediato,
// así las pruebas con getByText ven el número real.
export function useContador(objetivo, duracion = 900) {
  const sinAnimacion = typeof requestAnimationFrame !== 'function'
    || typeof window === 'undefined'
    || typeof window.matchMedia !== 'function'
    || prefiereMenosMovimiento()
    || !Number.isFinite(objetivo);
  const [valor, setValor] = useState(sinAnimacion ? objetivo : 0);

  useEffect(() => {
    if (sinAnimacion) {
      setValor(objetivo);
      return undefined;
    }
    let cuadro;
    const inicio = performance.now();
    const paso = (ahora) => {
      const t = Math.max(0, Math.min(1, (ahora - inicio) / duracion));
      const suavizado = 1 - (1 - t) ** 4;
      setValor(objetivo * suavizado);
      if (t < 1) cuadro = requestAnimationFrame(paso);
    };
    cuadro = requestAnimationFrame(paso);
    return () => cancelAnimationFrame(cuadro);
  }, [objetivo, duracion, sinAnimacion]);

  return valor;
}

export default useContador;
