<script lang="ts">
  import { onMount } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { nav } from '$lib/estado';
  import TrabajoVentana from './TrabajoVentana.svelte';
  import { guardarTrabajo } from './ventanasModelo';
  import PanelesEscritorio from './PanelesEscritorio.svelte';
  import { escritorio, mostrarPrincipal, restaurarTrabajo, programarOrganizacion } from './escritorio.svelte';
  import FondoEscritorio from './FondoEscritorio.svelte';
  import { fondo } from './fondos.svelte';
  import SelectorFondo from './SelectorFondo.svelte';
  import type { Snippet } from 'svelte';
  let { titulo, escritorioBarra, riel, arbol, mascota, arbolVisible = true }: { titulo: Snippet; escritorioBarra: Snippet; riel: Snippet; arbol: Snippet; mascota: Snippet; arbolVisible?: boolean } = $props();
  const movil = new MediaQuery('(max-width: 720px)');
  const mostrarArbol = $derived(movil.current ? nav.menuMovil : arbolVisible);
  let superficie: HTMLDivElement;
  let superior: HTMLElement;
  let inferior: HTMLElement;
  let area = $state({ ancho:0, alto:0 });
  let elegirFondo = $state(false);
  restaurarTrabajo();
  $effect(() => programarOrganizacion());
  $effect(() => {
    guardarTrabajo(escritorio.trabajos.map(v => ({ id:v.id, minimizada:v.minimizada, proyecto:v.navegacion.nav.proyecto, tarea:v.navegacion.nav.tarea, pestana:v.navegacion.nav.pestana })));
  });
  $effect(() => {
    const abierta = nav.arbolVisible;
    try { localStorage.setItem('quimera:proyectos-visible', abierta ? '1' : '0'); } catch { /* Preferencia de sesión. */ }
  });
  onMount(() => {
    const medir = () => { const ancho = superficie.clientWidth, alto = superficie.clientHeight; if (ancho !== area.ancho || alto !== area.alto) area = { ancho, alto }; };
    const medirBarras = () => {
      const arriba = superior.getBoundingClientRect().bottom + 12, abajo = window.innerHeight - inferior.getBoundingClientRect().top + 12;
      document.documentElement.style.setProperty('--borde-barra-superior', `${arriba}px`);
      document.documentElement.style.setProperty('--borde-barra-inferior', `${abajo}px`);
    };
    medir(); medirBarras();
    const observer = new ResizeObserver(() => { medir(); medirBarras(); });
    observer.observe(superficie); observer.observe(superior); observer.observe(inferior);
    return () => { observer.disconnect(); document.documentElement.style.removeProperty('--borde-barra-superior'); document.documentElement.style.removeProperty('--borde-barra-inferior'); };
  });
  function menuContextual(e: MouseEvent) {
    const blanco = e.target as HTMLElement;
    if (blanco.closest('.ventana') && blanco.closest('button, nav, .ventana-cabecera, .barra-escritorio') && !blanco.closest('input, textarea, [contenteditable="true"]')) e.preventDefault();
  }
