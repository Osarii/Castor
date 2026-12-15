import { curvaCss, ms, puedeAnimar, type NombreCurva } from './curvas';
import { duraciones } from './movimientoModelo';

let medirAnimacion: typeof import('./medidorCuadros').medirAnimacion | undefined;
if (import.meta.env?.DEV) {
  void import('./medidorCuadros').then(medidor => {
    if (medidor.habilitado) medirAnimacion = medidor.medirAnimacion;
  });
}

export { duraciones } from './movimientoModelo';
export type Vars = { x?: number; y?: number; escala?: number; escalaX?: number; escalaY?: number; rotar?: number; opacidad?: number };
export type Opciones = { dur?: number; curva?: NombreCurva; retraso?: number; escalonar?: number; origen?: string; fundirReducido?: boolean };
export type Objetivo = HTMLElement | Iterable<HTMLElement>;
export type Fotograma = { transform?: string; opacity?: number };
export type Movimiento = { terminado: Promise<void>; matar(): void };

export function fotograma(v: Vars, base = ''): Fotograma {
  const { x, y, escala, escalaX, escalaY, rotar, opacidad } = v;
  const cuadro: Fotograma = {};
  if ([x, y, escala, escalaX, escalaY, rotar].some(valor => valor !== undefined)) {
    const transformaciones = [
      x !== undefined || y !== undefined ? `translate(${x ?? 0}px, ${y ?? 0}px)` : '',
      rotar !== undefined ? `rotate(${rotar}deg)` : '',
      escala !== undefined || escalaX !== undefined || escalaY !== undefined
        ? `scale(${escalaX ?? escala ?? 1}, ${escalaY ?? escala ?? 1})` : '',
      base === 'none' ? '' : base,
    ];
    cuadro.transform = transformaciones.filter(Boolean).join(' ');
  }
  if (opacidad !== undefined) cuadro.opacity = opacidad;
  return cuadro;
}

export function componer(vars: Vars, base = 'none', normalizar = false) {
  const cuadro = fotograma(vars);
  if ((!cuadro.transform && !normalizar) || typeof DOMMatrixReadOnly === 'undefined') return cuadro;
  const matriz = new DOMMatrixReadOnly(base === 'none' ? undefined : base);
  const escalaX = Math.hypot(matriz.a, matriz.b);
  // Una transformación ajena con perspectiva o sesgo conserva su matriz completa.
  if (!matriz.is2D || !escalaX || Math.abs(matriz.a * matriz.c + matriz.b * matriz.d) > .0001) {
    return normalizar ? { ...cuadro, transform: base } : fotograma(vars, base);
  }
  return fotograma({
    x: vars.x ?? matriz.e, y: vars.y ?? matriz.f,
    rotar: vars.rotar ?? Math.atan2(matriz.b, matriz.a) * 180 / Math.PI,
    escalaX: vars.escalaX ?? vars.escala ?? escalaX,
    escalaY: vars.escalaY ?? vars.escala ?? (matriz.a * matriz.d - matriz.b * matriz.c) / escalaX,
    opacidad: vars.opacidad,
  });
}

export function aplicarOrigen(el: HTMLElement, cuadro: Fotograma, origen: string | undefined) {
  if (!origen || !cuadro.transform || typeof getComputedStyle !== 'function') return cuadro;
  const centro = getComputedStyle(el).transformOrigin;
  let pivote = '0px 0px';
  if (origen !== '0 0') {
    const original = el.style.transformOrigin;
    el.style.transformOrigin = origen;
    pivote = getComputedStyle(el).transformOrigin;
    el.style.transformOrigin = original;
  }
  if (!centro || !pivote || centro === pivote) return cuadro;
  const [cx, cy] = centro.split(' ').map(parseFloat);
  const [px, py] = pivote.split(' ').map(parseFloat);
  const x = px - cx, y = py - cy;
  if (!x && !y) return cuadro;
  // El pivote viaja dentro de transform para conservar la pose aunque cambie el origen.
  return { ...cuadro, transform: `translate(${x}px, ${y}px) ${cuadro.transform} translate(${-x}px, ${-y}px)` };
}

export function elementos(objetivo: Objetivo): HTMLElement[] {
  return Symbol.iterator in objetivo ? [...objetivo] : [objetivo];
}

export function duracion(opciones: Opciones, fase: 'entrada' | 'salida' | 'otra' = 'entrada') {
  const solicitada = Math.max(0, opciones.dur ?? duraciones.control);
  if (fase === 'salida') return Math.min(duraciones.salida, Math.round(Math.min(.7, solicitada) * 65) / 100);
  return Math.min(fase === 'entrada' ? .7 : duraciones.confirmar, solicitada);
}

