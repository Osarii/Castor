import { expect, mock, test } from 'bun:test';

let reducido = false;
mock.module('$lib/estado/accesibilidad.svelte', () => ({ movimientoReducido: () => reducido }));
const { a, curvas, curvaCss, desde, duraciones, flip, linea, linealCss, puedeAnimar } = await import('./animar');
const { momento, momentoSalida } = await import('./movimiento/momento');
const { posicion } = await import('./movimiento/linea');
const { ms } = await import('./movimiento/curvas');
const { diferencia } = await import('./movimiento/flip');
const { anunciarTransformacion, bucleLineal, crearAnimacion, duracion, fotograma } = await import('./movimiento/motor');
const { borde, duracionSalida } = await import('./movimiento/svelte');
const { geometriaOnda, progreso, rebotarConfirmacion, relleno } = await import('./movimiento/detalles');

test('las curvas empiezan en 0, terminan en 1 y las elásticas rebasan', () => {
  for (const c of [curvas.expoOut, curvas.expoInOut, (t: number) => curvas.backOut(t), (t: number) => curvas.elasticOut(t)]) {
    expect(c(0)).toBeCloseTo(0, 3); expect(c(1)).toBeCloseTo(1, 3);
  }
  const muestras = Array.from({ length: 50 }, (_, i) => curvas.elasticOut(i / 49));
  expect(Math.max(...muestras)).toBeGreaterThan(1);
});

test('linear() muestreado', () => {
  const css = linealCss(curvas.expoOut, 10);
  expect(css.startsWith('linear(0,')).toBe(true);
  expect(css.endsWith(',1)')).toBe(true);
});

