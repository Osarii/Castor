import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { sinSolapar, sondear } from '$lib/util/sondeo';
import { conPlazo } from '$lib/util/conPlazo';
import * as servicio from './servicio';
import { gestoHumano, entradaPermitida, type SolicitudTerminal, type TerminalAbierta } from './modelo';

export function montarSesion(host: HTMLDivElement, solicitud: SolicitudTerminal, eventos: {
  alAbrir: (sesion: TerminalAbierta) => void;
  alError: (error: string) => void;
  alFinalizar: () => void;
}) {
  let destruida = false;
  let eventoEntrada: Event | undefined;
  let composicion = '';
  let esperaComposicion: ReturnType<typeof setTimeout>;
  let id = '';
  let detenerSondeo = () => {};
  let visible = false, finalizada = false;
  let raf = 0;
  let cola = Promise.resolve();
  const term = new Terminal({ scrollback: 500, fontFamily: 'monospace', fontSize: 14, cursorBlink: false, screenReaderMode: true, allowProposedApi: false, theme: {} });
  const fit = new FitAddon();
  try { term.loadAddon(fit); term.open(host); }
  catch (e) { term.dispose(); throw e; }
  // onData también recibe respuestas automáticas a secuencias PTY: solo pasa el gesto real en curso.
  const eventosEntrada = ['keydown', 'keypress', 'paste', 'input', 'compositionend'];
  const autorizar = (e: Event) => {
    eventoEntrada = e;
    // IME puede emitir onData después del evento: solo se acepta el texto exacto confirmado por la persona.
    if (gestoHumano(e) && (e.type === 'compositionend' || e.type === 'input')) {
      composicion = (e as InputEvent | CompositionEvent).data ?? '';
      clearTimeout(esperaComposicion); esperaComposicion = setTimeout(() => composicion = '', 100);
    }
  };
  for (const nombre of eventosEntrada) host.addEventListener(nombre, autorizar, true);
  term.attachCustomKeyEventHandler(e => gestoHumano(e));
  const entrada = term.onData(texto => {
    // WebKit puede vaciar microtareas entre captura y destino; eventPhase dura todo el despacho.
    const entradaHumana = !!eventoEntrada && gestoHumano(eventoEntrada) && eventoEntrada.eventPhase !== Event.NONE;
    if (!entradaPermitida(entradaHumana, texto, composicion) || !id || finalizada || destruida) return;
    composicion = ''; clearTimeout(esperaComposicion);
    if (new TextEncoder().encode(texto).length > 8192) { eventos.alError('Pega hasta 8 KiB a la vez.'); return; }
    cola = cola.then(() => finalizada || destruida ? undefined : conPlazo(servicio.escribir(id, texto), 'La terminal no respondió a la entrada.')).catch(fallar);
  });
  const tema = () => {
    const css = getComputedStyle(host);
    const color = (n: string) => css.getPropertyValue(n).trim();
    term.options.fontSize = Math.round(parseFloat(css.fontSize));
    term.options.theme = { background: color('--panel'), foreground: color('--txt'), cursor: color('--pri'), selectionBackground: color('--sel'), black: color('--fondo'), red: color('--pri-t'), brightRed: color('--pri-t') };
    medir();
  };
  tema();
  const temas = new MutationObserver(tema);
  temas.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'data-theme', 'data-daltonismo', 'style'] });
  function medir() {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      if (destruida || !visible || host.clientWidth < 20 || host.clientHeight < 20) return;
      const size = fit.proposeDimensions();
      if (!size) return;
      const cols = Math.max(2, Math.min(400, size.cols)), rows = Math.max(1, Math.min(120, size.rows));
      if (term.cols === cols && term.rows === rows) return;
      term.resize(cols, rows);
      if (id && !finalizada) void conPlazo(servicio.redimensionar(id, cols, rows), 'La terminal no respondió al cambio de tamaño.').catch(fallar);
    });
  }
  const observer = new ResizeObserver(medir); observer.observe(host);
  const leerSalida = sinSolapar(async () => {
    if (destruida || finalizada || !visible) return;
    try {
      const salida = await conPlazo(servicio.leer(id), 'La terminal no respondió a la lectura.');
      if (destruida) return;
      if (salida.bytes.length) await new Promise<void>(resolve => term.write(new Uint8Array(salida.bytes), resolve));
      if (destruida) return;
      if (salida.fin) { finalizada = true; detenerSondeo(); eventos.alFinalizar(); await servicio.cerrar(id); }
    } catch (e) {
      fallar(e);
    }
  });
  function fallar(error: unknown) {
    if (destruida || finalizada) return;
    finalizada = true; detenerSondeo();
    eventos.alError(String(error)); eventos.alFinalizar();
    if (id) void servicio.cerrar(id).catch(() => {});
  }
  function actualizarVisibilidad(valor: boolean) {
    visible = valor;
    detenerSondeo();
    if (visible && id && !finalizada && !destruida) detenerSondeo = sondear(leerSalida, 60);
    if (visible) medir();
  }
  const apertura = servicio.abrir(solicitud).then(async abierta => {
    id = abierta.id;
    if (destruida || finalizada) { await servicio.cerrar(id); return; }
    eventos.alAbrir(abierta);
    void conPlazo(servicio.redimensionar(id, term.cols, term.rows), 'La terminal no respondió al cambio de tamaño.').catch(fallar);
    medir();
    if (visible) term.focus();
    actualizarVisibilidad(visible);
  });
  void conPlazo(apertura, 'La terminal tardó demasiado en abrirse.').catch(fallar);
  return { actualizarVisibilidad, destruir() {
    destruida = true; detenerSondeo(); clearTimeout(esperaComposicion); cancelAnimationFrame(raf);
    observer.disconnect(); temas.disconnect(); entrada.dispose();
    for (const nombre of eventosEntrada) host.removeEventListener(nombre, autorizar, true);
    term.dispose();
    if (id) void servicio.cerrar(id).catch(() => {});
  } };
}
