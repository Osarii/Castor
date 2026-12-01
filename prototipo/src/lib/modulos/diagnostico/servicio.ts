import { resumirCuadros, type MuestraCuadros } from './modelo';

export interface FilaDiagnostico extends MuestraCuadros { accion: string }

/** Un solo rAF durante cada muestra; incluye el primer cuadro tras el clic. */
export function medirAccion(hacer: () => void, ms: number, signal: AbortSignal): Promise<MuestraCuadros> {
  return new Promise((resolve, reject) => {
    const intervalos: number[] = [];
    let cuadro = 0, previo = 0, inicio: number | undefined;
    const limpiar = () => { cancelAnimationFrame(cuadro); signal.removeEventListener('abort', cancelar); };
    const cancelar = () => { limpiar(); reject(new Error('Diagnóstico cancelado')); };
    const paso = (ahora: number) => {
      if (inicio === undefined) {
        inicio = previo = ahora;
        try { hacer(); } catch (error) { limpiar(); reject(error); return; }
      } else {
        intervalos.push(ahora - previo);
        previo = ahora;
        if (ahora - inicio >= ms) { limpiar(); resolve(resumirCuadros(intervalos)); return; }
      }
      if (!signal.aborted) cuadro = requestAnimationFrame(paso);
    };
    if (signal.aborted) { cancelar(); return; }
    signal.addEventListener('abort', cancelar, { once: true });
    cuadro = requestAnimationFrame(paso);
  });
}

export async function recorrerAcordeones(signal: AbortSignal, fila: (f: FilaDiagnostico) => void) {
  const botones = ['contenido-barra-inferior', 'contenido-barra-atencion'].map(id => {
    const boton = document.querySelector<HTMLButtonElement>(`button[aria-controls="${id}"]`);
    if (!boton) throw new Error(`No se encontró el acordeón ${id}`);
    return boton;
  });
  const originales = botones.map(b => b.getAttribute('aria-expanded'));
  const foco = document.activeElement;
  const restaurar = async () => {
    // El clic actualiza aria-expanded en la microtarea de Svelte, incluso al cancelar.
    await Promise.resolve();
    botones.forEach((b, i) => { if (b.getAttribute('aria-expanded') !== originales[i]) b.click(); });
    await Promise.resolve();
    if (foco instanceof HTMLElement && foco.isConnected) foco.focus({ preventScroll: true });
  };
  const controlador = new AbortController();
  const visibilidad = () => { if (document.hidden) controlador.abort(); };
  const cancelar = () => controlador.abort();
  signal.addEventListener('abort', cancelar, { once: true });
  document.addEventListener('visibilitychange', visibilidad);
  try {
    if (signal.aborted || document.hidden) throw new Error('La app debe estar visible para medir');
    for (let ronda = 1; ronda <= 3; ronda++) {
      for (const [i, boton] of botones.entries()) {
        for (let paso = 0; paso < 2; paso++) {
          const abrir = boton.getAttribute('aria-expanded') !== 'true';
          const duracion = parseFloat(getComputedStyle(boton).getPropertyValue('--t-acordeon')) || 240;
          const muestra = await medirAccion(() => boton.click(), duracion + 100, controlador.signal);
          fila({ accion: `R${ronda} · ${abrir ? 'Abrir' : 'Cerrar'} ${i ? 'atención' : 'ventanas'}`, ...muestra });
        }
      }
    }
  } finally {
    signal.removeEventListener('abort', cancelar);
    document.removeEventListener('visibilitychange', visibilidad);
    await restaurar();
  }
}
