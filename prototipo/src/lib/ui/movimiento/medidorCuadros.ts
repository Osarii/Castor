import { resumirCuadros } from './medidorCuadrosModelo';

declare global {
  interface Window {
    __quimeraCuadros?: ReturnType<typeof resumirCuadros>;
    __quimeraCambioVista?: ReturnType<typeof resumirCuadros>;
  }
}

type Corrida = {
  interaccion: string; inicio: number; anterior?: number;
  intervalos: number[]; pendientes: Set<() => boolean>; hasta: number;
};

const corridas = new Set<Corrida>();
const gestos = new Map<string, Corrida>();
let entrada: Corrida | undefined;
let cuadro = 0;

function programar() { cuadro ||= requestAnimationFrame(medir); }

function medir(tiempo: number) {
  for (const corrida of corridas) {
    if (corrida.anterior !== undefined) corrida.intervalos.push(tiempo - corrida.anterior);
    corrida.anterior = tiempo;
    if (tiempo < corrida.hasta || [...corrida.pendientes].some(vigente => vigente())) continue;
    const resultado = resumirCuadros(corrida.interaccion, tiempo - corrida.inicio, corrida.intervalos);
    window.__quimeraCuadros = resultado;
    console.info('[Quimera · cuadros]', resultado);
    mostrarEtiqueta(resultado);
    corridas.delete(corrida);
    if (gestos.get(corrida.interaccion) === corrida) gestos.delete(corrida.interaccion);
  }
  cuadro = 0;
  if (corridas.size) programar();
}

function iniciar(corrida: Corrida) {
  corridas.add(corrida);
  programar();
}

function nueva(interaccion: string): Corrida {
  const inicio = performance.now();
  return { interaccion, inicio, intervalos: [], pendientes: new Set(), hasta: inicio };
}

function duracionGesto(interaccion: string) {
  const corrida = gestos.get(interaccion) ?? nueva(interaccion);
  gestos.set(interaccion, corrida);
  corrida.hasta = performance.now() + 120;
  iniciar(corrida);
}

export function medirAnimacion(nodo: Element, animacion: Animation) {
  const corrida = entrada ?? (gestos.size === 1 ? gestos.values().next().value : undefined) ??
    nueva(nodo.closest('[data-medicion]')?.getAttribute('data-medicion') ?? 'Movimiento del motor');
  const vigente = () => animacion.pending || animacion.playState === 'running';
  corrida.pendientes.add(vigente);
  const liberar = () => corrida.pendientes.delete(vigente);
  void animacion.finished.then(liberar, liberar);
  iniciar(corrida);
}

const habilitado = (() => {
  if (import.meta.env.DEV && import.meta.env.VITE_QUIMERA_MEDIR_CUADROS === '1') return true;
  try { return localStorage.getItem('quimera:medir-cuadros') === '1'; }
  catch { return false; }
})();

// Etiqueta visible (solo con el medidor activo) para leer el resultado con la acción «texto» del puente de UI.
function mostrarEtiqueta(r: ReturnType<typeof resumirCuadros>, vista = false) {
  const id = vista ? 'medidor-cambio-vista' : 'medidor-cuadros';
  let etiqueta = document.getElementById(id);
  if (!etiqueta) {
    etiqueta = document.createElement('output');
    etiqueta.id = id;
    etiqueta.style.cssText = `position:fixed;right:8px;bottom:${vista ? 32 : 8}px;z-index:9999;pointer-events:none;font:11px/1.3 var(--mono);padding:4px 6px;border-radius:4px;background:var(--panel);color:var(--txt);border:1px solid var(--linea)`;
    document.body.append(etiqueta);
  }
  etiqueta.textContent = `CUADROS ${r.interaccion} | ${Math.round(r.duracionMs)} ms | ${r.cuadros} cuadros | p50 ${r.p50Ms?.toFixed(1)} | p95 ${r.p95Ms?.toFixed(1)} | >20ms ${r.cuadrosSobre20Ms}`;
}
export { habilitado };

export function medirCambioVista(nombre: string, inicio: number) {
  if (!habilitado) return;
  const corrida = { ...nueva(nombre), inicio, anterior: inicio, hasta: Infinity };
  iniciar(corrida);
  return {
    cancelar() { corridas.delete(corrida); },
    terminar() {
      if (!corridas.delete(corrida)) return;
      const resultado = resumirCuadros(nombre, performance.now() - inicio, corrida.intervalos);
      window.__quimeraCambioVista = resultado;
      console.info('[Quimera · cambio de vista]', resultado);
      mostrarEtiqueta(resultado, true);
    },
  };
}

export function medirNavegacion(nombre: string) {
  if (!habilitado) return;
  const corrida = entrada = nueva(nombre);
  corrida.anterior = corrida.inicio;
  corrida.hasta += 500;
  iniciar(corrida);
  setTimeout(() => { if (entrada === corrida) entrada = undefined; }, 500);
}

if (habilitado) {
  const capturar = (nombre: string, medirSinAnimacion = false) => {
    const corrida = entrada = nueva(nombre);
    if (medirSinAnimacion) {
      corrida.hasta += 32;
      iniciar(corrida);
    }
    setTimeout(() => { if (entrada === corrida) entrada = undefined; }, 100);
  };
  window.addEventListener('click', e => {
    const boton = (e.target as Element | null)?.closest?.('button, summary, a, [data-medicion]');
    if (!boton) return;
    const nombre = boton.closest('[data-medicion]')?.getAttribute('data-medicion') ??
      boton.getAttribute('aria-label') ?? boton.textContent?.trim() ?? 'Interacción';
    if (nombre.startsWith('Cambiar de sección ·') || nombre.startsWith('Cambiar de pestaña ·')) medirNavegacion(nombre);
    else capturar(nombre);
  }, true);
  window.addEventListener('keydown', e => {
    if (e.metaKey && e.shiftKey && e.code === 'KeyS') capturar('Plegar barra (⌘⇧S)', true);
  }, true);
  window.addEventListener('scroll', e => {
    if (e.target instanceof Element && e.target.matches('.cuerpo-hoy')) duracionGesto('Desplazar Hoy');
    if (e.target instanceof Element && e.target.matches('[data-medir-desplazamiento]')) {
      duracionGesto(e.target.getAttribute('data-medir-desplazamiento')!);
    }
  }, true);
  window.addEventListener('pointermove', e => {
    if (e.buttons && e.target instanceof Element && e.target.closest('.lienzo')) duracionGesto('Mover el Lienzo');
  }, true);
  for (const direccion of ['intro', 'outro']) {
    window.addEventListener(`${direccion}start`, e => {
      if (!(e.target instanceof HTMLElement)) return;
      const nodo = e.target;
      const corrida = entrada ?? nueva(nodo.closest('[data-medicion]')?.getAttribute('data-medicion') ?? 'Transición de interfaz');
      // Svelte despacha el inicio antes de crear la animación de la transición.
      queueMicrotask(() => {
        const animaciones = nodo.getAnimations().filter(animacion => animacion.playState === 'running' || animacion.pending);
        if (!animaciones.length) return;
        corrida.pendientes.add(() => nodo.isConnected && animaciones.some(animacion => animacion.pending || animacion.playState === 'running'));
        iniciar(corrida);
      });
    }, true);
  }
}
