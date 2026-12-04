<script lang="ts">
  import { flushSync, onMount, setContext, untrack, type Snippet } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import IconoEstado from './IconoEstado.svelte';
  import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
  import type { NombreIcono } from '$lib/iconos';
  import { escritorio, enfocarVentana, enfocarVentanaActiva, minimizarVentana, mostrarVentana, ventanasVisibles, terminarSalida } from './escritorio.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { limitarVentana, guardarVentana, repartirVentana, cabeMosaico, type Rectangulo, type Limites } from './ventanasModelo';
  import { despuesDePintar, esperarSalida } from './movimiento';
  let { id, titulo, icono = 'panel', area, trabajo = false, minimizada = false, alCerrar, children, estado, agente }: {
    id: string; titulo: string; icono?: NombreIcono; area: Limites; trabajo?: boolean;
    minimizada?: boolean; alCerrar?: () => void; children: Snippet;
    estado?: EstadoTarjeta; agente?: string;
  } = $props();
  const sinMovimiento = $derived(id === 'navegador' || id.startsWith('terminal'));
  let estrecha = $state(false);
  let mosaicoCompacto = $state(false);
  const compacta = $derived(estrecha || area.ancho < 640 || mosaicoCompacto);
  setContext('quimera:ventana-visible', () => !minimizada && (!compacta || escritorio.activa === id));
  let rect = $state<Rectangulo>({ x:0, y:0, ancho:0, alto:0 });
  let maximizada = $state(false);
  let montada = $state(false);
  let contenidoListo = $state(false);
  let cancelarContenido = () => {};
  let cancelarCierre = () => {};
  let elemento: HTMLElement;
  let contorno: HTMLDivElement;
  let oculta = $state(false);
  let salida = $state(false);
  let interactuando = $state<'' | 'mover' | 'tamano'>('');
  let cuadroGesto = 0;
  let cerrando = $state(false);
  let cierreFinalizado = false;
  let ultimaOrganizacion = -1;
  let ajusteManual: number | null = null;
  let temporizadorGuardado: ReturnType<typeof setTimeout> | null = null;
  function guardarVentanaPendiente() {
    if (temporizadorGuardado !== null) {
      clearTimeout(temporizadorGuardado);
      temporizadorGuardado = null;
      guardarVentana(id, rect);
    }
  }
  function programarGuardadoVentana() {
    if (temporizadorGuardado !== null) clearTimeout(temporizadorGuardado);
    temporizadorGuardado = setTimeout(() => {
      temporizadorGuardado = null;
      guardarVentana(id, rect);
    }, 250);
  }
  onMount(() => {
    const media = matchMedia('(max-width:720px)');
    const medir = () => estrecha = media.matches; medir(); media.addEventListener('change', medir);
    oculta = minimizada; montada = true;
    if (minimizada) terminarSalida(id);
    return () => { guardarVentanaPendiente(); montada = false; terminarSalida(id); cancelarContenido(); cancelarCierre(); media.removeEventListener('change', medir); cancelAnimationFrame(cuadroGesto); };
  });
  function salidaInmediata() {
    if (movimientoReducido() || sinMovimiento || !elemento) return true;
    if (elemento.classList.contains('inactiva-estrecha')) return true;
    const estiloActual = getComputedStyle(elemento);
    return estiloActual.display === 'none' || estiloActual.opacity === '0';
  }
  $effect(() => {
    const ahora = minimizada;
    if (montada && !contenidoListo) { cancelarContenido(); if (!ahora) cancelarContenido = despuesDePintar(() => contenidoListo = true); }
    if (!montada) return;
    salida = ahora;
    if (!ahora) { oculta = false; return; }
    if (salidaInmediata()) { untrack(finalizarSalida); return; }
    return esperarSalida(elemento, () => untrack(finalizarSalida));
  });
  function finalizarSalida() {
    if (cerrando) { if (cierreFinalizado) return; cierreFinalizado = true; alCerrar?.(); devolverFoco(); }
    else if (minimizada) { oculta = true; terminarSalida(id); }
  }
  function cerrarAnimado() {
    if (!alCerrar || cerrando) return;
    cerrando = true;
    cancelarCierre();
    if (salidaInmediata()) finalizarSalida();
    else cancelarCierre = esperarSalida(elemento, finalizarSalida);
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
  // El Launchpad ocupa la esquina inferior izquierda del escritorio.
  const reservaLaunchpad = $derived(compacta || maximizada ? 68 :
    rect.x < 68 ? Math.max(0, 68 - (area.alto - rect.y - rect.alto)) : 0);
  let gesto: { pointer: number; x:number; y:number; rect:Rectangulo; modo:'mover' | 'tamano'; final:Rectangulo; activo:boolean } | null = null;
  function empezar(e: PointerEvent, modo: 'mover' | 'tamano') {
    if (e.button !== 0 || maximizada || compacta) return;
    enfocarVentana(id);
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    if (minimizada) { mostrarVentana(id); }
    cerrando = false;
    gesto = { pointer:e.pointerId, x:e.clientX, y:e.clientY, rect:{...rect}, modo, final:{...rect}, activo:false };
    interactuando = modo;
    contorno.style.width = `${rect.ancho}px`; contorno.style.height = `${rect.alto}px`;
    e.preventDefault();
  }
  function mover(e: PointerEvent) {
    if (!gesto || gesto.pointer !== e.pointerId) return;
    const dx = e.clientX - gesto.x, dy = e.clientY - gesto.y, r = gesto.rect;
    // Umbral de arrastre: el temblor de un clic no cuenta como mover la ventana.
    if (!gesto.activo && Math.hypot(dx, dy) < 4) return;
    gesto.activo = true;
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
    // Un clic sin movimiento en la barra no es un ajuste manual: la ventana sigue el reparto.
    const sinCambio = gesto && (!gesto.activo || (['x', 'y', 'ancho', 'alto'] as const).every((k) => gesto!.final[k] === gesto!.rect[k]));
    if (gesto && sinCambio) elemento.style.transform = '';
    else if (gesto) {
      const r = gesto.final;
      if (gesto.modo === 'mover') {
        const umbral = 18;
        flushSync(() => rect = { ...r, x: r.x < umbral ? 0 : area.ancho-r.x-r.ancho < umbral ? area.ancho-r.ancho : r.x,
          y: r.y < umbral ? 0 : area.alto-r.y-r.alto < umbral ? area.alto-r.alto : r.y });
        elemento.style.transform = '';
      } else rect = r;
      if (temporizadorGuardado !== null) {
        clearTimeout(temporizadorGuardado);
        temporizadorGuardado = null;
      }
      guardarVentana(id, rect);
      ajusteManual = escritorio.distribucion.revision;
    }
    gesto = null;
    interactuando = '';
  }
  function teclas(e: KeyboardEvent, modo: 'mover' | 'tamano') {
    if (!e.key.startsWith('Arrow') || maximizada || compacta) return;
    e.preventDefault(); e.stopPropagation(); enfocarVentana(id);
    if (minimizada) { mostrarVentana(id); }
    cerrando = false;
    const paso = e.shiftKey ? 40 : 12;
    const dx = e.key === 'ArrowLeft' ? -paso : e.key === 'ArrowRight' ? paso : 0;
    const dy = e.key === 'ArrowUp' ? -paso : e.key === 'ArrowDown' ? paso : 0;
    rect = limitarVentana(modo === 'mover' ? {...rect,x:rect.x+dx,y:rect.y+dy} : {...rect,ancho:rect.ancho+dx,alto:rect.alto+dy},area);
    programarGuardadoVentana();
    ajusteManual = escritorio.distribucion.revision;
  }
  function devolverFoco() {
    enfocarVentanaActiva('.barra-escritorio button');
  }
  // Barra unificada (como Finder): la vista dibuja su barra de herramientas como barra de título.
  let unificada = $state(0);
  const interactivo = 'button, a, input, select, textarea, summary, label, [role="button"], [contenteditable]';
  function arrastre(nodo: HTMLElement) {
    const abajo = (e: PointerEvent) => { if (!(e.target as HTMLElement).closest(interactivo)) empezar(e, 'mover'); };
    const doble = (e: MouseEvent) => { if (!compacta && !(e.target as HTMLElement).closest(interactivo)) maximizada = !maximizada; };
    nodo.addEventListener('pointerdown', abajo); nodo.addEventListener('pointermove', mover);
    nodo.addEventListener('pointerup', terminar); nodo.addEventListener('pointercancel', terminar); nodo.addEventListener('dblclick', doble);
    return { destroy() {
      nodo.removeEventListener('pointerdown', abajo); nodo.removeEventListener('pointermove', mover);
      nodo.removeEventListener('pointerup', terminar); nodo.removeEventListener('pointercancel', terminar); nodo.removeEventListener('dblclick', doble);
    } };
  }
  setContext('quimera:marco-ventana', {
    get trabajo() { return trabajo; },
    arrastre,
    controles: () => controlesVentana,
    unificar: () => { if (!trabajo) return () => {}; unificada++; return () => { unificada--; }; },
  });
</script>

{#snippet controlesVentana()}
  <div class="ventana-controles en-barra">
    <button aria-label="Minimizar {titulo}" title="Minimizar" onclick={() => { minimizarVentana(id); devolverFoco(); }}><Icono nombre="menos" /></button>
    <button aria-label={maximizada ? `Restaurar tamaño de ${titulo}` : `Maximizar ${titulo}`} title={maximizada ? 'Restaurar tamaño' : 'Maximizar'} aria-pressed={maximizada} onclick={() => maximizada = !maximizada}><Icono nombre="ajustar" /></button>
    {#if alCerrar}<button aria-label="Cerrar {titulo}" title="Cerrar ventana" onclick={cerrarAnimado}><Icono nombre="cerrar" /></button>{/if}
  </div>
{/snippet}

<section bind:this={elemento} class="ventana-escritorio" class:trabajo class:sin-movimiento={sinMovimiento} class:salida={salida || cerrando} class:compacta class:inactiva-estrecha={compacta && escritorio.activa !== id && !minimizada} class:activa={escritorio.activa === id} class:minimizada={oculta} class:maximizada class:unificada={unificada > 0} class:en-gesto={interactuando !== ''} class:moviendo={interactuando === 'mover'}
  aria-label="Ventana {titulo}" inert={cerrando || minimizada || (compacta && escritorio.activa !== id)} style="{estilo};--reserva-launchpad:{reservaLaunchpad}px;z-index:{10 + escritorio.orden.indexOf(id)}" onfocusin={() => enfocarVentana(id)} ontransitionend={(e) => { if (e.target === elemento && e.propertyName === 'opacity') finalizarSalida(); }} ontransitioncancel={(e) => { if (e.target === elemento && e.propertyName === 'opacity') finalizarSalida(); }} onpointerdowncapture={() => { if (cerrando) cerrando = false; if (minimizada) { mostrarVentana(id); } else enfocarVentana(id); }}>
  <div class="cristal" aria-hidden="true"></div>
  <div bind:this={contorno} class="contorno" aria-hidden="true"></div>
  <header class="ventana-cabecera" hidden={unificada > 0}>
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
  .ventana-escritorio { position:absolute; display:flex; flex-direction:column; min-width:0; min-height:0; border-radius:var(--r-dialogo); background:transparent; isolation:isolate; transform-origin:center center; transition:transform var(--t-medio) var(--e-out),opacity var(--t-medio) var(--e-out); }
  .cristal { position:absolute; inset:0; z-index:-1; pointer-events:none; border:1px solid var(--marco-linea); border-radius:inherit; background:var(--centro); box-shadow:var(--sombra-ventana); }
  .salida { opacity:0; transform:translateY(4px) scale(.98); pointer-events:none; }
  .en-gesto,.sin-movimiento { transition:none; }
  .sin-movimiento.salida { transform:none; }
  @starting-style { .ventana-escritorio:not(.sin-movimiento) { opacity:0; transform:translateY(4px) scale(.98); } }
  .abriendo { padding:16px; color:var(--txt2); font-size:var(--f-sec); }
  .contorno { display:none; position:absolute; left:0; top:0; z-index:2; box-sizing:border-box; pointer-events:none; border:1px solid var(--marco-activo); border-radius:var(--r-dialogo); }
  .en-gesto:not(.moviendo) .contorno { display:block; }
  .activa .cristal { border-color:var(--marco-activo); }
  .compacta { inset:0!important; width:100%!important; height:100%!important; }
  .compacta .ventana-tamano { display:none; }
  .inactiva-estrecha { display:none; }
  .minimizada { display:none; }
  .ventana-cabecera { flex-shrink:0; min-height:var(--h-cabecera); display:flex;flex-wrap:wrap; align-items:center; gap:6px; padding:2px 7px; border-bottom:1px solid var(--marco-linea); background:transparent; border-radius:var(--r-dialogo) var(--r-dialogo) 0 0; }
  .activa .ventana-arrastre { color:var(--txt); }
  .ventana-arrastre { display:flex; align-items:center; gap:8px; flex:1; min-width:5rem; min-height:2rem; padding:0 5px; cursor:grab; touch-action:none; color:var(--txt2); font-size:var(--f-sec); font-weight:650; }
  .ventana-arrastre:active { cursor:grabbing; }
  .ventana-arrastre span { overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  .ventana-arrastre :global(.ic) { width:14px; height:14px; color:var(--pri-t); }
  .estado-ventana{display:flex;align-items:center;gap:6px;flex:none;font-size:var(--f-sec);color:var(--txt2)}.estado-ventana.trabajando{color:var(--ok)}.estado-ventana.necesita{color:var(--atn)}.estado-ventana.hecha{color:var(--ok)}.estado-ventana.error{color:var(--rojo)}
  .estado-ventana :global(svg.estado.trabajando){animation:none}
  .cuenta-agente{display:flex;align-items:center;gap:8px;min-height:2rem;padding:4px 16px;background:var(--panel);border-bottom:1px solid var(--linea);font-size:var(--f-sec);color:var(--txt2)}.cuenta-agente span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.cuenta-agente :global(.ic){flex:none;width:14px;height:14px}
  @media(max-width:540px){.estado-ventana>span{display:none}}
  .ventana-controles { display:flex; gap:3px; }
  .ventana-controles.en-barra { flex:none; gap:0; margin-inline-start:4px; }
  .ventana-controles.en-barra button { width:28px; height:28px; }
  .unificada > .cristal { background:transparent; }
  .unificada .ventana-contenido { border-radius:inherit; }
  .ventana-cabecera[hidden] { display:none; }
  .ventana-controles button { display:grid; place-items:center; width:36px; height:36px; color:var(--txt2); border-radius:var(--r-boton); transition:transform var(--t-rapido) var(--e-out),opacity var(--t-rapido) var(--e-out); }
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
