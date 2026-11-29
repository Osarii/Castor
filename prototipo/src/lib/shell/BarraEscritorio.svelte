<script lang="ts">
  import { tick } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { nav, tareasUI, tareasVisibles, abrirPestanaTarea, irTarea } from '$lib/estado';
  import { aplicaciones, escritorio, abrirPanel, minimizarVentana, mostrarPrincipal, type Aplicacion, mostrarVentana, abrirVentanaVacia } from './escritorio.svelte';
  import UsoIa from './UsoIa.svelte';
  import { siguienteQueNecesita } from '$lib/estado/tareasModelo';
  import { olvidarVentanas, MAX_TRABAJO } from './ventanasModelo';
  let abierto = $state(false);
  const trabajando = $derived(tareasVisibles().filter(t => t.estado === 'trabajando').length);
  const necesitan = $derived(tareasVisibles().filter(t => t.estado === 'necesita').length);
  function irANecesita() {
    const tarea = siguienteQueNecesita(tareasVisibles(), nav.tarea);
    if (tarea) { abrirPestanaTarea(tarea.id); irTarea(tarea.proyecto.id, tarea.id, 'fases'); }
  }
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
  function abrirDesdeBarra(id: Aplicacion) { abrirPanel(id); }
</script>

<svelte:window onpointerdown={(e) => { if (abierto && !lanzador?.contains(e.target as Node)) abierto = false; }} />
<nav class="barra-escritorio" aria-label="Ventanas del escritorio">
  <div class="grupo-lanzador">
  <button class="nueva-ventana" aria-label="Nueva ventana" aria-disabled={escritorio.trabajos.length >= MAX_TRABAJO} title={escritorio.trabajos.length >= MAX_TRABAJO ? 'Máximo de 4 ventanas de trabajo. Cierra una para abrir otra.' : 'Nueva ventana (⌘⌥N / Ctrl+Alt+N)'} onclick={() => { abrirVentanaVacia(); void tick().then(() => document.querySelector<HTMLElement>('.ventana-escritorio.activa .ventana-arrastre')?.focus()); }}><Icono nombre="mas" /><span>Nueva ventana{escritorio.trabajos.length >= MAX_TRABAJO ? ' · Máximo 4' : ''}</span></button>
  <div class="lanzador" bind:this={lanzador}>
    <button class="anadir-panel" bind:this={boton} aria-label="Añadir panel" title="Añadir panel" aria-haspopup="menu" aria-expanded={abierto} onclick={alternar}><Icono nombre="mas" /><span>Añadir panel</span></button>
    {#if abierto}
      <!-- svelte-ignore a11y_interactive_supports_focus -->
      <div class="menu-paneles" role="menu" aria-label="Paneles disponibles" onkeydown={teclado}>
        {#each aplicaciones as app (app.id)}<button role="menuitem" onclick={() => abrir(app.id)}><Icono nombre={app.icono} />{app.nombre}</button>{/each}
      </div>
    {/if}
  </div>
  <div class="ventanas-abiertas">
    {#each escritorio.trabajos as ventana (ventana.id)}
      {@const titulo = tareasVisibles().find(t => t.id === ventana.navegacion.nav.tarea)?.titulo ?? 'Área de trabajo'}
      <button data-ventana={ventana.id} title={titulo} class="abierta" class:seleccionada={escritorio.activa === ventana.id && !ventana.minimizada} aria-label="Mostrar {titulo}" aria-pressed={escritorio.activa === ventana.id && !ventana.minimizada} onclick={() => mostrarVentana(ventana.id)}><Icono nombre="maletin" /><span>{titulo}</span></button>
    {/each}
    {#each escritorio.paneles as panel (panel.id)}
      {@const app = aplicaciones.find(a => a.id === panel.id)!}
      <button data-ventana={panel.id} title={app.nombre} class="abierta" class:seleccionada={escritorio.activa === panel.id && !panel.minimizada} aria-label="Mostrar {app.nombre}" aria-pressed={!panel.minimizada} onclick={() => abrirDesdeBarra(panel.id)}><Icono nombre={app.icono} /><span>{app.nombre}</span></button>
    {/each}
  </div>
  <button class="ordenar" aria-label="Organizar ventanas" title="Repartir ventanas en mosaico" onclick={() => { olvidarVentanas(); escritorio.organizar++; }}><Icono nombre="panel" /></button>
  <button aria-label="Mostrar escritorio" title="Minimizar todas las ventanas" onclick={mostrarEscritorio}><Icono nombre="monitor" /></button>
  </div>
  <div class="grupo-atencion">
  <button class="necesitan" data-recorrido="necesitan" disabled={!necesitan} aria-label={tareasUI.cargado ? `${necesitan} tareas te necesitan. Ir a la siguiente` : 'Tareas todavía sin cargar'} onclick={irANecesita}><Icono nombre="campana" /><span>{!tareasUI.cargado ? 'Cargando tareas…' : necesitan ? `${necesitan} te necesitan` : tareasUI.error ? 'Sin actualizar' : 'Todo al día'}</span></button>
  <UsoIa />
  <span title={`${trabajando} agentes trabajando`} class="trabajando" data-recorrido="trabajando" role="status" aria-label={`${trabajando} agentes trabajando`}><Icono nombre="girando" /><span>{trabajando} trabajando</span></span>
  </div>
</nav>

<style>
  .barra-escritorio { position:relative; z-index:45; display:flex; align-items:center; justify-content:space-between; gap:18rem; width:100%; min-width:0; }
  .grupo-lanzador,.grupo-atencion { display:flex; align-items:center; gap:4px; min-width:0; padding:6px; border:1px solid var(--linea); border-radius:var(--r-capsula); background:var(--barra-cristal); box-shadow:var(--sombra-tarjeta); }
  .grupo-lanzador{max-width:calc(100% - 32rem)}.grupo-atencion{flex:none;flex-wrap:wrap;justify-content:center;max-width:20rem}
  .necesitan{color:var(--atn)}.necesitan:disabled{color:var(--txt2);cursor:default}
  button { position:relative; display:flex; align-items:center; justify-content:center; gap:6px; min-height:36px; min-width:36px; padding:3px 9px; border:1px solid transparent; border-radius:9px; font-size:var(--f-sec); color:var(--txt2); white-space:nowrap; transition:background-color var(--t-rapido),color var(--t-rapido); }
  button:hover { background:var(--hover); color:var(--txt); border-color:var(--linea2); }
  .seleccionada { background:var(--sidebar-activo); color:var(--sidebar-activo-texto); border-color:var(--linea2); font-weight:650; }
  .abierta::after { content:''; position:absolute; left:calc(50% - 2px); bottom:1px; width:4px; height:4px; border-radius:50%; background:var(--focus-line); }
  button :global(.ic) { width:14px; height:14px; flex:none; pointer-events:none; }
  .anadir-panel { border-color:var(--linea2); background:var(--panel); }
  .nueva-ventana { flex:none; border-color:var(--focus-line); background:var(--sidebar-activo); color:var(--sidebar-activo-texto); }
  .nueva-ventana[aria-disabled="true"] { color:var(--txt2); background:var(--panel); border-color:var(--linea2); }
  .lanzador { flex:none; }
  .ventanas-abiertas { display:flex; flex:1; gap:4px; min-width:0; overflow-x:auto; padding:3px 2px 10px; scrollbar-width:thin; }
  .ventanas-abiertas button { flex:1 0 36px; min-width:36px; max-width:15rem; }
  .ventanas-abiertas button span { min-width:0; overflow:hidden; text-overflow:ellipsis; }
  .ventanas-abiertas button :global(.ic) { flex:none; }
  .menu-paneles { position:absolute; bottom:calc(100% + 9px); left:0; min-width:200px; max-width:calc(100vw - 40px); max-height:calc(100dvh - var(--borde-barra-superior,72px) - var(--borde-barra-inferior,72px)); overflow:auto; padding:6px; background:var(--panel); border:1px solid var(--linea2); border-radius:11px; box-shadow:var(--sombra-menu); transform-origin:bottom left; animation:aparecer-menu .16s var(--e-out) both; }
  @keyframes aparecer-menu { from { transform:translateY(6px) scale(.97); opacity:0; } to { transform:none; opacity:1; } }
  .menu-paneles button { width:100%; justify-content:flex-start; min-height:36px; }
  .trabajando { display:flex; align-items:center; gap:5px; flex:none; padding:0 5px; font:0.6875rem var(--mono); color:var(--txt2); white-space:nowrap; }
  .trabajando :global(.ic) { width:14px; height:14px; }
  @container barra-ventanas (max-width:120rem) { .ventanas-abiertas button span { display:none; } }
  @container barra-ventanas (max-width:120rem) { .nueva-ventana span, .anadir-panel span, .trabajando span { display:none; } button { padding-inline:7px; flex-shrink:0; } }
  @container barra-ventanas (max-width:76rem){.barra-escritorio{gap:10px;flex-wrap:wrap;justify-content:center}.grupo-lanzador{max-width:100%;flex:1}.grupo-atencion{max-width:100%}.trabajando{font-family:var(--sans)}}
  @media(max-width:480px){.grupo-lanzador{flex-wrap:wrap}.ventanas-abiertas{order:1;flex-basis:100%}.grupo-atencion{flex:1}.menu-paneles{max-width:calc(100vw - 24px)}}
</style>
