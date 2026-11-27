<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { nav, tareasVisibles } from '$lib/estado';
  import { aplicaciones, escritorio, abrirPanel, minimizarVentana, mostrarPrincipal, type Aplicacion, mostrarVentana, abrirVentanaVacia } from './escritorio.svelte';
  import { olvidarVentanas, MAX_TRABAJO } from './ventanasModelo';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { caida } from './movimiento';
  let abierto = $state(false);
  const trabajando = $derived(tareasVisibles().filter(t => t.estado === 'trabajando').length);
  let barra: HTMLElement;
  let lanzador: HTMLDivElement;
  let boton: HTMLButtonElement;
  async function alternar() {
    abierto = !abierto;
    if (abierto) { await tick(); lanzador?.querySelector<HTMLButtonElement>('[role="menuitem"]')?.focus(); }
  }
  function abrir(id: Aplicacion) {
    abierto = false;
    const actual = !nav.proyecto && (nav.seccion === id || (nav.seccion === 'entradas' && nav.entrada === id));
    if (actual) mostrarPrincipal(); else abrirPanel(id);
    void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus());
  }
  function teclado(e: KeyboardEvent) {
    const bs = [...lanzador.querySelectorAll<HTMLButtonElement>('[role="menuitem"]')];
    const i = bs.indexOf(document.activeElement as HTMLButtonElement);
    if (e.key === 'Escape') { e.preventDefault(); abierto = false; boton.focus(); }
    if (e.key === 'Tab') abierto = false;
    if (e.key === 'Home' || e.key === 'End') { e.preventDefault(); (e.key === 'Home' ? bs[0] : bs.at(-1))?.focus(); }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); bs[(i + (e.key === 'ArrowDown' ? 1 : bs.length - 1)) % bs.length]?.focus(); }
  }
  function mostrarEscritorio() {
    minimizarVentana('principal');
    for (const p of [...escritorio.trabajos, ...escritorio.paneles]) minimizarVentana(p.id);
  }
  function botones() {
    return barra.querySelectorAll<HTMLButtonElement>(':scope > button, .lanzador > button, .ventanas-abiertas > button');
  }
  let centros: { boton: HTMLButtonElement; x: number }[] = [];
  let punteroX = 0;
  let cuadroLupa = 0;
  function medirLupa() {
    centros = [...botones()].map(boton => {
      const rect = boton.getBoundingClientRect();
      return { boton, x:rect.left + rect.width / 2 };
    });
  }
  function lupa(e: PointerEvent) {
    if (e.pointerType !== 'mouse' || movimientoReducido() || !matchMedia('(hover: hover) and (pointer: fine)').matches) { quitarLupa(); return; }
    if (!centros.length) medirLupa();
    punteroX = e.clientX;
    if (!cuadroLupa) cuadroLupa = requestAnimationFrame(() => {
      cuadroLupa = 0;
      for (const { boton, x } of centros) boton.style.setProperty('--escala-icono', String(1 + .35 * caida(punteroX - x)));
    });
  }
  function quitarLupa() {
    cancelAnimationFrame(cuadroLupa); cuadroLupa = 0;
    for (const { boton } of centros) boton.style.removeProperty('--escala-icono');
    centros = [];
  }
  $effect(() => {
    void escritorio.paneles.length; void escritorio.trabajos.length;
    if (centros.length) {
      for (const { boton } of centros) boton.style.removeProperty('--escala-icono');
      medirLupa();
    }
  });
  function abrirDesdeBarra(id: Aplicacion) { abrirPanel(id); }
  onMount(() => quitarLupa);
</script>

