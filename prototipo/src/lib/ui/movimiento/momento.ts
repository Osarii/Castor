import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
import { ms } from './curvas';
import { diferencia, type Rect } from './flip';
import { linea } from './linea';
import { cancelar, desde, grupo, type Vars } from './motor';
import { duraciones, fundidoReducido, tiemposMomento } from './movimientoModelo';

type Capas = {
  lateral?: HTMLElement | null;
  cabecera?: HTMLElement | null;
  contenido?: HTMLElement | null;
  acciones?: HTMLElement | null;
  velo?: HTMLElement | null;
  origen?: Rect;
  habilitado?: boolean;
  soloCapas?: boolean;
};
type Regreso = Pick<Capas, 'origen' | 'velo'> & { conservarFinal?: boolean };
type Pista = { nodo: HTMLElement; vars: Vars };
const reposos = new WeakMap<HTMLElement, { rect: Rect; pistas: Pista[] }>();

function desdeOrigen(origen: Rect | undefined, reposo: Rect): Vars {
  const delta = origen && diferencia(origen, reposo);
  return delta ? { ...delta, opacidad: 0 } : { y: 32, escala: .94, opacidad: 0 };
}

export function momento(superficie: HTMLElement, capas: Capas = {}) {
  if (capas.habilitado === false) return { ...grupo([]), destroy() {} };
  const reducido = movimientoReducido();
  const reposo = reposos.get(superficie)?.rect ?? superficie.getBoundingClientRect();
  const { velo } = capas;
  const lateral = capas.lateral ?? superficie.querySelector<HTMLElement>('[data-momento-lateral]');
  const cabecera = capas.cabecera ?? superficie.querySelector<HTMLElement>('[data-momento-cabecera]');
  const contenido = capas.contenido ?? superficie.querySelector<HTMLElement>('[data-momento-contenido]');
  const acciones = capas.acciones ?? superficie.querySelector<HTMLElement>('[data-momento-acciones]');
  const tiempos = tiemposMomento;
  const dur = reducido ? fundidoReducido : tiempos.superficie.dur;
  const secuencia = linea({ dur, curva: 'power3.out' });
  if (reducido || !capas.soloCapas) {
    secuencia.desde(superficie, reducido ? { opacidad: 0 } : desdeOrigen(capas.origen, reposo),
      { fundirReducido: true, origen: capas.origen && !reducido ? '0 0' : undefined }, tiempos.superficie.inicio);
  }
  if (velo) secuencia.desde(velo, { opacidad: 0 }, { fundirReducido: true }, 0);
  const pistas: Pista[] = [];
  if (!reducido) {
    const titulo = cabecera?.querySelector<HTMLElement>('[data-texto-titulo]');
    const subtitulo = cabecera?.querySelector<HTMLElement>('[data-subtitulo]');
    function capa(nodo: HTMLElement | null | undefined, vars: Vars, { dur, inicio }: { dur: number; inicio: number }) {
      if (!nodo) return;
      pistas.push({ nodo, vars });
      secuencia.desde(nodo, vars, { dur }, inicio);
    }
    capa(lateral, { x: -16, opacidad: 0 }, tiempos.lateral);
    if (titulo) capa(titulo, { y: titulo.offsetHeight * 1.05 }, tiempos.cabecera);
    else capa(cabecera, { y: 12, opacidad: 0 }, tiempos.cabecera);
    capa(subtitulo, { opacidad: 0 }, tiempos.cabecera);
    capa(contenido, { y: 16, opacidad: 0 }, tiempos.contenido);
    capa(acciones, { escala: .96, opacidad: 0 }, tiempos.acciones);
  }
  return seguir(superficie, reposo, pistas, secuencia);
}

/** La barra también puede montar después del marco cuando su vista carga bajo demanda. */
export function entradaLateral(nodo: HTMLElement, habilitada: () => boolean) {
  if (!habilitada() || movimientoReducido()) return;
  const { inicio, dur } = tiemposMomento.lateral;
  const movimiento = desde(nodo, { x: -16, opacidad: 0 }, { dur, retraso: inicio });
  return { destroy: movimiento.matar };
}

export function momentoSalida(superficie: HTMLElement, { origen, velo, conservarFinal }: Regreso = {}) {
  const reducido = movimientoReducido();
  const anterior = reposos.get(superficie);
  const reposo = anterior?.rect ?? superficie.getBoundingClientRect();
  const opciones = { fundirReducido: true, temporal: !conservarFinal };
  const secuencia = linea({ dur: reducido ? fundidoReducido : duraciones.salida, curva: 'power2.in' })
    .a(superficie, reducido ? { opacidad: 0 } : desdeOrigen(origen, reposo),
      { ...opciones, origen: origen && !reducido ? '0 0' : undefined }, 0);
  if (velo) secuencia.a(velo, { opacidad: 0 }, opciones, 0);
  const pistas = reducido ? [] : anterior?.pistas ?? [];
  // Las capas conservan su pose visible si el usuario cierra antes de que terminen de entrar.
  for (const { nodo, vars } of pistas) secuencia.a(nodo, vars, { temporal: true, mantenerPose: true }, 0);
  return seguir(superficie, reposo, pistas, secuencia);
}

function seguir(superficie: HTMLElement, rect: Rect, pistas: Pista[], secuencia: ReturnType<typeof linea>) {
  secuencia.reproducir();
  // Cada corrida tiene su propia referencia aunque ambas partan de la misma geometría.
  const referencia = { rect, pistas };
  reposos.set(superficie, referencia);
  const terminado = secuencia.terminado.then(() => {
    if (reposos.get(superficie) === referencia) reposos.delete(superficie);
  });
  return { terminado, matar: secuencia.matar, destroy: secuencia.matar };
}

/** Adaptador de desmontaje. Svelte conserva el nodo mientras termina la salida del motor. */
export function salirMomento(superficie: HTMLElement, opciones: Regreso & { habilitado?: () => boolean } = {}) {
  return () => {
    if (opciones.habilitado?.() === false || typeof superficie.animate !== 'function') {
      cancelar(superficie);
      return { duration: 0 };
    }
    momentoSalida(superficie, { ...opciones, conservarFinal: true });
    return { duration: ms(movimientoReducido() ? fundidoReducido : duraciones.salida) };
  };
}
