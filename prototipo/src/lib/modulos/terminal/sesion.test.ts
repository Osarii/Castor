import { expect, mock, spyOn, test } from 'bun:test';
import * as servicioTerminal from './servicio';

// Solo el adaptador gráfico se sustituye: se ejecutan la sesión y el sondeador reales.
let enviarEntrada: (texto: string) => void = () => {};
const pintados: number[][] = [];
let mediciones = 0;
let dimensiones = { cols: 100, rows: 30 };
mock.module('@xterm/xterm', () => ({ Terminal: class {
  cols = 80; rows = 24; options = {};
  loadAddon() {} open() {} attachCustomKeyEventHandler() {} focus() {} dispose() {}
  onData(escuchar: (texto: string) => void) { enviarEntrada = escuchar; return { dispose() {} }; }
  resize(cols: number, rows: number) { this.cols = cols; this.rows = rows; }
  write(bytes: Uint8Array, terminar: () => void) { pintados.push([...bytes]); terminar(); }
} }));
mock.module('@xterm/addon-fit', () => ({ FitAddon: class { proposeDimensions() { mediciones++; return dimensiones; } } }));
const { montarSesion } = await import('./sesion');

function prepararEntorno() {
  const frames = new Map<number, FrameRequestCallback>();
  let frameId = 0;
  const observadores = new Map<Element, () => void>();
  const doc = Object.assign(new EventTarget(), { hidden: false, documentElement: {} });
  const anteriores = new Map<string, PropertyDescriptor | undefined>();
  const entorno: Record<string, unknown> = {
    document: doc, window: {},
    getComputedStyle: () => ({ fontSize: '14px', getPropertyValue: () => '#000' }),
    requestAnimationFrame: (callback: FrameRequestCallback) => { frames.set(++frameId, callback); return frameId; },
    cancelAnimationFrame: (id: number) => { frames.delete(id); },
    MutationObserver: class { observe() {} disconnect() {} },
    ResizeObserver: class {
      constructor(private medir: () => void) {}
      observe(host: Element) { observadores.set(host, this.medir); }
      disconnect() { for (const [host, medir] of observadores) if (medir === this.medir) observadores.delete(host); }
    },
  };
  for (const [clave, valor] of Object.entries(entorno)) {
    anteriores.set(clave, Object.getOwnPropertyDescriptor(globalThis, clave));
    Object.defineProperty(globalThis, clave, { configurable: true, value: valor });
  }
  return { doc, redimensionar(host: Element) { observadores.get(host)?.(); }, pintar() {
    const pendientes = [...frames.values()]; frames.clear();
    for (const callback of pendientes) callback(0);
  }, restaurar() {
    for (const [clave, descriptor] of anteriores) {
      if (descriptor) Object.defineProperty(globalThis, clave, descriptor);
      else Reflect.deleteProperty(globalThis, clave);
    }
  } };
}

