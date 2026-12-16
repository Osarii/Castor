/**
 * Acción Svelte de borde luminoso giratorio.
 * No usar en pantallas nuevas: decisión de Jared, 2026-12-16.
 * Se conserva únicamente por compatibilidad del motor de movimiento.
 */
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

const COLORES_DEFECTO: ParColoresBrillo = ['#992F3D', '#D94B5E'];
const COLORES_ESTADO: ParColoresBrillo = ['#A8B64F', '#D1DF6C'];
const SELECTOR_PRIMARIO =
  '.b.primario, button.btn-pri, button.btn-principal, .vista-escritorio .primaria-vista, .btn, .boton-nuevo.primario';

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

/**
 * Delega el efecto hover-to-glow (8.5 s, fondo negro + luz del color del botón)
 * sobre los botones primarios de la app sin tocar su DOM interno.
 */
export function activarBrilloBotonesPrimarios(raiz: Document) {
  const activos = new Map<HTMLElement, ReturnType<typeof bordeBrillo>>();

  function coloresPara(el: HTMLElement): ParColoresBrillo {
    if (el.dataset.brillo === 'estado' || el.classList.contains('ok') || el.classList.contains('aprobar')) {
      return COLORES_ESTADO;
    }
    return COLORES_DEFECTO;
  }

  function adjuntar(objetivo: EventTarget | null) {
    if (!(objetivo instanceof Element)) return;
    const boton = objetivo.closest<HTMLElement>(SELECTOR_PRIMARIO);
    if (!boton || boton.classList.contains('boton-brillo') || activos.has(boton)) return;
    const controlador = bordeBrillo(boton, {
      activar: 'hover',
      duracion: DURACION_BRILLO_DEFECTO,
      colores: coloresPara(boton),
    });
    activos.set(boton, controlador);
    // Dispara el arranque inmediato en el primer hover/foco que lo creó.
    boton.dispatchEvent(new PointerEvent('pointerenter'));
  }

  const limpiarDesconectados = () => {
    for (const [el, ctrl] of activos) {
      if (!el.isConnected) {
        ctrl.destroy();
        activos.delete(el);
      }
    }
  };

  const alEntrar = (e: Event) => {
    limpiarDesconectados();
    adjuntar(e.target);
  };

  raiz.addEventListener('pointerover', alEntrar, { passive: true });
  raiz.addEventListener('focusin', alEntrar, { passive: true });

  return () => {
    raiz.removeEventListener('pointerover', alEntrar);
    raiz.removeEventListener('focusin', alEntrar);
    for (const ctrl of activos.values()) ctrl.destroy();
    activos.clear();
  };
}