test('las herramientas conservan el respaldo CSS y detectan soporte sin iniciar animaciones', async () => {
  const fuente = (await Bun.file(new URL('./animar.ts', import.meta.url)).text()).replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, '');
  expect(fuente).not.toMatch(/will-change|boxShadow|filter:|width:\s*`|top:/);
  expect(fuente).not.toMatch(/requestAnimationFrame|\.animate\(/);
  expect(curvaCss('expo.out')).toContain('cubic-bezier');
  expect(puedeAnimar()).toBe(false);
  expect(puedeAnimar({ animate() { throw new Error('No se debe iniciar una animación'); } } as unknown as Element)).toBe(true);
});

function simular() {
  const estilo = { transform: '', opacity: '', transformOrigin: '', willChange: '' };
  let visible: string | undefined;
  let rect = { left: 0, top: 0, width: 80, height: 50 };
  const corridas: { cuadros: Keyframe[]; opciones: KeyframeAnimationOptions; finalizar: () => void; cancelada: boolean; reversas: number }[] = [];
  const nodo = {
    style: estilo, isConnected: true, getBoundingClientRect: () => rect, querySelector: () => null,
    animate(cuadros: Keyframe[], opciones: KeyframeAnimationOptions) {
      const fin = Promise.withResolvers<void>();
      const corrida = { cuadros, opciones, finalizar: fin.resolve, cancelada: false, reversas: 0 };
      corridas.push(corrida);
      return {
        finished: fin.promise,
        cancel() { corrida.cancelada = true; visible = undefined; fin.reject(new Error('Cancelada')); },
        reverse() { corrida.reversas++; },
      };
    },
  } as unknown as HTMLElement;
  return {
    estilo, corridas, nodo,
    leer: () => ({ transform: visible || estilo.transform || 'none', opacity: estilo.opacity || '1', transformOrigin: '0 0' }) as CSSStyleDeclaration,
    mover: (left: number, width = rect.width) => { rect = { ...rect, left, width }; },
    mostrar: (transform: string) => { visible = transform; },
  };
}

async function conEstilos(fn: (estilos: Map<HTMLElement, ReturnType<typeof simular>>) => void | Promise<void>) {
  const original = globalThis.getComputedStyle;
  const estilos = new Map<HTMLElement, ReturnType<typeof simular>>();
  globalThis.getComputedStyle = (el) => estilos.get(el as HTMLElement)!.leer();
  try { await fn(estilos); }
  finally { globalThis.getComputedStyle = original; }
}

test('las entradas admiten .7 s y las salidas se acortan con un tope de .3 s', () => {
  expect(duraciones.entrada).toBe(duraciones.momento);
  expect(duracion({ dur: 1 })).toBe(.7);
  expect(duracion({ dur: 1 }, 'otra')).toBe(.45);
  expect(duracion({ dur: 1 }, 'salida')).toBe(.3);
  expect(duracion({ dur: .4 }, 'salida')).toBe(.26);
  expect(duracion({ dur: -.1 }, 'salida')).toBe(0);
  expect(duracionSalida(borde)).toBe(.27);
  expect(duracionSalida({ ...borde, durSalida: 1 })).toBe(.3);
});

test('la onda parte del clic o del centro y cubre la esquina más lejana', () => {
  const rect = { left: 40, top: 20, width: 80, height: 60 };
  expect(geometriaOnda(rect, { detail: 1, clientX: 50, clientY: 40 }))
    .toEqual({ x: 10, y: 20, radio: Math.hypot(70, 40) });
  expect(geometriaOnda(rect, { detail: 1, clientX: 120, clientY: 80 }))
    .toEqual({ x: 80, y: 60, radio: 100 });
  expect(geometriaOnda(rect, { detail: 0, clientX: 0, clientY: 0 }))
    .toEqual({ x: 40, y: 30, radio: 50 });
});

test('el progreso parte de cero, continúa desde el valor visible y no vuelve a cero al remontar', async () => conEstilos(estilos => {
  const el = simular(), nuevo = simular();
  for (const elemento of [el, nuevo]) estilos.set(elemento.nodo, elemento);
  const avance = { id: 'fase-1', valores: new Map<string, number>(), valor: .4 };
  const accion = progreso(el.nodo, avance);
  expect(el.corridas[0].cuadros).toEqual([{ transform: 'scaleX(0)' }, { transform: 'scaleX(0.4)' }]);
  expect(el.corridas[0].opciones.duration).toBeCloseTo(ms(.6));
  el.mostrar('scaleX(0.25)');
  accion.update({ ...avance, valor: .8 });
  expect(el.corridas[0].cancelada).toBe(true);
  expect(el.corridas[1].cuadros).toEqual([{ transform: 'scaleX(0.25)' }, { transform: 'scaleX(0.8)' }]);
  accion.destroy();
  const remontada = progreso(nuevo.nodo, { ...avance, valor: .8 });
  expect(nuevo.estilo.transform).toBe('scaleX(0.8)');
  expect(nuevo.corridas).toHaveLength(0);
  remontada.update({ ...avance, valor: .3 });
  expect(nuevo.corridas[0].cuadros).toEqual([{ transform: 'scaleX(0.8)' }, { transform: 'scaleX(0.3)' }]);
  remontada.destroy();
}));

test('el barrido retoma la pose visible al salir y conserva el foco visible con movimiento reducido', async () => conEstilos(estilos => {
  const barra = simular(), original = simular(), copia = simular();
  for (const el of [barra, original, copia]) estilos.set(el.nodo, el);
  let foco = false;
  const boton = Object.assign(new EventTarget(), {
    querySelector: () => barra.nodo,
    querySelectorAll: () => [original.nodo, copia.nodo],
    matches: (selector: string) => selector === ':focus-visible' && foco,
  });
  const anteriores = { matchMedia: globalThis.matchMedia, MutationObserver: globalThis.MutationObserver };
  Object.assign(globalThis, {
    matchMedia: () => ({ matches: true }),
    MutationObserver: class { observe() {} disconnect() {} },
  });
  const accion = relleno(boton as unknown as HTMLButtonElement);
  try {
    boton.dispatchEvent(Object.assign(new Event('pointerenter'), { pointerType: 'mouse' }));
    expect(barra.corridas[0].opciones.duration).toBeCloseTo(ms(duraciones.control));
    expect(copia.corridas[0].cuadros.at(-1)?.transform).toBe('translateY(0%)');
    barra.mostrar('scaleX(0.4)');
    boton.dispatchEvent(new Event('pointerleave'));
    expect(barra.corridas[0].cancelada).toBe(true);
    expect(barra.corridas[1].cuadros[0].transform).toBe('scaleX(0.4)');
    expect(barra.corridas[1].opciones.duration).toBeCloseTo(ms(duraciones.pulso));
    reducido = true;
    foco = true;
    boton.dispatchEvent(new Event('focus'));
    expect(barra.corridas).toHaveLength(2);
    expect(barra.estilo.transform).toBe('scaleX(1)');
    expect(original.estilo.transform).toBe('translateY(-120%)');
    expect(copia.estilo.transform).toBe('translateY(0%)');
  } finally {
    accion?.destroy();
    reducido = false;
    Object.assign(globalThis, anteriores);
  }
}));

test('con movimiento reducido la confirmación y el progreso van al estado final sin animación', () => {
  reducido = true;
  try {
    const barra = simular(), check = simular();
    const avance = { id: 'fase', valores: new Map<string, number>(), valor: .7 };
    const accion = progreso(barra.nodo, avance);
    accion.update({ ...avance, valor: 1 });
    rebotarConfirmacion(check.nodo);
    for (const el of [barra, check]) expect(el.corridas).toHaveLength(0);
    expect(barra.estilo.transform).toBe('scaleX(1)');
    expect(check.estilo.transform).toBe('');
  } finally { reducido = false; }
});

test('las vars solo generan transform y opacidad, con ejes de escala independientes', () => {
  const vars = { x: 12, y: -4, rotar: 30, escala: .9, escalaY: .7, opacidad: .3, width: 4 };
  expect(fotograma(vars)).toEqual({ transform: 'translate(12px, -4px) rotate(30deg) scale(0.9, 0.7)', opacity: .3 });
  expect(fotograma({ opacidad: 0 })).toEqual({ opacity: 0 });
  const el = simular(), cuadro = { opacity: .3, width: '50px', filter: 'blur(4px)' };
  crearAnimacion(el.nodo, [cuadro], { duration: 160 });
  expect(el.corridas[0].cuadros).toEqual([{ opacity: .3 }]);
});

test('el bucle lineal conserva los tiempos de los fotogramas', () => {
  const { nodo, corridas } = simular();
  const cuadros = [{ offset: 0, opacity: 0 }, { offset: .3, opacity: 1 }, { offset: 1, opacity: 0 }];
  bucleLineal(nodo, cuadros, 2);
  expect(corridas[0].cuadros).toEqual(cuadros);
  expect(corridas[0].opciones).toEqual({ duration: 2000, iterations: Infinity, easing: 'linear' });
});

test('las posiciones relativas cuentan el inicio anterior y el fin de la línea', () => {
  expect(posicion('<', .12, .45)).toBe(.12);
  expect(posicion('<0.05', .12, .45)).toBeCloseTo(.17);
  expect(posicion('+=0.04', .12, .45)).toBeCloseTo(.49);
  expect(posicion(undefined, .12, .45)).toBe(.45);
});

test('la línea programa posiciones, se invierte en marcha y libera sus animaciones', async () => conEstilos(async estilos => {
  const primero = simular(), segundo = simular();
  for (const elemento of [primero, segundo]) estilos.set(elemento.nodo, elemento);
  const secuencia = linea({ dur: duraciones.rapido, curva: 'power2.out' })
    .a(primero.nodo, { x: 24 })
    .desde(segundo.nodo, { opacidad: 0 }, {}, '<0.05');
  const terminado = secuencia.terminado;
  secuencia.reproducir().invertir();
  const [movimiento] = primero.corridas;
  expect(movimiento.opciones.endDelay).toBeCloseTo(ms(.05));
  expect(segundo.corridas[0].opciones.delay).toBeCloseTo(ms(.05));
  expect(segundo.corridas[0].opciones.fill).toBe('both');
  expect(movimiento.reversas).toBe(1);
  secuencia.matar();
  await terminado;
  expect(primero.estilo.willChange).toBe('');
  expect(segundo.corridas[0].cancelada).toBe(true);
}));

test('FLIP invierte el rectángulo anterior sobre el nuevo y lo anima al reposo', async () => conEstilos(async estilos => {
  const origen = { left: 10, top: 15, width: 30, height: 20 };
  expect(diferencia(origen, { left: 50, top: 65, width: 60, height: 80 }))
    .toEqual({ x: -40, y: -50, escalaX: .5, escalaY: .25 });
  expect(diferencia({ ...origen, width: 0 }, origen)).toBeUndefined();
  const el = simular();
  estilos.set(el.nodo, el);
  const movimiento = flip(el.nodo, () => el.mover(45));
  expect(el.corridas[0].cuadros[0].transform).toBe('translate(-45px, 0px) scale(1, 1)');
  el.corridas[0].finalizar();
  await movimiento.terminado;
  expect(el.estilo.transformOrigin).toBe('');
}));

test('el plegado conserva el ancho del contenido y se puede invertir en pleno FLIP', async () => conEstilos(async estilos => {
  const el = simular();
  estilos.set(el.nodo, el);
  const ida = flip(el.nodo, () => el.mover(45, 35), { soloTrasladar: true });
  expect(el.corridas[0].cuadros[0].transform).toBe('translate(-45px, 0px) scale(1, 1)');
  el.mover(20, 35);
  const vuelta = flip(el.nodo, () => el.mover(0, 80), { soloTrasladar: true });
  expect(el.corridas[0].cancelada).toBe(true);
  expect(el.corridas[1].cuadros[0].transform).toBe('translate(20px, 0px) scale(1, 1)');
  vuelta.matar();
  await Promise.all([ida.terminado, vuelta.terminado]);
}));

test('el escalonado se suma al retraso y comienza en el primer elemento', async () => conEstilos(async estilos => {
  const lista = [simular(), simular(), simular()];
  lista.forEach(el => estilos.set(el.nodo, el));
  const movimiento = desde(lista.map(el => el.nodo), { x: 4 }, { retraso: .05, escalonar: .03 });
  lista.forEach((el, i) => expect(el.corridas[0].opciones.delay).toBeCloseTo(ms(.05 + i * .03)));
  movimiento.matar();
  await movimiento.terminado;
}));

test('al reemplazar una animación se usa la transformación visible antes de cancelarla', async () => conEstilos(async estilos => {
  const el = simular();
  estilos.set(el.nodo, el);
  const primero = a(el.nodo, { x: 20 });
  el.mostrar('matrix(1, 0, 0, 1, 12, 0)');
  const segundo = desde(el.nodo, { x: 100 });
  expect(el.corridas[0].cancelada).toBe(true);
  expect(el.corridas[1].cuadros[0].transform).toBe('matrix(1, 0, 0, 1, 12, 0)');
  expect(el.estilo.willChange).toBe('transform');
  el.corridas[1].finalizar();
  await Promise.all([primero.terminado, segundo.terminado]);
  expect(el.estilo.willChange).toBe('');
}));

test('reemplazar transform conserva la opacidad que ya se estaba animando', async () => conEstilos(async estilos => {
  const el = simular();
  estilos.set(el.nodo, el);
  const primero = a(el.nodo, { x: 20, opacidad: .4 });
  const segundo = a(el.nodo, { x: 45 });
  expect(el.corridas[0].cancelada).toBe(true);
  expect(el.corridas[1].cancelada).toBe(false);
  el.corridas[1].finalizar();
  await Promise.resolve();
  expect(el.estilo.opacity).toBe('0.4');
  expect(el.estilo.willChange).toBe('transform');
  segundo.matar();
  await primero.terminado;
}));

test('con movimiento reducido aplica los finales y resuelve sin programar animaciones', async () => conEstilos(async estilos => {
  const el = simular();
  estilos.set(el.nodo, el);
  reducido = true;
  try {
    const directo = a(el.nodo, { escala: .97 });
    expect(el.estilo.transform).toBe('scale(0.97, 0.97)');
    await directo.terminado;
    await desde(el.nodo, { opacidad: 0 }).terminado;
    await linea().a(el.nodo, { opacidad: .3 }).reproducir().terminado;
    await flip(el.nodo, () => el.mover(70)).terminado;
    expect(el.estilo.opacity).toBe('0.3');
    expect(el.nodo.getBoundingClientRect().left).toBe(70);
    expect(el.corridas).toHaveLength(0);
  } finally { reducido = false; }
}));

test('los tokens de Movimiento 2.0 se expresan en tiempo real', () => {
  const { pulso, control, panel, momento, salida, confirmar } = duraciones;
  expect([pulso, control, panel, momento, salida, confirmar].map(ms)).toEqual([240, 280, 420, 600, 300, 450]);
});

test('un momento hace FLIP, enmascara el título y solapa contenido y acciones', async () => conEstilos(estilos => {
  const superficie = simular(), lateral = simular(), titulo = simular(), subtitulo = simular(), contenido = simular(), acciones = simular();
  const capas = [superficie, lateral, titulo, subtitulo, contenido, acciones];
  for (const el of capas) estilos.set(el.nodo, el);
  Object.assign(titulo.nodo, { offsetHeight: 20 });
  const cabecera = { querySelector: (selector: string) => selector === '[data-texto-titulo]' ? titulo.nodo : subtitulo.nodo } as HTMLElement;
  const animacion = momento(superficie.nodo, {
    lateral: lateral.nodo, cabecera, contenido: contenido.nodo, acciones: acciones.nodo,
    origen: { left: 10, top: 15, width: 20, height: 25 },
  });
  expect(capas.map(el => el.corridas[0].opciones.delay)).toEqual([0, 60, 120, 120, 180, 180]);
  expect(superficie.corridas[0].cuadros[0]).toEqual({ transform: 'translate(10px, 15px) scale(0.25, 0.5)', opacity: 0 });
  expect(lateral.corridas[0].cuadros[0].transform).toBe('translate(-16px, 0px)');
  expect(titulo.corridas[0].cuadros[0].transform).toBe('translate(0px, 21px)');
  expect(contenido.corridas[0].cuadros[0].transform).toBe('translate(0px, 16px)');
  animacion.matar();
}));

test('cerrar e invertir a mitad del momento toma la transformación y opacidad visibles', async () => conEstilos(async estilos => {
  const superficie = simular(), velo = simular(), contenido = simular();
  for (const el of [superficie, velo, contenido]) estilos.set(el.nodo, el);
  const origen = { left: 10, top: 15, width: 20, height: 25 };
  const entrada = momento(superficie.nodo, { origen, velo: velo.nodo, contenido: contenido.nodo });
  superficie.mostrar('matrix(0.6, 0, 0, 0.7, 6, 10)');
  superficie.estilo.opacity = '0.6';
  contenido.mostrar('translate(0px, 11px)');
  const salida = momentoSalida(superficie.nodo, { origen, velo: velo.nodo });
  expect(superficie.corridas[0].cancelada).toBe(true);
  const regreso = superficie.corridas[1];
  expect(regreso.cuadros[0]).toEqual({ transform: 'matrix(0.6, 0, 0, 0.7, 6, 10)', opacity: .6 });
  expect(regreso.cuadros[1]).toEqual(superficie.corridas[0].cuadros[0]);
  expect(regreso.opciones.duration).toBe(300);
  expect(contenido.corridas[1].cuadros.map(cuadro => cuadro.transform)).toEqual(['translate(0px, 11px)', 'translate(0px, 11px)']);
  superficie.mostrar('matrix(0.5, 0, 0, 0.6, 8, 12)');
  superficie.estilo.opacity = '0.45';
  const regresoInvertido = momento(superficie.nodo, { origen, velo: velo.nodo, contenido: contenido.nodo });
  expect(regreso.cancelada).toBe(true);
  expect(superficie.corridas[2].cuadros[0]).toEqual({ transform: 'matrix(0.5, 0, 0, 0.6, 8, 12)', opacity: .45 });
  regresoInvertido.matar();
  await Promise.all([entrada.terminado, salida.terminado, regresoInvertido.terminado]);
  expect(superficie.estilo.willChange).toBe('');
}));

test('con movimiento reducido el momento y su salida solo funden durante 120 ms', async () => conEstilos(async estilos => {
  const superficie = simular(), contenido = simular(), velo = simular();
  for (const el of [superficie, contenido, velo]) estilos.set(el.nodo, el);
  reducido = true;
  try {
    const entrada = momento(superficie.nodo, { contenido: contenido.nodo, velo: velo.nodo });
    for (const el of [superficie, velo]) {
      expect(el.corridas[0].cuadros).toEqual([{ opacity: 0 }, { opacity: 1 }]);
      expect(el.corridas[0].opciones.duration).toBe(120);
    }
    expect(contenido.corridas).toHaveLength(0);
    const salida = momentoSalida(superficie.nodo, { velo: velo.nodo });
    expect(superficie.corridas[1].cuadros).toEqual([{ opacity: 1 }, { opacity: 0 }]);
    expect(superficie.corridas[1].opciones.duration).toBe(120);
    salida.matar();
    await Promise.all([entrada.terminado, salida.terminado]);
  } finally { reducido = false; }
}));


test('la pista de composición se libera cuando terminan todos los movimientos del nodo', () => {
  const el = simular();
  el.estilo.willChange = 'auto';
  const primero = anunciarTransformacion(el.nodo);
  const segundo = anunciarTransformacion(el.nodo);
  expect(el.estilo.willChange).toBe('transform');
  primero();
  primero();
  expect(el.estilo.willChange).toBe('transform');
  segundo();
  expect(el.estilo.willChange).toBe('auto');
});