test('entrada humana, pausa sin solapar y cierre de la sesión', async () => {
  const { doc, pintar, restaurar } = prepararEntorno();
  pintados.length = 0; mediciones = 0;
  let lecturas = 0, cierres = 0, abiertas = 0, finalizadas = 0;
  let resolver: ((salida: { bytes: number[]; fin: boolean }) => void) | undefined;
  const errores: string[] = [];
  const entradas: string[] = [];
  const servicio = {
    abrir: async () => ({ id: 'sesion', titulo: 'Terminal', carpeta: '/proyecto', cli: null }),
    leer: async () => {
      lecturas++;
      return new Promise<{ bytes: number[]; fin: boolean }>(resolve => { resolver = resolve; });
    },
    cerrar: async () => { cierres++; },
    escribir: async (_id: string, texto: string) => { entradas.push(texto); }, redimensionar: async () => {},
  };
  const espias = [
    spyOn(servicioTerminal, 'abrir').mockImplementation(servicio.abrir),
    spyOn(servicioTerminal, 'leer').mockImplementation(servicio.leer),
    spyOn(servicioTerminal, 'cerrar').mockImplementation(servicio.cerrar),
    spyOn(servicioTerminal, 'escribir').mockImplementation(servicio.escribir),
    spyOn(servicioTerminal, 'redimensionar').mockImplementation(servicio.redimensionar),
  ];
  const host = Object.assign(new EventTarget(), { clientWidth: 100, clientHeight: 100 });
  const capturas = new Map<string, EventListener>();
  spyOn(host, 'addEventListener').mockImplementation((nombre, escuchar) => { capturas.set(nombre, escuchar as EventListener); });
  const sesion = montarSesion(host as unknown as HTMLDivElement,
    { clave: 'solicitud', repo: '/proyecto' }, {
      alAbrir: () => abiertas++, alError: e => errores.push(e), alFinalizar: () => finalizadas++,
    });
  try {
    await Bun.sleep(10);
    expect(abiertas).toBe(1); expect(lecturas).toBe(0);
    pintar(); expect(mediciones).toBe(0);
    const evento = { isTrusted: true, type: 'keydown', eventPhase: Event.AT_TARGET as number };
    capturas.get('keydown')!(evento as Event);
    // Un evento nativo permite un checkpoint de microtareas entre listeners de captura y destino.
    await Promise.resolve();
    enviarEntrada('a'); await Bun.sleep(1);
    expect(entradas).toEqual(['a']);
    evento.eventPhase = Event.NONE;
    enviarEntrada('\x1b[1;2R'); await Bun.sleep(1);
    expect(entradas).toEqual(['a']);
    capturas.get('keydown')!({ isTrusted: false, type: 'keydown', eventPhase: Event.AT_TARGET } as Event);
    enviarEntrada('sintética'); await Bun.sleep(1);
    expect(entradas).toEqual(['a']);
    sesion.actualizarVisibilidad(true);
    host.clientWidth = 0; pintar(); expect(mediciones).toBe(0);
    host.clientWidth = 100; sesion.actualizarVisibilidad(true); pintar();
    await Bun.sleep(10);
    expect(lecturas).toBe(1);
    expect(mediciones).toBe(1);
    expect(espias[4]).toHaveBeenCalledWith('sesion', 100, 30);
    sesion.actualizarVisibilidad(false);
    sesion.actualizarVisibilidad(true);
    await Bun.sleep(10);
    expect(lecturas).toBe(1);
    sesion.actualizarVisibilidad(false);
    resolver!({ bytes: [65], fin: false });
    await Bun.sleep(80);
    expect(lecturas).toBe(1); expect(cierres).toBe(0);
    expect(pintados).toEqual([[65]]);
    sesion.actualizarVisibilidad(true);
    await Bun.sleep(10);
    expect(lecturas).toBe(2);
    doc.hidden = true; doc.dispatchEvent(new Event('visibilitychange'));
    resolver!({ bytes: [], fin: false });
    await Bun.sleep(80);
    expect(lecturas).toBe(2);
    doc.hidden = false; doc.dispatchEvent(new Event('visibilitychange'));
    await Bun.sleep(10);
    expect(lecturas).toBe(3);
    resolver!({ bytes: [], fin: true });
    await Bun.sleep(80);
    expect(finalizadas).toBe(1); expect(cierres).toBe(1); expect(lecturas).toBe(3);
    expect(errores).toEqual([]);
  } finally {
    sesion.destruir();
    for (const espia of espias) espia.mockRestore();
    restaurar();
  }
});

test('cada ventana redimensiona y cierra su propia PTY; minimizar conserva la otra', async () => {
  const entorno = prepararEntorno();
  let abiertas = 0;
  const abrir = spyOn(servicioTerminal, 'abrir').mockImplementation(async () => ({ id: `pty-${++abiertas}`, titulo: 'Terminal', carpeta: '/proyecto', cli: null }));
  const cerrar = spyOn(servicioTerminal, 'cerrar').mockResolvedValue();
  const resize = spyOn(servicioTerminal, 'redimensionar').mockResolvedValue();
  const leer = spyOn(servicioTerminal, 'leer').mockResolvedValue({ bytes: [], fin: false });
  const hosts = [0, 1].map(() => Object.assign(new EventTarget(), { clientWidth: 300, clientHeight: 200 }) as unknown as HTMLDivElement);
  const sesiones = hosts.map((host, i) => montarSesion(host, { clave: `terminal-${i}` }, { alAbrir() {}, alError() {}, alFinalizar() {} }));
  try {
    await Bun.sleep(5);
    sesiones.forEach(s => s.actualizarVisibilidad(true)); entorno.pintar();
    await Bun.sleep(5); resize.mockClear();
    dimensiones = { cols: 120, rows: 40 };
    entorno.redimensionar(hosts[0]); entorno.pintar();
    await Bun.sleep(5);
    expect(resize.mock.calls).toEqual([['pty-1', 120, 40]]);
    sesiones[0].actualizarVisibilidad(false);
    expect(cerrar).not.toHaveBeenCalled();
    sesiones[1].destruir();
    expect(cerrar.mock.calls).toEqual([['pty-2']]);
    sesiones[0].actualizarVisibilidad(true); entorno.pintar();
    await Bun.sleep(5);
    expect(abiertas).toBe(2);
    expect(cerrar.mock.calls).toEqual([['pty-2']]);
    sesiones[0].destruir();
    expect(cerrar.mock.calls).toEqual([['pty-2'], ['pty-1']]);
  } finally {
    dimensiones = { cols: 100, rows: 30 };
    abrir.mockRestore(); cerrar.mockRestore(); resize.mockRestore(); leer.mockRestore(); entorno.restaurar();
  }
});

