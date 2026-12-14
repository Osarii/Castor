import { lienzoVisible } from './lienzoVisible';
import {
  CUADRO_INICIO_HOVER,
  CUADROS_BRILLO,
  DURACION_BRILLO_DEFECTO,
  parsearHex,
  pildora,
  pintarBordeBrillo,
  type ParColoresBrillo,
} from './bordeBrilloModelo';

export interface OpcionesBordeBrillo {
  /** 'hover' (por defecto): mantiene brillo suave en reposo y recorre el borde al pasar el puntero o enfocar. */
  activar?: 'hover' | 'siempre';
  /** Segundos por vuelta completa (por defecto 8.5s para un movimiento sereno). */
  duracion?: number;
  /** Par de tintes hexadecimales para el destello: [primario, secundario]. */
  colores?: ParColoresBrillo;
  deshabilitado?: boolean;
}

const COLORES_DEFECTO: ParColoresBrillo = ['#992F3D', '#E5E1E6'];

/**
 * Acción Svelte que anima el borde luminoso usando `lienzoVisible` del motor propio de Quimera.
 * Se pausa automáticamente si el botón sale de pantalla, la ventana pierde foco o hay movimiento reducido.
 */
export function bordeBrillo(el: HTMLElement, iniciales: OpcionesBordeBrillo = {}) {
  let opciones: OpcionesBordeBrillo = { ...iniciales };
  const consultaReducido = window.matchMedia('(prefers-reduced-motion: reduce)');
  let borde = pildora(1, 1);
  let alto = 1;
  let cuadro = 0;
  let desdeCuadro = 0;
  let inicioMs = 0;
  let activoAnim = false;
  let encima = false;
  let detenerEn = Infinity;

  const tintes = () => {
    const [a, b] = opciones.colores ?? COLORES_DEFECTO;
    return [parsearHex(a, [153, 47, 61]), parsearHex(b, [229, 225, 230])] as const;
  };

  const fps = () => CUADROS_BRILLO / Math.max(opciones.duracion ?? DURACION_BRILLO_DEFECTO, 1);

  const pintar = () => {
    const [a, b] = tintes();
    el.style.setProperty('--glow-arcs', pintarBordeBrillo(borde, alto, cuadro % CUADROS_BRILLO, a, b));
  };

  const debeReproducir = () => {
    const quieto = consultaReducido.matches || Boolean(opciones.deshabilitado) || (el as HTMLButtonElement).disabled;
    if (quieto) return false;
    return (opciones.activar ?? 'hover') === 'siempre' || encima || detenerEn < Infinity;
  };

  const lienzo = lienzoVisible(
    el,
    ahora => {
      if (!debeReproducir()) {
        activoAnim = false;
        return false;
      }
      cuadro = desdeCuadro + (ahora - inicioMs) * 0.001 * fps();
      if (cuadro >= detenerEn) {
        cuadro = 0;
        detenerEn = Infinity;
        activoAnim = false;
        pintar();
        return false;
      }
      pintar();
      return true;
    },
    true,
  );

  function sincronizar() {
    const quieto = consultaReducido.matches || Boolean(opciones.deshabilitado) || (el as HTMLButtonElement).disabled;
    if (quieto) {
      cuadro = 0;
      detenerEn = Infinity;
      activoAnim = false;
      pintar();
      return;
    }
    if (debeReproducir()) {
      if (!activoAnim) {
        desdeCuadro = cuadro;
        inicioMs = performance.now();
        activoAnim = true;
      }
      lienzo.pedir();
    } else {
      activoAnim = false;
      pintar();
    }
  }

  const alEntrar = () => {
    encima = true;
    if ((opciones.activar ?? 'hover') === 'hover' && cuadro % CUADROS_BRILLO === 0) {
      cuadro = CUADRO_INICIO_HOVER;
    }
    detenerEn = Infinity;
    sincronizar();
  };

  const alSalir = () => {
    encima = el.matches(':hover') || el.matches(':focus-visible');
    if (!encima && (opciones.activar ?? 'hover') === 'hover' && activoAnim) {
      detenerEn = Math.ceil(cuadro / CUADROS_BRILLO) * CUADROS_BRILLO;
    }
    sincronizar();
  };

  const medir = () => {
    alto = el.offsetHeight || 1;
    borde = pildora(el.offsetWidth || 1, alto);
    if (!activoAnim) pintar();
  };

  el.addEventListener('pointerenter', alEntrar);
  el.addEventListener('pointerleave', alSalir);
  el.addEventListener('focus', alEntrar);
  el.addEventListener('blur', alSalir);
  consultaReducido.addEventListener('change', sincronizar);
  const ro = new ResizeObserver(medir);
  ro.observe(el);

  medir();
  sincronizar();

  return {
    update(siguientes: OpcionesBordeBrillo = {}) {
      opciones = { ...siguientes };
      sincronizar();
    },
    destroy() {
      lienzo.destruir();
      el.removeEventListener('pointerenter', alEntrar);
      el.removeEventListener('pointerleave', alSalir);
      el.removeEventListener('focus', alEntrar);
      el.removeEventListener('blur', alSalir);
      consultaReducido.removeEventListener('change', sincronizar);
      ro.disconnect();
    },
  };
}