export function demora(opciones: Opciones, indice: number) {
  return Math.max(0, (opciones.retraso ?? 0) + indice * (opciones.escalonar ?? 0));
}

type Canal = keyof Fotograma;
type Corrida = { cancelar: () => void };
const activos = new WeakMap<HTMLElement, Map<Canal, Corrida>>();
const capas = new WeakMap<HTMLElement, { cantidad: number; anterior: string }>();

export function anunciarTransformacion(el: HTMLElement) {
  const capa = capas.get(el) ?? { cantidad: 0, anterior: el.style.willChange };
  if (!capa.cantidad++) {
    capas.set(el, capa);
    el.style.willChange = 'transform';
  }
  let vigente = true;
  return () => {
    if (!vigente) return;
    vigente = false;
    if (--capa.cantidad) return;
    el.style.willChange = capa.anterior;
    capas.delete(el);
  };
}
const canales = (cuadro: Fotograma) => Object.keys(cuadro) as Canal[];

export function cancelar(el: HTMLElement) {
  for (const corrida of new Set(activos.get(el)?.values())) corrida.cancelar();
}

export function lectura(el: HTMLElement): Fotograma {
  const css = typeof getComputedStyle === 'function' ? getComputedStyle(el) : el.style;
  return { transform: css.transform || 'none', opacity: Number(css.opacity || 1) };
}

export function aplicar(el: HTMLElement, cuadro: Fotograma) {
  if (cuadro.transform !== undefined) el.style.transform = cuadro.transform;
  if (cuadro.opacity !== undefined) el.style.opacity = String(cuadro.opacity);
}

export function soloPropiedades(valores: Fotograma, propiedades: Fotograma): Fotograma {
  const cuadro: Fotograma = {};
  if (propiedades.transform !== undefined && valores.transform !== undefined) cuadro.transform = valores.transform;
  if (propiedades.opacity !== undefined && valores.opacity !== undefined) cuadro.opacity = valores.opacity;
  return cuadro;
}

export function crearAnimacion(el: Element, cuadros: (Fotograma & { offset?: number })[], opciones: KeyframeAnimationOptions) {
  const animacion = el.animate(cuadros.map(({ offset, ...cuadro }) => ({
    ...soloPropiedades(cuadro, cuadro), ...(offset === undefined ? {} : { offset }),
  })), opciones);
  if (import.meta.env?.DEV && opciones.iterations !== Infinity) medirAnimacion?.(el, animacion);
  return animacion;
}

export function bucleLineal(el: Element, cuadros: (Fotograma & { offset: number })[], segundos: number) {
  if (!puedeAnimar(el) || segundos <= 0) return;
  return crearAnimacion(el, cuadros, { duration: ms(segundos), iterations: Infinity, easing: 'linear' });
}

export function giroContinuo(el: HTMLElement | SVGElement, segundos: number, inverso: boolean, desfase: number) {
  if (!puedeAnimar(el) || !Number.isFinite(segundos) || segundos <= 0) return;
  const duracion = ms(segundos);
  const cuadros = [fotograma({ rotar: 0 }), fotograma({ rotar: inverso ? -360 : 360 })];
  const giro = crearAnimacion(el, cuadros, { duration: duracion, iterations: Infinity, easing: 'linear' });
  giro.pause();
  giro.currentTime = duracion * desfase;
  return giro;
}

export function tomar(el: HTMLElement, propiedades: Fotograma) {
  return tomarJuntos(new Map([[el, propiedades]])).get(el)!;
}

type Pose = { actual: Fotograma; natural: Fotograma; continuas: Fotograma };

export function tomarJuntos(propiedades: Map<HTMLElement, Fotograma>) {
  const reemplazadas = new Set<Corrida>();
  const estados = new Map<HTMLElement, Pose>([...propiedades].map(([el, props]) => {
    const anteriores = activos.get(el);
    const actual = lectura(el);
    const continuas = soloPropiedades(actual, {
      transform: anteriores?.has('transform') ? props.transform : undefined,
      opacity: anteriores?.has('opacity') ? props.opacity : undefined,
    });
    for (const canal of canales(continuas)) reemplazadas.add(anteriores!.get(canal)!);
    return [el, { actual, natural: actual, continuas }] as const;
  }));
  for (const anterior of reemplazadas) anterior.cancelar();
  if (reemplazadas.size) for (const [el, estado] of estados) estado.natural = lectura(el);
  return estados;
}

export function ocupar(el: HTMLElement, propiedades: Fotograma, cancelar: () => void) {
  const estado = activos.get(el) ?? new Map<Canal, Corrida>();
  const entrada = { cancelar };
  const liberarCapa = propiedades.transform !== undefined ? anunciarTransformacion(el) : undefined;
  for (const canal of canales(propiedades)) estado.set(canal, entrada);
  activos.set(el, estado);
  return () => {
    liberarCapa?.();
    if (activos.get(el) !== estado) return;
    for (const canal of canales(propiedades)) {
      if (estado.get(canal) === entrada) estado.delete(canal);
    }
    if (!estado.size) activos.delete(el);
  };
}

