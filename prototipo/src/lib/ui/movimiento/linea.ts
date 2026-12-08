import { curvaCss, ms, puedeAnimar } from './curvas';
import { aplicar, aplicarOrigen, componer, crearAnimacion, demora, duracion, elementos, fotograma, ocupar, soloPropiedades, tomar, tomarJuntos, type Fotograma, type Objetivo, type Opciones, type Vars } from './motor';

type OpcionesLinea = Opciones & { temporal?: boolean; mantenerPose?: boolean };

type Posicion = number | '<' | `<${number}` | `+=${number}`;
export function posicion(valor: Posicion | undefined, anterior: number, fin: number) {
  if (valor === undefined) return fin;
  if (typeof valor === 'number') return Math.max(0, valor);
  if (valor.startsWith('<')) return Math.max(0, anterior + Number(valor.slice(1)));
  return Math.max(0, fin + Number(valor.slice(2)));
}

export function linea(base: Pick<Opciones, 'curva' | 'dur'> = {}) {
  const pasos: { el: HTMLElement; vars: Vars; opciones: OpcionesLinea; entrada: boolean; inicio: number; dur: number }[] = [];
  let anterior = 0, fin = 0;
  let marcha: { animaciones: Animation[]; directo: boolean; cancelar: () => void } | undefined;
  let espera: ReturnType<typeof promesa> | undefined;
  let guardados: Map<HTMLElement, { propiedades: Fotograma; transform: string; opacity: string }> | undefined;

  function promesa() {
    let resolver!: () => void;
    const promise = new Promise<void>(resolve => { resolver = resolve; });
    return { promise, resolve: resolver };
  }

  function agregar(objetivo: Objetivo, vars: Vars, opciones: OpcionesLinea, donde: Posicion | undefined, entrada: boolean) {
    espera ??= promesa();
    const inicio = posicion(donde, anterior, fin);
    opciones = { ...base, ...opciones };
    anterior = inicio + demora(opciones, 0);
    elementos(objetivo).forEach((el, i) => {
      const desde = inicio + demora(opciones, i), dur = duracion(opciones, entrada ? 'entrada' : 'otra');
      fin = Math.max(fin, desde + dur);
      pasos.push({ el, vars, opciones, entrada, inicio: desde, dur });
    });
    return controles;
  }

  function iniciar(directo: boolean) {
    if (marcha) {
      if (marcha.directo !== directo) {
        marcha.directo = directo;
        for (const animacion of marcha.animaciones) {
          const tiempo = Number(animacion.currentTime ?? 0);
          animacion.currentTime = Math.max(.001, Math.min(ms(fin) - .001, tiempo));
          animacion.reverse();
        }
      }
      return controles;
    }
    const ordenados = [...pasos].sort((a, b) => a.inicio - b.inicio);
    const ejecucionActual = espera ??= promesa();
    const propiedades = new Map<HTMLElement, Fotograma>();
    for (const { el, vars } of ordenados) propiedades.set(el, { ...propiedades.get(el), ...fotograma(vars) });
    const actuales = tomarJuntos(propiedades);
    if (directo || !guardados) {
      guardados = new Map([...propiedades].map(([el, props]) => [el, { propiedades: props, transform: el.style.transform, opacity: el.style.opacity }]));
    } else {
      for (const [el, valor] of guardados) {
        if (valor.propiedades.transform !== undefined) el.style.transform = valor.transform;
        if (valor.propiedades.opacity !== undefined) el.style.opacity = valor.opacity;
        actuales.set(el, tomar(el, valor.propiedades));
      }
    }
    const finales = new Map<HTMLElement, Fotograma>();
    const ocupados = new Map<HTMLElement, { transform?: number; opacity?: number }>();
    const animaciones: Animation[] = [];
    const liberar: (() => void)[] = [];
    const cancelar = () => {
      animaciones.forEach(animacion => animacion.cancel());
      liberar.forEach(fn => fn());
      marcha = undefined;
      ejecucionActual.resolve();
      espera = undefined;
    };
    for (const { el, vars, opciones, entrada, inicio, dur } of ordenados) {
      const estado = actuales.get(el)!;
      const previo = finales.get(el) ?? {};
      const objetivo = aplicarOrigen(el, componer(vars, previo.transform ?? estado.natural.transform), opciones.origen);
      const hasta = ocupados.get(el) ?? {};
      const primeraEntrada = entrada && (objetivo.transform === undefined || hasta.transform === undefined)
        && (objetivo.opacity === undefined || hasta.opacity === undefined);
      const inicioCuadro = entrada
        ? { ...objetivo, ...(primeraEntrada ? soloPropiedades(estado.continuas, objetivo) : {}) }
        : soloPropiedades({ ...estado.actual, ...previo }, objetivo);
      const destino = entrada ? soloPropiedades({ ...estado.natural, ...previo }, objetivo)
        : opciones.mantenerPose ? inicioCuadro : objetivo;
      if (!entrada && !opciones.temporal) finales.set(el, { ...previo, ...destino });
      if (!puedeAnimar(el, opciones.fundirReducido && destino.transform === undefined) || !dur) continue;
      // Un fotograma implícito toma el valor que está mostrando el tramo anterior.
      if (destino.transform !== undefined) {
        if ((hasta.transform ?? 0) > inicio) delete inicioCuadro.transform;
        hasta.transform = inicio + dur;
      }
      if (destino.opacity !== undefined) {
        if ((hasta.opacity ?? 0) > inicio) delete inicioCuadro.opacity;
        hasta.opacity = inicio + dur;
      }
      ocupados.set(el, hasta);
      const animacion = crearAnimacion(el, [inicioCuadro, destino], {
        delay: ms(inicio), duration: ms(dur), endDelay: ms(Math.max(0, fin - inicio - dur)),
        fill: inicio === 0 || primeraEntrada ? 'both' : 'forwards', easing: curvaCss(opciones.curva ?? 'power3.out'),
      });
      if (!directo) { animacion.currentTime = ms(fin); animacion.reverse(); }
      animaciones.push(animacion);
    }
    if (!animaciones.length) {
      if (directo) for (const [el, valor] of finales) aplicar(el, valor);
      ejecucionActual.resolve();
      espera = undefined;
      return controles;
    }
    for (const [el, props] of propiedades) liberar.push(ocupar(el, props, cancelar));
    const ejecucion = marcha = { directo, animaciones, cancelar };
    void Promise.all(animaciones.map(animacion => animacion.finished)).then(() => {
      if (marcha !== ejecucion) return;
      if (ejecucion.directo) for (const [el, valor] of finales) aplicar(el, valor);
      cancelar();
    }, () => { if (marcha === ejecucion) cancelar(); });
    return controles;
  }

  const controles = {
    a: (el: Objetivo, vars: Vars, opciones: OpcionesLinea = {}, donde?: Posicion) => agregar(el, vars, opciones, donde, false),
    desde: (el: Objetivo, vars: Vars, opciones: OpcionesLinea = {}, donde?: Posicion) => agregar(el, vars, opciones, donde, true),
    reproducir: () => iniciar(true),
    invertir: () => iniciar(false),
    matar: () => {
      if (marcha) marcha.cancelar();
      else { espera?.resolve(); espera = undefined; }
    },
    get terminado() { return espera?.promise ?? Promise.resolve(); },
  };
  return controles;
}