<svelte:window onpointerdown={(e) => { if (abierto && !lanzador?.contains(e.target as Node)) abierto = false; }} onresize={() => { if (centros.length) medirLupa(); }} />
<nav class="barra-escritorio" bind:this={barra} aria-label="Ventanas del escritorio" onpointerenter={lupa} onpointermove={lupa} onpointerleave={quitarLupa}>
  <button class="nueva-ventana" aria-disabled={escritorio.trabajos.length >= MAX_TRABAJO} title={escritorio.trabajos.length >= MAX_TRABAJO ? 'Máximo de 4 ventanas de trabajo. Cierra una para abrir otra.' : 'Nueva ventana (⌘⌥N / Ctrl+Alt+N)'} onclick={() => { abrirVentanaVacia(); void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus()); }}><Icono nombre="mas" /><span>Nueva ventana{escritorio.trabajos.length >= MAX_TRABAJO ? ' · Máximo 4' : ''}</span></button>
  <div class="lanzador" bind:this={lanzador}>
    <button class="anadir-panel" bind:this={boton} aria-label="Añadir panel" aria-haspopup="menu" aria-expanded={abierto} onclick={alternar}><Icono nombre="mas" /><span>Añadir panel</span></button>
    {#if abierto}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="menu-paneles" role="menu" aria-label="Paneles disponibles" onkeydown={teclado}>
        {#each aplicaciones as app (app.id)}<button role="menuitem" onclick={() => abrir(app.id)}><Icono nombre={app.icono} />{app.nombre}</button>{/each}
      </div>
    {/if}
  </div>
  <div class="ventanas-abiertas" onscroll={() => { if (centros.length) medirLupa(); }}>
    {#each escritorio.trabajos as ventana (ventana.id)}
      {@const titulo = tareasVisibles().find(t => t.id === ventana.navegacion.nav.tarea)?.titulo ?? 'Área de trabajo'}
      <button data-ventana={ventana.id} title={titulo} class:seleccionada={escritorio.activa === ventana.id && !ventana.minimizada} aria-label="Mostrar {titulo}" aria-pressed={escritorio.activa === ventana.id && !ventana.minimizada} onclick={() => mostrarVentana(ventana.id)}><Icono nombre="maletin" /><span>{titulo}</span></button>
    {/each}
    {#each escritorio.paneles as panel (panel.id)}
      {@const app = aplicaciones.find(a => a.id === panel.id)!}
      <button data-ventana={panel.id} title={app.nombre} class="abierta" class:seleccionada={escritorio.activa === panel.id && !panel.minimizada} aria-label="Mostrar {app.nombre}" aria-pressed={!panel.minimizada} onclick={() => abrirDesdeBarra(panel.id)}><Icono nombre={app.icono} /><span>{app.nombre}</span></button>
    {/each}
  </div>
  <span class="trabajando" data-recorrido="trabajando" role="status" aria-label={`${trabajando} agentes trabajando`}><Icono nombre="girando" /><span>{trabajando} trabajando</span></span>
  <button class="ordenar" aria-label="Organizar ventanas" title="Repartir ventanas en mosaico" onclick={() => { olvidarVentanas(); escritorio.organizar++; }}><Icono nombre="panel" /></button>
  <button aria-label="Mostrar escritorio" title="Minimizar todas las ventanas" onclick={mostrarEscritorio}><Icono nombre="monitor" /></button>
</nav>

<style>
  .barra-escritorio { position:relative; z-index:45; display:flex; align-items:center; gap:6px; padding:5px 7px; width:fit-content; max-width:100%; border:1px solid var(--linea2); border-radius:16px; background:var(--riel); backdrop-filter:var(--glass-filter,none); box-shadow:var(--sombra-ventana); }
  button { position:relative; display:flex; align-items:center; justify-content:center; gap:6px; min-height:36px; min-width:36px; padding:3px 9px; border:1px solid transparent; border-radius:9px; font-size:var(--f-sec); color:var(--txt2); white-space:nowrap; transition:background-color var(--t-rapido),color var(--t-rapido); }
  button:hover { background:var(--hover); color:var(--txt); border-color:var(--linea2); }
  .seleccionada { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); border-color:var(--linea2); font-weight:650; }
  .abierta::after { content:''; position:absolute; left:calc(50% - 2px); top:1px; width:4px; height:4px; border-radius:50%; background:var(--focus-line); }
  button :global(.ic) { width:14px; height:14px; transform-origin:center top; transform:scale(var(--escala-icono,1)); pointer-events:none; }
  .anadir-panel { border-color:var(--linea2); background:var(--panel); }
  .nueva-ventana { flex:none; border-color:var(--focus-line); background:var(--sidebar-activo); color:var(--sidebar-activo-texto); }
  .nueva-ventana[aria-disabled="true"] { color:var(--txt2); background:var(--panel); border-color:var(--linea2); }
  .lanzador { flex:none; }
  .ventanas-abiertas { display:flex; gap:4px; overflow:auto; min-width:0; }
  .ventanas-abiertas button { flex:0 1 auto; max-width:15rem; }
  .ventanas-abiertas button span { min-width:0; overflow:hidden; text-overflow:ellipsis; }
  .ventanas-abiertas button :global(.ic) { flex:none; }
  .menu-paneles { position:absolute; top:calc(100% + 9px); left:0; min-width:200px; max-height:calc(100dvh - 80px); overflow:auto; padding:6px; background:var(--panel); border:1px solid var(--linea2); border-radius:11px; box-shadow:var(--sombra-menu); transform-origin:top left; animation:aparecer-menu .16s var(--e-out) both; }
  @keyframes aparecer-menu { from { transform:translateY(-6px) scale(.97); opacity:0; } to { transform:none; opacity:1; } }
  .menu-paneles button { width:100%; justify-content:flex-start; min-height:36px; }
  .trabajando { display:flex; align-items:center; gap:5px; flex:none; padding:0 5px; font:0.6875rem var(--mono); color:var(--txt2); white-space:nowrap; }
  .trabajando :global(.ic) { width:14px; height:14px; }
  @media(max-width:720px) { .barra-escritorio { width:100%; } .anadir-panel span, .ventanas-abiertas span, .ordenar { display:none; } button { padding-inline:7px; } .trabajando { margin-left:auto; } }
  @media(max-width:390px) { .trabajando span { display:none; } }
</style>
