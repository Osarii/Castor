import { porCuadro } from './cuadro';
import { curvaCss, ms, puedeAnimar } from './curvas';
import { cruza, posicion, type Posicion } from './lineaModelo';
import { aplicar, aplicarOrigen, componer, crearAnimacion, cuadrosDePasos, demora, demoras, duracion, elementos, fotograma, ocupar, soloPropiedades, tomar, tomarJuntos, type Fotograma, type Objetivo, type Opciones, type Paso, type Vars } from './motor';

type OpcionesLinea = Omit<Opciones, 'repetir' | 'idaYVuelta'> & { temporal?: boolean; mantenerPose?: boolean };

export { posicion, type Posicion } from './lineaModelo';

type OpcionesBase = Pick<Opciones, 'curva' | 'dur' | 'libre' | 'repetir' | 'idaYVuelta'> & {
  /** Recibe el avance de 0 a 1 en cada cuadro. */
  alActualizar?: (progreso: number) => void;
};

export function linea({ repetir = 0, idaYVuelta = false, alActualizar, ...base }: OpcionesBase = {}) {
  const pasos: { el: HTMLElement; vars: Vars; opciones: OpcionesLinea; entrada: boolean; inicio: number; dur: number; lista?: readonly Paso[] }[] = [];
  const etiquetas = new Map<string, number>();
  const avisos: { instante: number; fn: () => void }[] = [];
  let anterior = 0, fin = 0, finAnterior = 0;
  let ritmo = 1, pausada = false, cabezal = 0;
  let marcha: { animaciones: Animation[]; directo: boolean; cancelar: () => void } | undefined;
  let espera: ReturnType<typeof promesa> | undefined;
  let guardados: Map<HTMLElement, { propiedades: Fotograma; transform: string; opacity: string }> | undefined;

  function promesa() {
    let resolver!: () => void;
    const promise = new Promise<void>(resolve => { resolver = resolve; });
    return { promise, resolve: resolver };
  }

  const ubicar = (donde: Posicion | undefined) => posicion(donde, anterior, fin, { etiquetas, finAnterior });

  // El reloj solo corre cuando hay avisos o un observador. Lo demás queda en el compositor.
  const reloj = porCuadro(() => {
    if (!marcha || pausada) return;
    avanzarCabezal(tiempo());
    if (marcha && !pausada) reloj.pedir();
  });
  const vigilar = () => { if (avisos.length || alActualizar) reloj.pedir(); };
  const tiempo = () => marcha ? Math.max(0, Math.min(fin, Number(marcha.animaciones[0].currentTime ?? 0) / ms(1))) : Math.max(0, cabezal);

  function avanzarCabezal(ahora: number) {
    const antes = cabezal;
    cabezal = ahora;
    if (ahora !== antes) {
      const cruzados = avisos.filter(({ instante }) => cruza(antes, ahora, instante));
      cruzados.sort((a, b) => (a.instante - b.instante) * Math.sign(ahora - antes));
      for (const { fn } of cruzados) fn();
    }
    alActualizar?.(fin ? Math.max(0, cabezal) / fin : 1);
  }

  function agregar(objetivo: Objetivo, vars: Vars, opciones: OpcionesLinea, donde: Posicion | undefined, entrada: boolean, lista?: readonly Paso[]) {
    espera ??= promesa();
    const inicio = ubicar(donde);
    opciones = { ...base, ...opciones };
    anterior = inicio + demora(opciones, 0);
    const nodos = elementos(objetivo), esperas = demoras(opciones, nodos.length);
    finAnterior = anterior;
    nodos.forEach((el, i) => {
      const desde = inicio + esperas[i], dur = duracion(opciones, entrada ? 'entrada' : 'otra');
      fin = Math.max(fin, desde + dur);
      finAnterior = Math.max(finAnterior, desde + dur);
      pasos.push({ el, vars, opciones, entrada, inicio: desde, dur, lista });
    });
    return controles;
  }

  function iniciar(directo: boolean) {
    if (marcha) {
      if (marcha.directo !== directo) {
        marcha.directo = directo;
        pausada = false;
        for (const animacion of marcha.animaciones) {
          const tiempo = Number(animacion.currentTime ?? 0);
          animacion.currentTime = Math.max(.001, Math.min(ms(fin) - .001, tiempo));
          animacion.reverse();
        }
        vigilar();
      } else if (pausada) continuar();
      return controles;
    }
    pausada = false;
    // Antes del primer instante, para que también suenen los avisos colocados en los extremos.
    cabezal = directo ? -1 : fin + 1;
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
      reloj.cancelar();
      pausada = false;
      animaciones.forEach(animacion => animacion.cancel());
      liberar.forEach(fn => fn());
      marcha = undefined;
      ejecucionActual.resolve();
      espera = undefined;
    };
    for (const { el, vars, opciones, entrada, inicio, dur, lista } of ordenados) {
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
      const cuadros = lista
        ? cuadrosDePasos(lista, { ...estado.actual, ...previo }, opciones.curva ?? 'power2.inOut')
        : [inicioCuadro, destino];
      const animacion = crearAnimacion(el, cuadros, {
        delay: ms(inicio), duration: ms(dur), endDelay: ms(Math.max(0, fin - inicio - dur)),
        fill: inicio === 0 || primeraEntrada ? 'both' : 'forwards', easing: lista ? 'linear' : curvaCss(opciones.curva ?? 'power3.out'),
      });
      // El navegador puede descartar un tramo terminado que otro cubre. Aquí hacen falta para volver atrás.
      animacion.persist?.();
      if (ritmo !== 1) animacion.playbackRate = ritmo;
      if (!directo) { animacion.currentTime = ms(fin); animacion.reverse(); }
      animaciones.push(animacion);
    }
    if (!animaciones.length) {
      if (directo) for (const [el, valor] of finales) aplicar(el, valor);
      avanzarCabezal(directo ? fin : 0);
      ejecucionActual.resolve();
      espera = undefined;
      return controles;
    }
    for (const [el, props] of propiedades) liberar.push(ocupar(el, props, cancelar));
    const ejecucion = marcha = { directo, animaciones, cancelar };
    vigilar();
    let restantes = Math.max(0, repetir);
    const alTerminar = (): Promise<void> => Promise.all(animaciones.map(animacion => animacion.finished)).then(() => {
      if (marcha !== ejecucion) return;
      // Un cambio de sentido o un salto durante la espera deja animaciones en marcha.
      if (animaciones.some(animacion => animacion.playState === 'running' || animacion.playState === 'paused')) return alTerminar();
      avanzarCabezal(ejecucion.directo ? fin : 0);
      if (marcha !== ejecucion) return;
      if (restantes > 0) {
        restantes--;
        if (idaYVuelta) ejecucion.directo = !ejecucion.directo;
        else cabezal = ejecucion.directo ? -1 : fin + 1;
        for (const animacion of animaciones) idaYVuelta ? animacion.reverse() : animacion.play();
        vigilar();
        return alTerminar();
      }
      if (ejecucion.directo) for (const [el, valor] of finales) aplicar(el, valor);
      cancelar();
    });
    alTerminar().catch(() => { if (marcha === ejecucion) cancelar(); });
    return controles;
  }

  function pausar() {
    if (!marcha || pausada) return controles;
    pausada = true;
    marcha.animaciones.forEach(animacion => animacion.pause());
    return controles;
  }

  function continuar() {
    if (!marcha) return iniciar(true);
    if (!pausada) return controles;
    pausada = false;
    marcha.animaciones.forEach(animacion => animacion.play());
    vigilar();
    return controles;
  }

  /** Deja la línea en pausa al principio, lista para moverla con irA o progreso. */
  function preparar() {
    if (!marcha) {
      // Si ya se reprodujo, primero vuelve a los estilos de partida.
      if (guardados) iniciar(false);
      iniciar(true);
      pausar();
      irA(0);
    }
    return controles;
  }

  /** Salta sin disparar los avisos intermedios. Conserva la pausa o la marcha. */
  function irA(donde: number | `@${string}`) {
    if (!marcha) preparar();
    if (!marcha) return controles;
    cabezal = Math.min(fin, ubicar(donde));
    for (const animacion of marcha.animaciones) animacion.currentTime = ms(cabezal);
    alActualizar?.(fin ? cabezal / fin : 1);
    // Desde el principio también deben sonar los avisos colocados en cero.
    if (!cabezal && marcha.directo) cabezal = -1;
    return controles;
  }

  const controles = {
    a: (el: Objetivo, vars: Vars, opciones: OpcionesLinea = {}, donde?: Posicion) => agregar(el, vars, opciones, donde, false),
    desde: (el: Objetivo, vars: Vars, opciones: OpcionesLinea = {}, donde?: Posicion) => agregar(el, vars, opciones, donde, true),
    /** Varios pasos seguidos para el mismo elemento, en un solo tramo. */
    pasos: (el: Objetivo, lista: readonly Paso[], opciones: OpcionesLinea = {}, donde?: Posicion) => {
      if (!lista.length) return controles;
      const vars: Vars = Object.assign({}, ...lista.map(({ en, curva, ...cambios }) => cambios));
      return agregar(el, vars, opciones, donde, false, lista);
    },
    /** Marca un instante. Los tramos pueden colocarse con `@nombre`. */
    etiqueta: (nombre: string, donde?: Posicion) => { etiquetas.set(nombre, ubicar(donde)); return controles; },
    /** Ejecuta una función cuando la línea pasa por ese instante. Necesita al menos un tramo. */
    llamar: (fn: () => void, donde?: Posicion) => { avisos.push({ instante: ubicar(donde), fn }); fin = Math.max(fin, ubicar(donde)); return controles; },
    pausar,
    continuar,
    preparar,
    irA,
    reiniciar: () => irA(0).continuar(),
    get enPausa() { return pausada; },
    get duracion() { return fin; },
    get progreso() { return fin ? tiempo() / fin : 0; },
    set progreso(valor: number) { irA(Math.max(0, Math.min(1, valor)) * fin); },
    /** 1 es el ritmo normal, .5 la mitad y 2 el doble. */
    get velocidad() { return ritmo; },
    set velocidad(valor: number) {
      if (!(valor > 0)) return;
      ritmo = valor;
      if (marcha) for (const animacion of marcha.animaciones) animacion.updatePlaybackRate(marcha.directo ? valor : -valor);
    },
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
