import { useLayoutEffect } from 'react';

// Última posición conocida de cada indicador con `clave`, para que siga deslizándose aunque
// el grupo se vuelva a montar (por ejemplo, las pestañas de patrones viven dentro de cada página).
const memoria = new Map();

// Indicador deslizante: una pastilla (.indicador-deslizante) que se mueve con suavidad hasta el
// elemento activo de un grupo (navegación, pestañas, control segmentado).
// `contenedorRef` apunta al grupo; `selectorActivo` encuentra el activo dentro de él.
// Se posiciona con variables CSS (--ind-x, --ind-y, --ind-ancho, --ind-alto); la transición está en theme.css.
export function useIndicador(contenedorRef, selectorActivo, dependencia, clave) {
  useLayoutEffect(() => {
    const contenedor = contenedorRef.current;
    if (!contenedor) return undefined;

    function aplicar(pos) {
      contenedor.style.setProperty('--ind-x', `${pos.x}px`);
      contenedor.style.setProperty('--ind-y', `${pos.y}px`);
      contenedor.style.setProperty('--ind-ancho', `${pos.ancho}px`);
      contenedor.style.setProperty('--ind-alto', `${pos.alto}px`);
      contenedor.style.setProperty('--ind-opacidad', '1');
    }

    function medir() {
      const activo = contenedor.querySelector(selectorActivo);
      if (!activo) return null;
      const caja = contenedor.getBoundingClientRect();
      const objetivo = activo.getBoundingClientRect();
      return {
        x: objetivo.left - caja.left + contenedor.scrollLeft,
        y: objetivo.top - caja.top + contenedor.scrollTop,
        ancho: objetivo.width,
        alto: objetivo.height,
      };
    }

    function ubicar() {
      const pos = medir();
      if (!pos) {
        contenedor.style.setProperty('--ind-opacidad', '0');
        return;
      }
      aplicar(pos);
      if (clave) memoria.set(clave, pos);
    }

    let cuadro;
    const anterior = clave ? memoria.get(clave) : null;
    if (anterior && !contenedor.classList.contains('indicador-listo')) {
      // Montaje nuevo con posición recordada: arranca donde estaba y se desliza a la nueva.
      aplicar(anterior);
      contenedor.classList.add('indicador-listo');
      cuadro = requestAnimationFrame(() => { cuadro = requestAnimationFrame(ubicar); });
    } else {
      ubicar();
      // La primera ubicación no se anima (evita que la pastilla "viaje" desde la esquina al cargar).
      cuadro = requestAnimationFrame(() => contenedor.classList.add('indicador-listo'));
    }

    const observador = typeof ResizeObserver === 'function' ? new ResizeObserver(ubicar) : null;
    observador?.observe(contenedor);
    window.addEventListener('resize', ubicar);
    return () => {
      cancelAnimationFrame(cuadro);
      observador?.disconnect();
      window.removeEventListener('resize', ubicar);
    };
  }, [contenedorRef, selectorActivo, dependencia, clave]);
}

export default useIndicador;
