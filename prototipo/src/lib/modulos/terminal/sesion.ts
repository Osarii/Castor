import { Terminal } from '@xterm/xterm';
import { FitAddon } from '@xterm/addon-fit';
import { conPlazo } from '$lib/util/conPlazo';
import * as servicio from './servicio';
import type { SalidaTerminal } from './servicio';
import { gestoHumano, entradaPermitida, type SolicitudTerminal, type TerminalAbierta } from './modelo';
import { entradaComando } from './comandoTerminalModelo';

function decodificarBase64(b64: string): Uint8Array {
  if (!b64) return new Uint8Array(0);
  const bin = atob(b64);
  const bytes = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) bytes[i] = bin.charCodeAt(i);
  return bytes;
}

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
  let visible = false, finalizada = false;
  let raf = 0;
  let cola = Promise.resolve();
  let colaSalida = Promise.resolve();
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
    escribir(texto);
  });
  function escribir(texto: string) {
    cola = cola.then(() => finalizada || destruida ? undefined : conPlazo(servicio.escribir(id, texto), 'La terminal no respondió a la entrada.')).catch(fallar);
  }
  const tema = () => {
    const css = getComputedStyle(host);
    const color = (n: string) => css.getPropertyValue(n).trim();
    term.options.fontSize = Math.round(parseFloat(css.fontSize));
    term.options.theme = { background: css.backgroundColor, foreground: color('--txt'), cursor: color('--txt'), selectionBackground: color('--sel'), black: color('--fondo'), red: color('--pri-t'), brightRed: color('--pri-t') };
    medir();
  };
  tema();
  const temas = new MutationObserver(tema);
  temas.observe(document.documentElement, { attributes: true, attributeFilter: ['class', 'data-theme', 'data-tema', 'data-daltonismo', 'data-escala-texto'] });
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
  function recibirSalida(salida: SalidaTerminal) {
    if (destruida || finalizada) return;
    colaSalida = colaSalida.then(async () => {
      if (destruida || finalizada) return;
      const bytes = decodificarBase64(salida.datos);
      if (bytes.length) await new Promise<void>(resolve => term.write(bytes, resolve));
      if (destruida || finalizada) return;
      if (salida.fin) {
        finalizada = true;
        eventos.alFinalizar();
        if (id) await servicio.cerrar(id);
      }
    }).catch(fallar);
  }
  function fallar(error: unknown) {
    if (destruida || finalizada) return;
    finalizada = true;
    eventos.alError(String(error)); eventos.alFinalizar();
    if (id) void servicio.cerrar(id).catch(() => {});
  }
  function actualizarVisibilidad(valor: boolean) {
    visible = valor;
    if (visible) medir();
  }
  const apertura = servicio.abrir(solicitud, recibirSalida).then(async abierta => {
    id = abierta.id;
    if (destruida || finalizada) { await servicio.cerrar(id); return; }
    eventos.alAbrir(abierta);
    void conPlazo(servicio.redimensionar(id, term.cols, term.rows), 'La terminal no respondió al cambio de tamaño.').catch(fallar);
    medir();
    if (visible && !solicitud.comando) term.focus();
  });
  void conPlazo(apertura, 'La terminal tardó demasiado en abrirse.').catch(fallar);
  return { actualizarVisibilidad, ejecutarComando(evento: Event, texto: string) {
    if (!gestoHumano(evento) || !id || finalizada || destruida) return false;
    const entrada = entradaComando(texto);
    if (!entrada) return false;
    escribir(entrada);
    term.focus();
    return true;
  }, destruir() {
    destruida = true; clearTimeout(esperaComposicion); cancelAnimationFrame(raf);
    observer.disconnect(); temas.disconnect(); entrada.dispose();
    for (const nombre of eventosEntrada) host.removeEventListener(nombre, autorizar, true);
    term.dispose();
    if (id) void servicio.cerrar(id).catch(() => {});
  } };
}
