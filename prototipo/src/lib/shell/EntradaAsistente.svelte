<script lang="ts">
  import { onMount, untrack, tick } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import Panda from '$lib/modulos/asistente/Panda.svelte';
  import { panda, guardarPanda } from '$lib/modulos/asistente/preferencias.svelte';
  import { TAM, choca, suelo, libre, recorrido, globo, junto, puedeMover, siguientePostura, reaccionAnterior, type Punto, type Rect, type Postura, type Hecho } from '$lib/modulos/asistente/paseo';
  import { accesibilidad } from '$lib/estado/accesibilidad.svelte';
  import { tareasVisibles, irTarea, abrirPestanaTarea } from '$lib/estado';

  const reducidoSistema = new MediaQuery('(prefers-reduced-motion: reduce)');
  let abierto = $state(false), montado = $state(false), foco = $state(false), visible = $state(false);
  let escribiendo = $state(false), modal = $state(false), arrastrando = $state(false), espacio = $state(true);
  let enfocado = $state(false);
  let interactuando = $state(false);
  let posicion = $state<Punto>({ x: panda.x, y: 100 }), limites = $state<Rect>({ x: 8, y: 80, width: 800, height: 500 });
  let postura = $state<Postura>('sentado'), izquierda = $state(false), aviso = $state<Hecho | null>(null);
  let boton = $state<HTMLButtonElement>(), burbuja = $state<HTMLDivElement>(), vuelo: Animation | null = null;
  let temporizador: ReturnType<typeof setTimeout> | undefined, paso = 0, ultimoAviso = 0;
  let inicio: Punto | null = null, origen: Punto = { x: panda.x, y: 100 }, arrastro = false;
  let dimensiones = $state({ width: 416, height: 420 });
  const anteriores = new Map<string, string>();
  const reducido = $derived(reducidoSistema.current || accesibilidad.reducirMovimiento);
  const activo = $derived(montado && visible && foco && !panda.oculto && !reducido);
  const pasea = $derived(puedeMover({ visible, foco, oculto: panda.oculto, reducido, escribiendo, modal, abierto, arrastrando, pasear: panda.pasear }) && montado && !enfocado && !interactuando && espacio);
  const ancla = $derived(globo(posicion, Math.min(dimensiones.width, limites.width), Math.min(dimensiones.height, limites.height), limites));
  const respaldo = $derived(panda.oculto || !espacio);
  let acompanando = false;

  function parar() {
    if (temporizador) clearTimeout(temporizador);
    temporizador = undefined;
    if (vuelo) {
      const r = boton?.getBoundingClientRect();
      vuelo.cancel(); vuelo = null;
      if (r) posicion = { x: r.x, y: r.y };
    }
    postura = 'sentado';
  }
  function medir() {
    const css = getComputedStyle(document.documentElement);
    const arriba = parseFloat(css.getPropertyValue('--borde-barra-superior')) || 72;
    const abajo = parseFloat(css.getPropertyValue('--borde-barra-inferior')) || 72;
    const area = document.querySelector('.espacio-ventanas')?.getBoundingClientRect();
    const x = Math.max(8, area?.left ?? 8), y = Math.max(arriba, area?.top ?? arriba);
    limites = { x, y, width: Math.max(0, Math.min(innerWidth - 8, area?.right ?? innerWidth - 8) - x), height: Math.max(0, Math.min(innerHeight - abajo, area?.bottom ?? innerHeight - abajo) - y) };
  }
  function obstaculos(): Rect[] {
    return Array.from(document.querySelectorAll<HTMLElement>('button, a, input, textarea, select, [contenteditable], [role="alert"], [role="status"], [role="dialog"], [role="menu"], .avisos-flotantes, .ventana-cabecera')).filter(el => !el.closest('[data-panda]') && !el.closest('[inert], [hidden]')).flatMap(el => {
      const r = el.getBoundingClientRect();
      return r.width && r.height && choca(limites, r) && getComputedStyle(el).visibility !== 'hidden' ? [{ x: r.x - 5, y: r.y - 5, width: r.width + 10, height: r.height + 10 }] : [];
    });
  }
  function apartar() {
    if (!montado || !visible || !foco || panda.oculto || interactuando) return;
    modal = !!document.querySelector('[aria-modal="true"], dialog[open], [role="menu"]');
    if (modal) { parar(); aviso = null; return; }
    medir();
    const obs = obstaculos();
    if (vuelo) parar();
    if (arrastrando) return;
    if (abierto && libre(posicion, limites, obs)) return;
    const p = suelo(posicion.x, limites, obs);
    espacio = !!p;
    if (p) posicion = p;
  }
  async function mover(destino: Punto, duracion?: number): Promise<boolean> {
    if (!boton || !activo || modal || arrastrando) return false;
    const ruta = recorrido(posicion, destino, limites, obstaculos());
    if (!ruta) return false;
    const longitud = ruta.reduce((s, p, i) => s + Math.hypot(p.x - (ruta[i - 1] ?? posicion).x, p.y - (ruta[i - 1] ?? posicion).y), 0);
    for (const p of ruta) {
      if (!activo || modal || escribiendo) return false;
      if (p.x === posicion.x && p.y === posicion.y) continue;
      izquierda = p.x < posicion.x; postura = 'caminando';
      const distancia = Math.hypot(p.x - posicion.x, p.y - posicion.y);
      const animacion = boton.animate([{ transform: `translate(${posicion.x}px,${posicion.y}px)` }, { transform: `translate(${p.x}px,${p.y}px)` }], { duration: (duracion ?? Math.min(1100, Math.max(180, longitud * 4))) * distancia / longitud, easing: 'linear', fill: 'forwards' });
      vuelo = animacion;
      try { await animacion.finished; } catch { return false; }
      posicion = p; animacion.cancel(); if (vuelo === animacion) vuelo = null;
    }
    postura = 'sentado'; return true;
  }
  function programar() {
    if (temporizador) clearTimeout(temporizador);
    temporizador = undefined;
    if (!pasea || aviso || vuelo) return;
    temporizador = setTimeout(async () => {
      temporizador = undefined;
      if (!pasea) return;
      apartar();
      const destino = suelo(posicion.x + (paso % 2 ? -140 : 140), limites, obstaculos());
      // El paseo permanece en el suelo; los rodeos se reservan para una acción confirmada.
      const ruta = destino && recorrido(posicion, destino, limites, obstaculos());
      if (destino && ruta?.every(p => p.y === posicion.y) && await mover(destino)) guardarPanda({ x: posicion.x });
      postura = siguientePostura(paso++);
      programar();
    }, 18000 + (paso % 3) * 11000);
  }
  function cerrar() { parar(); abierto = false; apartar(); queueMicrotask(() => (respaldo ? document.querySelector<HTMLElement>('[data-panda-acceso]') : boton)?.focus()); }
  function alternar() {
    parar(); aviso = null;
    if (abierto) cerrar();
    else {
      medir();
      if (respaldo) { const r = document.querySelector('[data-panda-acceso]')?.getBoundingClientRect(); if (r) posicion = { x: r.x, y: r.bottom + TAM }; }
      abierto = true;
    }
  }
  function teclado(e: KeyboardEvent) {
    if ((e.metaKey || e.ctrlKey) && e.altKey && !e.shiftKey && e.code === 'KeyP' && !e.repeat && !document.querySelector('[aria-modal="true"]')) { e.preventDefault(); alternar(); }
    if (e.key === 'Escape' && arrastrando) { cancelarArrastre(); e.preventDefault(); }
  }
  function tomar(e: PointerEvent) {
    if (e.button !== 0 || respaldo || acompanando) return;
    e.preventDefault(); parar(); inicio = { x: e.clientX, y: e.clientY }; origen = { ...posicion }; arrastro = false;
    boton?.setPointerCapture(e.pointerId);
  }
  function arrastrar(e: PointerEvent) {
    if (!inicio) return;
    const dx = e.clientX - inicio.x, dy = e.clientY - inicio.y;
    if (Math.hypot(dx, dy) < 5 && !arrastro) return;
    arrastro = true; arrastrando = true; aviso = null;
    const p = { x: Math.max(limites.x, Math.min(limites.x + limites.width - TAM, origen.x + dx)), y: Math.max(limites.y, Math.min(limites.y + limites.height - TAM, origen.y + dy)) };
    if (libre(p, limites, obstaculos())) posicion = p;
  }
  async function soltar() {
    if (!inicio) return;
    inicio = null; arrastrando = false;
    const p = suelo(posicion.x, limites, obstaculos());
    if (p) { if (reducido || !activo || !await mover(p, 250)) posicion = p; guardarPanda({ x: p.x }); }
    else espacio = false;
    programar();
  }
  function cancelarArrastre() { if (!inicio) return; inicio = null; arrastrando = false; posicion = origen; arrastro = true; apartar(); programar(); }
  function clic(e: MouseEvent) { if (arrastro && e.detail !== 0) { arrastro = false; return; } alternar(); }
  async function acompanar(destino: HTMLElement | null, vigente: () => boolean): Promise<boolean> {
    parar();
    await tick();
    if (!vigente()) return false;
    if (reducido || panda.oculto || !panda.pasear || !espacio) return true;
    if (!activo || modal || !boton) return false;
    acompanando = true;
    try {
    if (destino && destino.getClientRects().length) {
      const r = destino.getBoundingClientRect(), obs = obstaculos();
      const p = junto(r, posicion, limites, obs);
      if (!p || !await mover(p)) return false;
      izquierda = r.x + r.width / 2 < posicion.x + TAM / 2;
    }
    if (!vigente()) return false;
    postura = 'senalando';
    // Una señal breve usa el reloj de la animación; no agrega otro temporizador.
    const gesto = boton.animate([{ opacity: 1 }, { opacity: .8 }, { opacity: 1 }], { duration: 350 });
    vuelo = gesto;
    try { await gesto.finished; } catch { return false; }
    vuelo = null; postura = 'sentado';
    return vigente() && activo;
    } finally { acompanando = false; }
  }
  function irAviso() {
    if (!aviso) return;
    const tarea = tareasVisibles().find(t => t.proyecto.id === aviso?.proyecto && (t.id === aviso?.id || t.objetivo.tareas.some(f => `${t.id}:${f.id}` === aviso?.id)));
    aviso = null;
    if (tarea) { abrirPestanaTarea(tarea.id); irTarea(tarea.proyecto.id, tarea.id, 'fases'); }
  }
  $effect(() => {
    if (!montado) return;
    if (!pasea) untrack(parar); else untrack(programar);
  });
  $effect(() => { panda.abierto = abierto; panda.sinEspacio = !espacio; });
  $effect(() => { if (montado && visible && foco && !panda.oculto) untrack(apartar); });
  $effect(() => { if (!activo || !panda.pasear || escribiendo || modal) untrack(parar); });
  $effect(() => {
    if (!activo || !panda.reacciones) { aviso = null; return; }
    const hechos = tareasVisibles().flatMap(t => [
      { id: t.id, proyecto: t.proyecto.id, titulo: t.titulo, estado: t.estado },
      ...t.objetivo.tareas.map((f, i) => ({ id: `${t.id}:${f.id}`, proyecto: t.proyecto.id, titulo: `Fase ${i + 1} · ${t.titulo}`, estado: f.estado })),
    ]);
    const h = reaccionAnterior(anteriores, hechos);
    if (h && !untrack(() => abierto || escribiendo || modal || arrastrando || interactuando || !espacio || !!aviso) && Date.now() - ultimoAviso > 90000) {
      ultimoAviso = Date.now(); untrack(parar); aviso = h;
    }
    if (aviso && !hechos.some(h => h.id === aviso?.id && h.estado === aviso.estado)) { aviso = null; untrack(programar); }
  });
  $effect(() => {
    if (!burbuja) return;
    if (!visible || !foco) return;
    const observer = new ResizeObserver(([e]) => dimensiones = { width: e.target.getBoundingClientRect().width, height: e.target.getBoundingClientRect().height });
    observer.observe(burbuja); return () => observer.disconnect();
  });
  onMount(() => {
    montado = true; panda.disponible = true; foco = document.hasFocus(); visible = !document.hidden;
    const actualizar = () => { visible = !document.hidden; foco = document.hasFocus(); if (!visible || !foco) { parar(); inicio = null; arrastrando = false; interactuando = false; } else { apartar(); programar(); } };
    const entrada = () => {
      escribiendo = !!document.activeElement?.closest('input,textarea,select,[contenteditable]:not([contenteditable="false"]),[role="textbox"]');
      enfocado = document.activeElement === boton;
      if (escribiendo || enfocado) parar(); else programar();
      apartar();
    };
    const tamano = () => { if (visible && foco && !panda.oculto) apartar(); };
    const scroll = () => { if (activo && !abierto) apartar(); };
    window.addEventListener('focus', actualizar); window.addEventListener('blur', actualizar);
    document.addEventListener('visibilitychange', actualizar); document.addEventListener('focusin', entrada);
    document.addEventListener('focusout', entrada);
    window.addEventListener('resize', tamano); document.addEventListener('scroll', scroll, true);
    window.addEventListener('quimera:asistente', alternar);
    entrada();
    return () => { montado = false; panda.disponible = false; parar(); window.removeEventListener('quimera:asistente', alternar); window.removeEventListener('focus', actualizar); window.removeEventListener('blur', actualizar); document.removeEventListener('visibilitychange', actualizar); document.removeEventListener('focusin', entrada); document.removeEventListener('focusout', entrada); window.removeEventListener('resize', tamano); document.removeEventListener('scroll', scroll, true); };
  });
  $effect(() => {
    if (!activo) return;
    let pendiente = false;
    const revisar = () => {
      if (pendiente) return;
      pendiente = true;
      queueMicrotask(() => { pendiente = false; if (activo && !interactuando) { apartar(); programar(); } });
    };
    const cambios = new MutationObserver(cambios => {
      if (interactuando) return;
      if (cambios.some(c => c.target instanceof Element && !c.target.closest('[data-panda]') &&
        (c.type !== 'childList' || [...c.addedNodes, ...c.removedNodes].some(n => n instanceof Element && !n.matches('[data-panda]'))))) revisar();
    });
    cambios.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ['hidden', 'inert', 'aria-modal', 'open', 'class', 'style'] });
    const tomarControl = (e: PointerEvent) => {
      if (e.target instanceof Element && !e.target.closest('[data-panda]')) { interactuando = true; parar(); }
    };
    const devolverControl = () => { if (interactuando) { interactuando = false; revisar(); } };
    document.addEventListener('pointerdown', tomarControl, true); document.addEventListener('pointerup', devolverControl, true); document.addEventListener('pointercancel', devolverControl, true);
    return () => { cambios.disconnect(); document.removeEventListener('pointerdown', tomarControl, true); document.removeEventListener('pointerup', devolverControl, true); document.removeEventListener('pointercancel', devolverControl, true); };
  });