test('un fallo de apertura se informa y el siguiente intento abre otra sesión', async () => {
  const { restaurar } = prepararEntorno();
  const abrir = spyOn(servicioTerminal, 'abrir').mockRejectedValueOnce(new Error('Permiso denegado'))
    .mockResolvedValue({ id: 'nueva', titulo: 'Terminal', carpeta: '/proyecto', cli: null });
  const cerrar = spyOn(servicioTerminal, 'cerrar').mockResolvedValue();
  const resize = spyOn(servicioTerminal, 'redimensionar').mockResolvedValue();
  const leer = spyOn(servicioTerminal, 'leer').mockRejectedValue(new Error('Salida no disponible'));
  const errores: string[] = [], abiertas: string[] = [];
  const montar = () => montarSesion(Object.assign(new EventTarget(), { clientWidth: 0, clientHeight: 0 }) as unknown as HTMLDivElement,
    { clave: 'solicitud' }, { alError: e => errores.push(e), alAbrir: s => abiertas.push(s.id), alFinalizar() {} });
  let actual = montar();
  try {
    await Bun.sleep(5);
    expect(errores).toEqual(['Error: Permiso denegado']);
    actual.destruir(); actual = montar();
    await Bun.sleep(5);
    expect(abiertas).toEqual(['nueva']);
    actual.actualizarVisibilidad(true); await Bun.sleep(5);
    expect(errores).toEqual(['Error: Permiso denegado', 'Error: Salida no disponible']);
    expect(cerrar).toHaveBeenCalledWith('nueva');
  } finally {
    actual.destruir(); abrir.mockRestore(); cerrar.mockRestore(); resize.mockRestore(); leer.mockRestore(); restaurar();
  }
});

test('una apertura vencida muestra el error y cierra cualquier PTY que llegue después', async () => {
  const { restaurar } = prepararEntorno();
  const relojReal = globalThis.setTimeout;
  const acelerar = (...args: Parameters<typeof setTimeout>) => {
    if (args[1] === 15_000) args[1] = 5;
    return relojReal(...args);
  };
  const reloj = spyOn(globalThis, 'setTimeout').mockImplementation(Object.assign(acelerar, relojReal));
  let resolver!: (s: Awaited<ReturnType<typeof servicioTerminal.abrir>>) => void;
  const abrir = spyOn(servicioTerminal, 'abrir').mockImplementation(() => new Promise(resolve => resolver = resolve));
  const cerrar = spyOn(servicioTerminal, 'cerrar').mockResolvedValue();
  const errores: string[] = [], abiertas: string[] = [];
  const actual = montarSesion(Object.assign(new EventTarget(), { clientWidth: 0, clientHeight: 0 }) as unknown as HTMLDivElement,
    { clave: 'solicitud' }, { alError: e => errores.push(e), alAbrir: s => abiertas.push(s.id), alFinalizar() {} });
  try {
    await Bun.sleep(15);
    expect(errores).toEqual(['Error: La terminal tardó demasiado en abrirse.']);
    resolver({ id: 'vencida', titulo: 'Terminal', carpeta: '/proyecto', cli: null });
    await Bun.sleep(5);
    expect(abiertas).toEqual([]); expect(cerrar).toHaveBeenCalledWith('vencida');
  } finally { actual.destruir(); reloj.mockRestore(); abrir.mockRestore(); cerrar.mockRestore(); restaurar(); }
});

test('cerrar mientras abre libera el PTY tardío sin publicar una sesión desmontada', async () => {
  const { restaurar } = prepararEntorno();
  let resolver!: (s: Awaited<ReturnType<typeof servicioTerminal.abrir>>) => void;
  const abrir = spyOn(servicioTerminal, 'abrir').mockImplementation(() => new Promise(resolve => resolver = resolve));
  const cerrar = spyOn(servicioTerminal, 'cerrar').mockResolvedValue();
  const abiertas: string[] = [];
  const actual = montarSesion(Object.assign(new EventTarget(), { clientWidth: 0, clientHeight: 0 }) as unknown as HTMLDivElement,
    { clave: 'solicitud' }, { alError() {}, alAbrir: s => abiertas.push(s.id), alFinalizar() {} });
  try {
    actual.destruir();
    resolver({ id: 'tardia', titulo: 'Terminal', carpeta: '/proyecto', cli: null });
    await Bun.sleep(5);
    expect(abiertas).toEqual([]);
    expect(cerrar).toHaveBeenCalledWith('tardia');
  } finally { abrir.mockRestore(); cerrar.mockRestore(); restaurar(); }
});
