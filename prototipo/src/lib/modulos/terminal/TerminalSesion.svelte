<script lang="ts">
  import { onMount } from 'svelte';
  import { Terminal } from '@xterm/xterm';
  import { FitAddon } from '@xterm/addon-fit';
  import '@xterm/xterm/css/xterm.css';
  import { abrir, cerrar, escribir, leer, redimensionar } from './servicio';
  import { gestoHumano, entradaPermitida, type SolicitudTerminal, type TerminalAbierta } from './modelo';

  let { solicitud, visible }: { solicitud: SolicitudTerminal; visible: boolean } = $props();
  let host: HTMLDivElement;
  let sesion = $state<TerminalAbierta | null>(null);
  let error = $state('');
  let finalizada = $state(false);
  let ajustar = () => {};
  $effect(() => { if (visible) ajustar(); });

  onMount(() => {
    let destruida = false, entradaHumana = false;
    let composicion = '';
    let esperaComposicion: ReturnType<typeof setTimeout>;
    let id = '';
    let timer: ReturnType<typeof setTimeout>;
    let raf = 0;
    let cola = Promise.resolve();
    const term = new Terminal({ scrollback: 500, fontFamily: 'monospace', fontSize: 14, cursorBlink: false, screenReaderMode: true, allowProposedApi: false, theme: {} });
    const fit = new FitAddon();
    term.loadAddon(fit);
    term.open(host);
    // onData también recibe respuestas automáticas a secuencias PTY: solo pasa el gesto real en curso.
    const eventos = ['keydown', 'keypress', 'paste', 'input', 'compositionend'];
    const autorizar = (e: Event) => {
      entradaHumana = gestoHumano(e);
      // IME puede emitir onData después del evento: solo se acepta el texto exacto confirmado por la persona.
      if (entradaHumana && (e.type === 'compositionend' || e.type === 'input')) {
        composicion = (e as InputEvent | CompositionEvent).data ?? '';
        clearTimeout(esperaComposicion); esperaComposicion = setTimeout(() => composicion = '', 100);
      }
      queueMicrotask(() => entradaHumana = false);
    };
    for (const nombre of eventos) host.addEventListener(nombre, autorizar, true);
    term.attachCustomKeyEventHandler(e => gestoHumano(e));
    const entrada = term.onData(texto => {
      if (!entradaPermitida(entradaHumana, texto, composicion) || !id || finalizada || destruida) return;
      composicion = ''; clearTimeout(esperaComposicion);
      if (new TextEncoder().encode(texto).length > 8192) { error = 'Pega hasta 8 KiB a la vez.'; return; }
      cola = cola.then(() => escribir(id, texto)).catch(e => { if (!destruida) error = String(e); });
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
        if (id) void redimensionar(id, cols, rows).catch(e => { if (!destruida) error = String(e); });
      });
    }
    ajustar = medir;
    const observer = new ResizeObserver(medir); observer.observe(host);
    async function sondear() {
      if (destruida) return;
      try {
        const salida = await leer(id);
        if (destruida) return;
        if (salida.bytes.length) await new Promise<void>(resolve => term.write(new Uint8Array(salida.bytes), resolve));
        if (destruida) return;
        if (salida.fin) { finalizada = true; await cerrar(id); return; }
        timer = setTimeout(sondear, visible ? 60 : 250);
      } catch (e) { if (!destruida) { error = String(e); finalizada = true; } }
    }
    void abrir(solicitud).then(async abierta => {
      id = abierta.id;
      if (destruida) { await cerrar(id); return; }
      sesion = abierta;
      await redimensionar(id, term.cols, term.rows);
      medir();
      if (visible) term.focus();
      void sondear();
    }).catch(e => { if (!destruida) error = String(e); });
    return () => {
      destruida = true; clearTimeout(timer); clearTimeout(esperaComposicion); cancelAnimationFrame(raf);
      observer.disconnect(); temas.disconnect(); entrada.dispose();
      for (const nombre of eventos) host.removeEventListener(nombre, autorizar, true);
      term.dispose();
      if (id) void cerrar(id).catch(() => {});
    };
  });
</script>

<section class="sesion" hidden={!visible} aria-label={sesion?.titulo ?? 'Abriendo terminal'}>
  <header><strong>{sesion?.titulo ?? (solicitud.proveedor ? `${solicitud.proveedor === 'codex' ? 'Codex' : 'Claude'} · ${solicitud.nombreCuenta}` : 'Terminal del proyecto')}</strong><span>{finalizada ? 'Proceso terminado' : 'Solo entrada manual'}</span></header>
  {#if sesion}<code class="carpeta">{sesion.carpeta}</code>{/if}
  {#if sesion?.cli}<p>CLI disponible: <code>{sesion.cli}</code> (variable QUIMERA_CLI). Para iniciar sesión, escribe el comando del proveedor: <code>{sesion.titulo.startsWith('Claude ·') ? 'claude auth login' : 'codex login'}</code>. {sesion.titulo.startsWith('Claude ·') ? 'Claude puede compartir el llavero del sistema; la carpeta separa su configuración de archivo.' : ''}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="pantalla" bind:this={host}></div>
</section>
<style>
  .sesion{display:flex;flex-direction:column;min-height:0;height:100%;gap:6px;background:var(--panel);color:var(--txt)}.sesion[hidden]{display:none}
  header{display:flex;flex-wrap:wrap;justify-content:space-between;gap:8px;border-bottom:1px solid var(--linea);padding:8px 0}strong{overflow-wrap:anywhere}header span,p,.carpeta{font-size:var(--f-sec);color:var(--txt2)}p{margin:0}.carpeta{overflow-wrap:anywhere;user-select:text}
  .pantalla{flex:1;min-height:120px;overflow:hidden;font-size:var(--f-base)}.pantalla :global(.xterm){height:100%;padding:4px}.pantalla :global(.xterm-viewport){overscroll-behavior:contain}
</style>