</script>

<svelte:window onkeydown={teclado} />
<div data-panda class:pausado={!activo}>
  {#if !respaldo}
    <button bind:this={boton} class="panda" class:tapado={modal || interactuando} style:transform={`translate(${posicion.x}px,${posicion.y}px)`} type="button" aria-label="Panda rojo · Abrir asistente" aria-expanded={abierto} aria-keyshortcuts="Control+Alt+P Meta+Alt+P" title="Tu panda · Abrir asistente · Arrastra para mover · Ctrl/⌘ + Alt + P" onpointerdown={tomar} onpointermove={arrastrar} onpointerup={soltar} onpointercancel={cancelarArrastre} onclick={clic}>
      <Panda {postura} {izquierda} animar={activo && panda.pasear && !escribiendo && !modal} />
    </button>
  {/if}
  {#if abierto}
    <div bind:this={burbuja} class="globo" style:max-width={`${limites.width}px`} style:transform={`translate(${ancla.x}px,${ancla.y}px)`}>
      {#await import('$lib/modulos/asistente/Asistente.svelte')}<p role="status">Abriendo asistente…</p><button onclick={cerrar}>Cerrar</button>{:then modulo}<modulo.default {cerrar} {acompanar} detener={parar} />{:catch}<p role="alert">No se pudo abrir el asistente.</p><button onclick={cerrar}>Cerrar</button>{/await}
    </div>
  {:else if aviso && !modal && !respaldo}
    <div bind:this={burbuja} class="globo reaccion" style:max-width={`${limites.width}px`} style:transform={`translate(${ancla.x}px,${ancla.y}px)`}>
      <p role="status">{aviso.estado === 'necesita' ? 'Esta tarea te necesita' : aviso.estado === 'fallida' ? 'Una fase falló' : 'Una fase terminó'}: {aviso.titulo}</p>
      <button onclick={irAviso}>Ir a Fases</button><button aria-label="Descartar reacción del panda" onclick={() => { aviso = null; programar(); }}>Descartar</button>
    </div>
  {/if}
</div>

<style>
  .panda{position:fixed;left:0;top:0;width:80px;height:80px;padding:0;border:0;background:none;z-index:54;pointer-events:none;touch-action:none;user-select:none;cursor:grab}
  .panda:active{cursor:grabbing}.panda:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px;border-radius:50%}.tapado{visibility:hidden}
  .globo{position:fixed;left:0;top:0;z-index:55;width:min(26rem,calc(100vw - 16px));max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px) - 16px);color:var(--txt)}
  .reaccion{padding:12px;background:var(--panel);border:1px solid var(--linea2);border-radius:var(--r-panel);box-shadow:var(--sombra-panel);font-size:var(--f-sec)}.reaccion p{margin:0 0 8px;overflow-wrap:anywhere}.reaccion button{margin-right:8px;padding:6px;border:1px solid var(--linea2);border-radius:var(--r-control)}
  button:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
  .pausado :global(svg *){animation:none!important}
  .pausado .panda{z-index:9}.panda:focus-visible{z-index:54}
</style>
