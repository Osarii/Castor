<script lang="ts">
  import { onMount, tick, untrack, type Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { escritorio, enfocarVentana, minimizarVentana, mostrarPrincipal, abrirPanel, type Aplicacion } from './escritorio.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { colocarVentana, limitarVentana, leerVentana, guardarVentana, type Rectangulo, type Limites } from './ventanasModelo';
  import { cuadrosGenio } from './movimiento';
  let { id, titulo, icono = 'panel', area, indice = 0, principal = false, minimizada = false, alCerrar, children }: {
    id: string; titulo: string; icono?: NombreIcono; area: Limites; indice?: number; principal?: boolean;
    minimizada?: boolean; alCerrar?: () => void; children: Snippet;
  } = $props();
  let rect = $state<Rectangulo>({ x:0, y:0, ancho:0, alto:0 });
  let maximizada = $state(false);
  let montada = $state(false);
  let elemento: HTMLElement;
  let oculta = $state(false);
  let animacion: Animation | null = null;
  let vuelo = $state(false);
  let transicion = 0;
  let cerrando = false;
  let anterior = false;
  let ultimaOrganizacion = -1;
  let inicio = true;
  onMount(() => {
    oculta = minimizada; anterior = minimizada; montada = true;
    if (!principal && !minimizada && !movimientoReducido()) {
      const botonBarra = document.querySelector<HTMLElement>(`[data-ventana="${id}"]`)?.getBoundingClientRect();
      const ventana = elemento.getBoundingClientRect();
      const dx = botonBarra ? botonBarra.left + botonBarra.width / 2 - ventana.left - ventana.width / 2 : 0;
      const dy = botonBarra ? botonBarra.top + botonBarra.height / 2 - ventana.top - ventana.height / 2 : 8;
      animacion = elemento.animate([
        { transform:`translate(${dx}px, ${dy}px) scale(.18)`, opacity:0, offset:0 },
        { transform:'translate(0, 0) scale(.96)', opacity:1, offset:.65 },
        { transform:'translate(0, 0) scale(1.015)', opacity:1, offset:.84 },
        { transform:'none', opacity:1, offset:1 },
      ], { duration:340, easing:'cubic-bezier(.2,.75,.2,1)' });
      void animacion.finished.catch(() => {});
    }
    return () => animacion?.cancel();
  });
  $effect(() => {
    const ahora = minimizada;
    if (!montada || ahora === anterior) return;
    anterior = ahora;
    void transicionar(ahora);
  });
  async function transicionar(esconder: boolean) {
    const gestoActual = ++transicion;
    if (vuelo && animacion && !movimientoReducido()) { animacion.reverse(); return; }
    animacion?.cancel(); vuelo = false;
    if (movimientoReducido() || !elemento) { oculta = esconder; return; }
    if (!esconder) { oculta = false; await tick(); if (gestoActual !== transicion) return; }
    const destino = document.querySelector<HTMLElement>(`[data-ventana="${id}"]`);
    const origen = elemento.getBoundingClientRect();
    const barra = destino?.getBoundingClientRect();
    if (!barra || !origen.width || !origen.height) { oculta = esconder; return; }
    vuelo = true;
    animacion = elemento.animate(cuadrosGenio(origen, barra),
      { duration:420, fill:'both', direction: esconder ? 'normal' : 'reverse', easing:'linear' });
    const actual = animacion;
    try { await actual.finished; }
    catch { return; }
    if (animacion === actual) {
      oculta = minimizada;
      await tick();
      if (animacion === actual) { actual.cancel(); animacion = null; vuelo = false; }
    }
  }
  async function cerrarAnimado() {
    if (!alCerrar || cerrando) return;
    cerrando = true;
    if (!movimientoReducido() && elemento) {
      animacion?.cancel(); vuelo = false;
      animacion = elemento.animate([{ transform:'scale(1)', opacity:1 }, { transform:'scale(.94)', opacity:0 }], { duration:140, easing:'ease-in' });
      try { await animacion.finished; } catch { if (!cerrando) return; }
    }
    if (!cerrando) return;
    alCerrar(); devolverFoco();
  }
  $effect(() => {
    const a = { ancho:area.ancho, alto:area.alto }, organizar = escritorio.organizar;
    if (!montada || !a.ancho || !a.alto) return;
    untrack(() => {
      if (organizar !== ultimaOrganizacion || !rect.ancho) {
        rect = limitarVentana((inicio && leerVentana(id)) || colocarVentana(a,indice,principal), a); maximizada = false; inicio = false;
      } else rect = limitarVentana(rect,a);
      ultimaOrganizacion = organizar;
    });
  });
  const estilo = $derived(maximizada ? 'inset:0;width:100%;height:100%' : `left:${rect.x}px;top:${rect.y}px;width:${rect.ancho}px;height:${rect.alto}px`);
  let gesto: { pointer: number; x:number; y:number; rect:Rectangulo; modo:'mover' | 'tamano'; final:Rectangulo } | null = null;
  function empezar(e: PointerEvent, modo: 'mover' | 'tamano') {
    if (e.button !== 0 || maximizada || window.innerWidth <= 720) return;
    enfocarVentana(id);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    if (minimizada) { if (principal) mostrarPrincipal(); else abrirPanel(id as Aplicacion); }
    animacion?.cancel(); vuelo = false;
    gesto = { pointer:e.pointerId, x:e.clientX, y:e.clientY, rect:{...rect}, modo, final:{...rect} };
    e.preventDefault();
  }
  function mover(e: PointerEvent) {
    if (!gesto || gesto.pointer !== e.pointerId) return;
    const dx = e.clientX - gesto.x, dy = e.clientY - gesto.y, r = gesto.rect;
    const siguiente = limitarVentana(gesto.modo === 'mover' ? {...r,x:r.x+dx,y:r.y+dy} : {...r,ancho:r.ancho+dx,alto:r.alto+dy},area);
    gesto.final = siguiente;
    if (gesto.modo === 'mover') elemento.style.transform = `translate3d(${siguiente.x-r.x}px,${siguiente.y-r.y}px,0)`;
    else rect = siguiente;
  }
  function terminar() {
    if (gesto) {
      const r = gesto.final;
      if (gesto.modo === 'mover') {
        const umbral = 18;
        rect = { ...r, x: r.x < umbral ? 0 : area.ancho-r.x-r.ancho < umbral ? area.ancho-r.ancho : r.x,
          y: r.y < umbral ? 0 : area.alto-r.y-r.alto < umbral ? area.alto-r.alto : r.y };
        elemento.style.transform = '';
      }
      guardarVentana(id, rect);
    }
    gesto = null;
  }
  function teclas(e: KeyboardEvent, modo: 'mover' | 'tamano') {
    if (!e.key.startsWith('Arrow') || maximizada) return;
    e.preventDefault(); e.stopPropagation(); enfocarVentana(id);
    if (cerrando) cerrando = false;
    if (minimizada) { if (principal) mostrarPrincipal(); else abrirPanel(id as Aplicacion); }
    animacion?.cancel(); animacion = null; vuelo = false;
    const paso = e.shiftKey ? 40 : 12;
    const dx = e.key === 'ArrowLeft' ? -paso : e.key === 'ArrowRight' ? paso : 0;
    const dy = e.key === 'ArrowUp' ? -paso : e.key === 'ArrowDown' ? paso : 0;
    rect = limitarVentana(modo === 'mover' ? {...rect,x:rect.x+dx,y:rect.y+dy} : {...rect,ancho:rect.ancho+dx,alto:rect.alto+dy},area);
    guardarVentana(id, rect);
  }
  function devolverFoco() {
    void tick().then(() => (document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre') ?? document.querySelector<HTMLElement>('.barra-escritorio button'))?.focus());
  }
</script>

<section bind:this={elemento} class="ventana-escritorio" class:principal class:activa={escritorio.activa === id} class:minimizada={oculta} class:maximizada class:en-vuelo={vuelo}
  aria-label="Ventana {titulo}" style="{estilo};z-index:{10 + escritorio.orden.indexOf(id)}" onpointerdowncapture={() => { if (cerrando) { cerrando = false; animacion?.cancel(); animacion = null; } if (minimizada) { if (principal) mostrarPrincipal(); else abrirPanel(id as Aplicacion); } else enfocarVentana(id); }}>
  <header class="ventana-cabecera">
    <button class="ventana-arrastre" aria-label="Mover ventana {titulo}" title="Arrastra para mover. También puedes usar las flechas del teclado."
      onpointerdown={(e) => empezar(e,'mover')} onpointermove={mover} onpointerup={terminar} onpointercancel={terminar}
      onkeydown={(e) => teclas(e,'mover')} ondblclick={() => maximizada = !maximizada}>
      <Icono nombre={icono} /><span>{titulo}</span>
    </button>
    <div class="ventana-controles">
      <button aria-label="Minimizar {titulo}" title="Minimizar" onclick={() => { minimizarVentana(id); devolverFoco(); }}><Icono nombre="menos" /></button>
      <button aria-label={maximizada ? `Restaurar tamaño de ${titulo}` : `Maximizar ${titulo}`} title={maximizada ? 'Restaurar tamaño' : 'Maximizar'} aria-pressed={maximizada} onclick={() => maximizada = !maximizada}><Icono nombre="ajustar" /></button>
      {#if alCerrar}<button aria-label="Cerrar {titulo}" title="Cerrar panel" onclick={cerrarAnimado}><Icono nombre="cerrar" /></button>{/if}
    </div>
  </header>
  <div class="ventana-contenido">{@render children()}</div>
  <button class="ventana-tamano" aria-label="Cambiar tamaño de {titulo}" title="Arrastra o usa las flechas para cambiar el tamaño"
    onpointerdown={(e) => empezar(e,'tamano')} onpointermove={mover} onpointerup={terminar} onpointercancel={terminar} onkeydown={(e) => teclas(e,'tamano')}>◢</button>
</section>

<style>
  .ventana-escritorio { position:absolute; display:flex; flex-direction:column; min-width:0; min-height:0; border:1px solid var(--linea2); border-radius:13px; background:transparent; box-shadow:var(--sombra-ventana); isolation:isolate; }
  .ventana-escritorio::before { content:''; position:absolute; inset:0; z-index:-1; pointer-events:none; border-radius:inherit; background:var(--glass-reflejo,none),var(--centro); backdrop-filter:var(--glass-filter,none); -webkit-backdrop-filter:var(--glass-filter,none); }
  .en-vuelo { box-shadow:none; }
  .en-vuelo::before { backdrop-filter:none; -webkit-backdrop-filter:none; }
  .activa { border-color:var(--focus-line); }
  .minimizada { display:none; }
  .ventana-cabecera { flex-shrink:0; min-height:40px; display:flex; align-items:center; gap:6px; padding:3px 7px; border-bottom:1px solid var(--linea); background:var(--workspace-nav); border-radius:12px 12px 0 0; }
  .activa .ventana-cabecera { background:var(--panel-2); }
  .ventana-arrastre { display:flex; align-items:center; gap:8px; flex:1; min-width:0; min-height:28px; padding:0 5px; cursor:grab; touch-action:none; color:var(--txt2); font-size:var(--f-sec); font-weight:650; }
  .ventana-arrastre:active { cursor:grabbing; }
  .ventana-arrastre span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .ventana-arrastre :global(.ic) { width:14px; height:14px; color:var(--pri-t); }
  .ventana-controles { display:flex; gap:3px; }
  .ventana-controles button { display:grid; place-items:center; width:36px; height:36px; color:var(--txt2); border-radius:7px; transition:background-color var(--t-rapido),color var(--t-rapido); }
  .ventana-controles button:hover { background:var(--hover); color:var(--txt); }
  .ventana-controles :global(.ic) { width:13px; height:13px; }
  .ventana-contenido { flex:1; min-height:0; min-width:0; overflow:auto; border-radius:0 0 12px 12px; }
  .principal .ventana-contenido { display:flex; overflow:hidden; }
  .principal .ventana-contenido :global(> main) { flex:1; min-width:0; min-height:0; background:transparent; }
  .ventana-tamano { position:absolute; bottom:0; right:1px; width:36px; height:36px; display:grid; place-items:end; padding:5px; font-size:.625rem; color:var(--txt2); cursor:nwse-resize; touch-action:none; }
  .maximizada .ventana-tamano { display:none; }
  @media(max-width:720px) {
    .ventana-escritorio { inset:0!important; width:100%!important; height:100%!important; }
    .ventana-tamano, .ventana-controles button:nth-child(2) { display:none; }
    .ventana-arrastre { cursor:default; }
  }
</style>
