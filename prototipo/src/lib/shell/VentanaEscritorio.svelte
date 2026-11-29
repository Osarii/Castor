<script lang="ts">
  import { flushSync, onMount, setContext, tick, untrack, type Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  import type { NombreIcono } from '$lib/iconos';
  import { escritorio, enfocarVentana, minimizarVentana, mostrarVentana, ventanasVisibles, terminarSalida } from './escritorio.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { limitarVentana, guardarVentana, repartirVentana, cabeMosaico, type Rectangulo, type Limites } from './ventanasModelo';
  import { cuadrosVentana, cuadrosRestaurar, despuesDePintar } from './movimiento';
  let { id, titulo, icono = 'panel', area, indice = 0, principal = false, trabajo = false, minimizada = false, alCerrar, children, estado, agente }: {
    id: string; titulo: string; icono?: NombreIcono; area: Limites; indice?: number; principal?: boolean; trabajo?: boolean;
    minimizada?: boolean; alCerrar?: () => void; children: Snippet;
    estado?: EstadoTarjeta; agente?: string;
  } = $props();
  let estrecha = $state(false);
  let mosaicoCompacto = $state(false);
  const compacta = $derived(estrecha || area.ancho < 640 || mosaicoCompacto);
  setContext('quimera:ventana-visible', () => !minimizada && (!compacta || escritorio.activa === id));
  let rect = $state<Rectangulo>({ x:0, y:0, ancho:0, alto:0 });
  let maximizada = $state(false);
  let montada = $state(false);
  let contenidoListo = $state(false);
  let cancelarContenido = () => {};
  let elemento: HTMLElement;
  let contorno: HTMLDivElement;
  let oculta = $state(false);
  let animacion: Animation | null = null;
  let opacidades: Animation[] = [];
  let vuelo = $state(false);
  let reversible = false;
  let interactuando = $state<'' | 'mover' | 'tamano'>('');
  let cuadroGesto = 0;
  let transicion = 0;
  let cerrando = $state(false);
  let anterior = false;
  let ultimaOrganizacion = -1;
  let ajusteManual: number | null = null;
  onMount(() => {
    const media = matchMedia('(max-width:720px)');
    const medir = () => estrecha = media.matches; medir(); media.addEventListener('change', medir);
    oculta = minimizada; anterior = minimizada; montada = true;
    if (minimizada) terminarSalida(id);
    // El marco y su animación se pintan antes de importar o montar las vistas pesadas.
    void tick().then(() => {
      if (!montada) return;
      if (!principal && !minimizada && !movimientoReducido()) {
        const botonBarra = document.querySelector<HTMLElement>(`[data-ventana="${id}"]`)?.getBoundingClientRect();
        const ventana = elemento.getBoundingClientRect();
        vuelo = true;
        animacion = elemento.animate(botonBarra ? cuadrosRestaurar(ventana, botonBarra) : [
          { transform:'translate3d(0,8px,0) scale(.97)', opacity:0 },
          { transform:'translate3d(0,0,0) scale(1)', opacity:1 },
        ], { duration:160, easing:'cubic-bezier(.2,.8,.2,1)' });
        const apertura = animacion;
        void apertura.finished.then(() => { if (animacion === apertura) { animacion = null; vuelo = false; } }).catch(() => {});
      }
    });
    return () => { montada = false; terminarSalida(id); cancelarContenido(); media.removeEventListener('change', medir); cancelAnimationFrame(cuadroGesto); animacion?.cancel(); opacidades.forEach(a => a.cancel()); };
  });
  $effect(() => {
    const ahora = minimizada;
    if (montada && !contenidoListo) { cancelarContenido(); if (!ahora) cancelarContenido = despuesDePintar(() => contenidoListo = true); }
    if (!montada || ahora === anterior) return;
    anterior = ahora;
    void transicionar(ahora);
  });
  async function transicionar(esconder: boolean) {
    const gestoActual = ++transicion;
    try {
      cerrando = false;
      const preparar = !esconder && !vuelo;
      if (preparar) elemento.style.visibility = 'hidden';
      if (!esconder) { oculta = false; await tick(); if (gestoActual !== transicion) { elemento.style.visibility = ''; return; } }
      if (reversible && vuelo && animacion && !movimientoReducido()) { animacion.reverse(); opacidades.forEach(a => a.reverse()); }
      else {
        animacion?.cancel(); opacidades.forEach(a => a.cancel()); vuelo = false;
        if (movimientoReducido() || !elemento) { oculta = esconder; elemento.style.visibility = ''; return; }
        const destino = document.querySelector<HTMLElement>(`[data-ventana="${id}"]`);
        const origen = elemento.getBoundingClientRect();
        const barra = destino?.getBoundingClientRect();
        if (!barra || !origen.width || !origen.height) { oculta = esconder; elemento.style.visibility = ''; return; }
        const visible = destino?.parentElement?.getBoundingClientRect() ?? barra;
        vuelo = true;
        reversible = true;
        // Minimizar responde al instante; al restaurar se deja pintar un cuadro lo que estaba oculto.
        if (!esconder) await new Promise<void>(listo => requestAnimationFrame(() => listo()));
        if (gestoActual !== transicion) { elemento.style.visibility = ''; return; }
        // Salida sin arranque lento; la entrada se hace opaca pronto para que se vea el movimiento entero.
        const ritmo: KeyframeAnimationOptions = { duration:esconder ? 280 : 200, fill:'both', easing:esconder ? 'cubic-bezier(.35,.15,.5,1)' : 'cubic-bezier(.2,.85,.25,1)' };
        animacion = elemento.animate(esconder ? cuadrosVentana(origen, barra, visible) : cuadrosRestaurar(origen, barra), ritmo);
        opacidades = [elemento.animate(esconder
          ? [{ opacity:1 }, { opacity:1, offset:.75 }, { opacity:0 }]
          : [{ opacity:0 }, { opacity:1, offset:.5 }, { opacity:1 }], ritmo)];
        if (preparar) elemento.style.visibility = '';
      }
      const actual = animacion;
      if (!actual) return;
      try { await actual.finished; }
      catch { return; }
      if (gestoActual === transicion && animacion === actual) {
        oculta = minimizada;
        await tick();
        if (gestoActual === transicion && animacion === actual) { actual.cancel(); opacidades.forEach(a => a.cancel()); opacidades = []; animacion = null; vuelo = false; }
      }
    } finally {
      if (gestoActual === transicion && esconder) untrack(() => terminarSalida(id));
    }
  }
  async function cerrarAnimado() {
    if (!alCerrar || cerrando) return;
    cerrando = true;
    reversible = false;
    ++transicion;
    if (!movimientoReducido() && elemento) {
      animacion?.cancel(); opacidades.forEach(a => a.cancel()); vuelo = true;
      animacion = elemento.animate([{ transform:'scale(1)' }, { transform:'scale(.97)' }], { duration:100, easing:'ease-in' });
      opacidades = [elemento.animate([{ opacity:1 }, { opacity:0 }], { duration:100, easing:'ease-in' })];
      const cierre = animacion;
      try { await cierre.finished; } catch { return; }
    }
    if (!cerrando) return;
    alCerrar(); devolverFoco();
  }
  $effect(() => {
    const a = { ancho:area.ancho, alto:area.alto }, distribucion = escritorio.distribucion;
    if (!a.ancho || !a.alto) return;
    untrack(() => {
      // Solo el marco nuevo consulta las visibles antes de publicar el reparto común.
      const ids = !rect.ancho ? ventanasVisibles() : distribucion.ids;
      if (!minimizada || !rect.ancho) {
        const siguiente = repartirVentana(rect, a, Math.max(1, ids.length), Math.max(0, ids.indexOf(id)), distribucion.revision, ajusteManual);
        if (Object.keys(siguiente).some(k => siguiente[k as keyof Rectangulo] !== rect[k as keyof Rectangulo])) rect = siguiente;
        mosaicoCompacto = !cabeMosaico(a, ids.length);
        if (distribucion.revision !== ultimaOrganizacion) maximizada = false;
      }
      ultimaOrganizacion = distribucion.revision;
    });
  });
  const estilo = $derived(maximizada ? 'inset:0;width:100%;height:100%' : `left:${rect.x}px;top:${rect.y}px;width:${rect.ancho}px;height:${rect.alto}px`);
  let gesto: { pointer: number; x:number; y:number; rect:Rectangulo; modo:'mover' | 'tamano'; final:Rectangulo } | null = null;
  function empezar(e: PointerEvent, modo: 'mover' | 'tamano') {
    if (e.button !== 0 || maximizada || compacta) return;
    enfocarVentana(id);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    if (minimizada) { mostrarVentana(id); }
    ++transicion; animacion?.cancel(); opacidades.forEach(a => a.cancel()); animacion = null; vuelo = false;
    gesto = { pointer:e.pointerId, x:e.clientX, y:e.clientY, rect:{...rect}, modo, final:{...rect} };
    interactuando = modo;
    contorno.style.width = `${rect.ancho}px`; contorno.style.height = `${rect.alto}px`;
    e.preventDefault();
  }
  function mover(e: PointerEvent) {
    if (!gesto || gesto.pointer !== e.pointerId) return;
    const dx = e.clientX - gesto.x, dy = e.clientY - gesto.y, r = gesto.rect;
    const siguiente = limitarVentana(gesto.modo === 'mover' ? {...r,x:r.x+dx,y:r.y+dy} : {...r,ancho:r.ancho+dx,alto:r.alto+dy},area);
    gesto.final = siguiente;
    if (!cuadroGesto) cuadroGesto = requestAnimationFrame(() => {
      cuadroGesto = 0;
      if (!gesto) return;
      if (gesto.modo === 'mover') elemento.style.transform = `translate3d(${gesto.final.x-gesto.rect.x}px,${gesto.final.y-gesto.rect.y}px,0)`;
      else { contorno.style.width = `${gesto.final.ancho}px`; contorno.style.height = `${gesto.final.alto}px`; }
    });
  }
  function terminar() {
    cancelAnimationFrame(cuadroGesto); cuadroGesto = 0;
    if (gesto) {
      const r = gesto.final;
      if (gesto.modo === 'mover') {
        const umbral = 18;
        flushSync(() => rect = { ...r, x: r.x < umbral ? 0 : area.ancho-r.x-r.ancho < umbral ? area.ancho-r.ancho : r.x,
          y: r.y < umbral ? 0 : area.alto-r.y-r.alto < umbral ? area.alto-r.alto : r.y });
        elemento.style.transform = '';
      } else rect = r;
      guardarVentana(id, rect);
      ajusteManual = escritorio.distribucion.revision;
    }
    gesto = null;
    interactuando = '';
  }
  function teclas(e: KeyboardEvent, modo: 'mover' | 'tamano') {
    if (!e.key.startsWith('Arrow') || maximizada || compacta) return;
    e.preventDefault(); e.stopPropagation(); enfocarVentana(id);
    if (cerrando) cerrando = false;
    if (minimizada) { mostrarVentana(id); }
    ++transicion; animacion?.cancel(); opacidades.forEach(a => a.cancel()); animacion = null; vuelo = false;
    const paso = e.shiftKey ? 40 : 12;
    const dx = e.key === 'ArrowLeft' ? -paso : e.key === 'ArrowRight' ? paso : 0;
    const dy = e.key === 'ArrowUp' ? -paso : e.key === 'ArrowDown' ? paso : 0;
    rect = limitarVentana(modo === 'mover' ? {...rect,x:rect.x+dx,y:rect.y+dy} : {...rect,ancho:rect.ancho+dx,alto:rect.alto+dy},area);
    guardarVentana(id, rect);
    ajusteManual = escritorio.distribucion.revision;
  }
  function devolverFoco() {
    void tick().then(() => (document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre') ?? document.querySelector<HTMLElement>('.barra-escritorio button'))?.focus());
  }
</script>

<section bind:this={elemento} class="ventana-escritorio" class:principal class:trabajo class:vuelo class:compacta class:inactiva-estrecha={compacta && escritorio.activa !== id && !minimizada} class:activa={escritorio.activa === id} class:minimizada={oculta} class:maximizada class:en-gesto={interactuando !== ''} class:moviendo={interactuando === 'mover'}
  aria-label="Ventana {titulo}" inert={cerrando || minimizada || (compacta && escritorio.activa !== id)} style="{estilo};z-index:{vuelo ? 40 : 10 + escritorio.orden.indexOf(id)}" onfocusin={() => enfocarVentana(id)} onpointerdowncapture={() => { if (cerrando) { cerrando = false; animacion?.cancel(); opacidades.forEach(a => a.cancel()); animacion = null; } if (minimizada) { mostrarVentana(id); } else enfocarVentana(id); }}>
  <div class="cristal" aria-hidden="true"></div>
  <div bind:this={contorno} class="contorno" aria-hidden="true"></div>
  <header class="ventana-cabecera">
    <button class="ventana-arrastre" aria-label="Mover ventana {titulo}" title="Arrastra para mover. También puedes usar las flechas del teclado."
      onpointerdown={(e) => empezar(e,'mover')} onpointermove={mover} onpointerup={terminar} onpointercancel={terminar}
      onkeydown={(e) => teclas(e,'mover')} ondblclick={() => maximizada = !maximizada}>
      <Icono nombre={icono} /><span>{titulo}</span>
    </button>
    {#if estado}<span class="estado-ventana {estado}"><IconoEstado {estado} /><span>{{ trabajando:'En curso', necesita:'Te necesita', hecha:'Terminada', error:'Error', dormida:'En pausa' }[estado]}</span></span>{/if}
    <div class="ventana-controles">
      <button aria-label="Minimizar {titulo}" title="Minimizar" onclick={() => { minimizarVentana(id); devolverFoco(); }}><Icono nombre="menos" /></button>
      <button aria-label={maximizada ? `Restaurar tamaño de ${titulo}` : `Maximizar ${titulo}`} title={maximizada ? 'Restaurar tamaño' : 'Maximizar'} aria-pressed={maximizada} onclick={() => maximizada = !maximizada}><Icono nombre="ajustar" /></button>
      {#if alCerrar}<button aria-label="Cerrar {titulo}" title="Cerrar panel" onclick={cerrarAnimado}><Icono nombre="cerrar" /></button>{/if}
    </div>
  </header>
  {#if agente}<div class="cuenta-agente"><Icono nombre="nodo" /><span>{agente}</span></div>{/if}
  <div class="ventana-contenido" aria-busy={!contenidoListo}>{#if contenidoListo}{@render children()}{:else}<p class="abriendo" role="status">Abriendo ventana…</p>{/if}</div>
  <button class="ventana-tamano" aria-label="Cambiar tamaño de {titulo}" title="Arrastra o usa las flechas para cambiar el tamaño"
    onpointerdown={(e) => empezar(e,'tamano')} onpointermove={mover} onpointerup={terminar} onpointercancel={terminar} onkeydown={(e) => teclas(e,'tamano')}>◢</button>
</section>

<style>
  .ventana-escritorio { position:absolute; display:flex; flex-direction:column; min-width:0; min-height:0; border-radius:var(--r-dialogo); background:transparent; isolation:isolate; transform-origin:center center; }
  .cristal { position:absolute; inset:0; z-index:-1; pointer-events:none; border:1px solid var(--linea2); border-radius:inherit; background:var(--glass-reflejo,none),var(--centro); box-shadow:var(--sombra-ventana); backdrop-filter:var(--glass-filter,none); -webkit-backdrop-filter:var(--glass-filter,none); }
  .vuelo { will-change:transform, opacity; }
  .vuelo .cristal { backdrop-filter:none; -webkit-backdrop-filter:none; box-shadow:none; background:var(--escritorio); }
  .abriendo { padding:16px; color:var(--txt2); font-size:var(--f-sec); }
  .contorno { display:none; position:absolute; left:0; top:0; z-index:2; box-sizing:border-box; pointer-events:none; border:2px solid var(--focus-line); border-radius:var(--r-dialogo); }
  .en-gesto:not(.moviendo) .contorno { display:block; }
  .activa .cristal { border-color:var(--focus-line); }
  .compacta { inset:0!important; width:100%!important; height:100%!important; }
  .compacta .ventana-tamano { display:none; }
  .inactiva-estrecha { display:none; }
  .minimizada { pointer-events:none; visibility:hidden; }
  .ventana-cabecera { flex-shrink:0; min-height:2.75rem; display:flex;flex-wrap:wrap; align-items:center; gap:6px; padding:3px 7px; border-bottom:1px solid var(--linea); background:var(--workspace-nav); border-radius:var(--r-dialogo) var(--r-dialogo) 0 0; }
  .activa .ventana-cabecera { background:var(--panel); }
  .ventana-arrastre { display:flex; align-items:center; gap:8px; flex:1; min-width:5rem; min-height:2rem; padding:0 5px; cursor:grab; touch-action:none; color:var(--txt2); font-size:var(--f-sec); font-weight:650; }
  .ventana-arrastre:active { cursor:grabbing; }
  .ventana-arrastre span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .ventana-arrastre :global(.ic) { width:14px; height:14px; color:var(--pri-t); }
  .estado-ventana{display:flex;align-items:center;gap:6px;flex:none;font-size:var(--f-sec);color:var(--txt2)}.estado-ventana.trabajando{color:var(--pri-t)}.estado-ventana.necesita{color:var(--atn)}.estado-ventana.hecha{color:var(--ok)}.estado-ventana.error{color:var(--rojo)}
  .estado-ventana :global(svg.estado.trabajando){animation:none}
  .cuenta-agente{display:flex;align-items:center;gap:8px;min-height:2rem;padding:4px 16px;background:var(--panel);border-bottom:1px solid var(--linea);font-size:var(--f-sec);color:var(--txt2)}.cuenta-agente span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.cuenta-agente :global(.ic){flex:none;width:14px;height:14px}
  @media(max-width:540px){.estado-ventana>span{display:none}}
  .ventana-controles { display:flex; gap:3px; }
  .ventana-controles button { display:grid; place-items:center; width:36px; height:36px; color:var(--txt2); border-radius:7px; transition:background-color var(--t-rapido),color var(--t-rapido); }
  .ventana-controles button:hover { background:var(--hover); color:var(--txt); }
  .ventana-controles :global(.ic) { width:13px; height:13px; }
  .ventana-contenido { container-type:inline-size; container-name:ventana; flex:1; min-height:0; min-width:0; overflow:auto; border-radius:0 0 var(--r-dialogo) var(--r-dialogo); }
  .trabajo .ventana-contenido { display:flex; overflow:hidden; }
  .trabajo .ventana-contenido :global(> main) { flex:1; min-width:0; min-height:0; background:transparent; }
  .ventana-tamano { position:absolute; bottom:0; right:1px; width:36px; height:36px; display:grid; place-items:end; padding:5px; font-size:.625rem; color:var(--txt2); cursor:nwse-resize; touch-action:none; }
  .maximizada .ventana-tamano { display:none; }
  @media(max-width:720px) {
    .ventana-escritorio { inset:0!important; width:100%!important; height:100%!important; }
    .ventana-tamano, .ventana-controles button:nth-child(2) { display:none; }
    .ventana-arrastre { cursor:default; }
  }
</style>