/** Reproduce poses temporales y libera los canales al terminar o cancelar. */
export function fotogramas(el: HTMLElement, cuadros: Fotograma[], segundos: number, curva: NombreCurva = 'power3.out'): Movimiento {
  if (!puedeAnimar(el) || !segundos) return grupo([]);
  const propiedades = Object.assign({}, ...cuadros) as Fotograma;
  const animacion = crearAnimacion(el, cuadros, { duration: ms(segundos), easing: curvaCss(curva), fill: 'both' });
  let vigente = true;
  const matar = () => {
    if (!vigente) return;
    vigente = false;
    liberar();
    animacion.cancel();
  };
  const liberar = ocupar(el, propiedades, matar);
  return { terminado: animacion.finished.then(matar, liberar), matar };
}

export function llevar(el: HTMLElement, destino: Fotograma, segundos: number, curva?: NombreCurva) {
  const { actual } = tomar(el, destino);
  aplicar(el, destino);
  return fotogramas(el, [soloPropiedades(actual, destino), destino], segundos, curva);
}

type Direccion = 'a' | 'desde' | 'relativo';

function ejecutar(el: HTMLElement, vars: Vars, destino: Fotograma, opciones: Opciones, direccion: Direccion): Movimiento {
  const { actual, natural, continuas } = tomar(el, destino);
  const parte = (cuadro: Fotograma) => soloPropiedades(cuadro, destino);
  const normalizar = destino.transform !== undefined && !opciones.origen && direccion !== 'relativo';
  const pose = (cuadro: Fotograma) => parte({ ...cuadro, ...componer({}, cuadro.transform, normalizar) });
  const entrada = direccion !== 'a';
  const fotogramaInicial = direccion === 'relativo' ? fotograma(vars) : componer(vars, natural.transform);
  const solicitado = aplicarOrigen(el, parte(fotogramaInicial), opciones.origen);
  if (direccion === 'relativo' && solicitado.transform && natural.transform && natural.transform !== 'none') {
    solicitado.transform += ` ${natural.transform}`;
  }
  const segundos = duracion(opciones, entrada ? 'entrada' : 'otra');
  if (!puedeAnimar(el, opciones.fundirReducido && destino.transform === undefined) || !segundos) {
    if (!entrada) aplicar(el, solicitado);
    return grupo([]);
  }
  const inicio = entrada ? { ...solicitado, ...continuas } : pose(actual);
  const fin = entrada ? pose(natural) : solicitado;
  const animacion = crearAnimacion(el, [inicio, fin], {
    duration: ms(segundos), delay: ms(demora(opciones, 0)),
    easing: curvaCss(opciones.curva ?? 'power3.out'), fill: 'both',
  });
  let vigente = true;
  const matar = () => {
    if (!vigente) return;
    vigente = false;
    liberar();
    animacion.cancel();
  };
  const liberar = ocupar(el, destino, matar);
  const terminado = animacion.finished.then(() => {
    if (vigente && !entrada) aplicar(el, fin);
    matar();
  }, liberar);
  return { terminado, matar };
}

export function grupo(movimientos: Movimiento[]): Movimiento {
  if (!movimientos.length) return { terminado: Promise.resolve(), matar() {} };
  return { terminado: Promise.all(movimientos.map(m => m.terminado)).then(() => {}), matar: () => movimientos.forEach(m => m.matar()) };
}

function varios(objetivo: Objetivo, vars: Vars, opciones: Opciones, direccion: Direccion) {
  const { transform, opacity } = fotograma(vars);
  const partes: Fotograma[] = [];
  if (transform !== undefined) partes.push({ transform });
  if (opacity !== undefined) partes.push({ opacity });
  const movimientos = elementos(objetivo).flatMap((el, i) => partes.map(destino =>
    ejecutar(el, vars, destino, { ...opciones, retraso: demora(opciones, i) }, direccion),
  ));
  return movimientos.length === 1 ? movimientos[0] : grupo(movimientos);
}

export function a(objetivo: Objetivo, vars: Vars, opciones: Opciones = {}) { return varios(objetivo, vars, opciones, 'a'); }
export function desde(objetivo: Objetivo, vars: Vars, opciones: Opciones = {}) { return varios(objetivo, vars, opciones, 'desde'); }
export function desdeRelativo(objetivo: Objetivo, vars: Vars, opciones: Opciones = {}) { return varios(objetivo, vars, opciones, 'relativo'); }