</script>
<svelte:window oncontextmenu={menuContextual} />
<div class="ventana" class:menu-compacto={true} class:sin-arbol={!mostrarArbol} class:fondo-solido={fondo.tipo === 'color'} style={fondo.tipo === 'color' ? `--fondo-elegido:var(--fondo-par-${fondo.color})` : ''}>
  <FondoEscritorio />
  <header class="barra-superior" bind:this={superior}><div class="titulo-contenido">{@render titulo()}</div></header>
  <div class="cuerpo">
    {@render riel()}
    <aside inert={!mostrarArbol}>{@render arbol()}</aside>
    <div class="espacio-ventanas" bind:this={superficie}>
      {#if escritorio.trabajos.every(v => v.minimizada) && escritorio.paneles.every(p => p.minimizada)}
        <div class="escritorio-vacio">
          <h1>Escritorio de Quimera</h1>
          <p>Abre un panel o recupera tus ventanas desde la barra inferior.</p>
          <button class="b" onclick={mostrarPrincipal}>Volver al área de trabajo</button>
          <button class="b" onclick={() => elegirFondo = !elegirFondo} aria-expanded={elegirFondo}>Cambiar fondo</button>
          {#if elegirFondo}<div class="selector-en-escritorio"><SelectorFondo /></div>{/if}
        </div>
      {/if}
      {#each escritorio.trabajos as ventana, indice (ventana.id)}
        <TrabajoVentana {ventana} {area} {indice} />
      {/each}
      {#if escritorio.aviso}<p class="aviso-ventanas" role="status">{escritorio.aviso}<button class="b" onclick={() => escritorio.aviso = ''}>Entendido</button></p>{/if}
      <PanelesEscritorio {area} />
    </div>
  </div>
  <footer class="barra-inferior" bind:this={inferior}>{@render escritorioBarra()}{@render mascota()}</footer>
</div>
<style>
  .ventana { --ancho-menu:64px; height:100dvh; position:relative; isolation:isolate; display:grid; grid-template-rows:auto minmax(0,1fr) auto; gap:12px; padding:12px; overflow:hidden; background:radial-gradient(ellipse at 12% 5%,var(--halo-escritorio),transparent 60%),radial-gradient(ellipse at 90% 85%,var(--sombra-escritorio),transparent 55%),var(--escritorio); }
  .ventana::before { content:''; position:absolute; inset:0; z-index:-1; pointer-events:none; background:url('../assets/workspace-grain.svg') repeat; opacity:.42; }
  .ventana.fondo-solido { background:var(--fondo-elegido); }
  .ventana.fondo-solido::before { display:none; }
  .menu-compacto { --ancho-menu:64px; }
  .titulo-contenido { flex:1; min-width:0; }
  .barra-superior { position:relative; display:flex; align-items:center; gap:8px; min-width:0; z-index:46; container:barra-titulo / inline-size; padding-left:env(titlebar-area-x, 0px); }
  .barra-inferior { min-width:0; z-index:45; container:barra-ventanas / inline-size; display:flex; justify-content:center; }
  .cuerpo { position:relative; display:grid; grid-template-columns:var(--ancho-menu) minmax(0,1fr); gap:16px; min-height:0; }
  .cuerpo > aside { position:absolute; z-index:44; inset:0 auto 0 calc(var(--ancho-menu) + 12px); width:min(22rem,calc(100% - var(--ancho-menu) - 12px)); min-height:0; overflow:auto; border:1px solid var(--linea2); border-radius:var(--r-lg); box-shadow:var(--sombra-ventana); }
  .espacio-ventanas { position:relative; min-width:0; min-height:0; }
  .escritorio-vacio { position:absolute; inset:0; display:flex; flex-direction:column; align-items:center; justify-content:center; gap:12px; width:min(100%,480px); height:fit-content; margin:auto; padding:32px 24px; border:1px solid var(--linea2); border-radius:var(--r-lg); background:var(--panel); box-shadow:var(--sombra-tarjeta); color:var(--txt); text-align:center; }
  .escritorio-vacio h1 { margin:0; font-size:1.5rem; }
  .escritorio-vacio p { margin:0; max-width:360px; font-size:.8125rem; }
  .selector-en-escritorio { width:min(560px,85vw); max-height:55vh; overflow:auto; text-align:left; }
  .aviso-ventanas { position:absolute; z-index:44; bottom:12px; left:12px; right:12px; padding:12px; border:1px solid var(--linea2); border-radius:12px; background:var(--panel); }
  .sin-arbol .cuerpo { grid-template-columns:var(--ancho-menu) minmax(0,1fr); }
  .sin-arbol .cuerpo > aside:nth-of-type(1) { display:none; }
  .barra-inferior { position:relative; align-items:center; gap:12px; flex-wrap:wrap; }
  .barra-inferior :global(> .entrada-asistente) { position:absolute; left:50%; transform:translateX(-50%); z-index:46; }
  @container barra-ventanas (max-width:76rem) {
    .barra-inferior :global(> .entrada-asistente) { position:relative; left:auto; transform:none; order:-1; }
  }
  @media(max-width:720px) {
    .ventana { --h-navegacion:max(56px, calc(56px * var(--escala-texto, 1))); padding:6px; gap:6px; }
    .barra-superior { padding-left:0; }
    .ventana.ventana .cuerpo { grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr) var(--h-navegacion); gap:6px; position:relative; }
    .cuerpo :global(> .riel) { grid-row:2; }
    .espacio-ventanas { grid-area:1/1; }
    .cuerpo > aside:first-of-type { z-index:44; inset:0 auto calc(var(--h-navegacion) + 6px) 0; width:min(22rem,100%); overflow:hidden; }
  }
</style>
