<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onMount } from 'svelte';
  import TrabajoVentana from './TrabajoVentana.svelte';
  import { guardarTrabajo } from './ventanasModelo';
  import PanelesEscritorio from './PanelesEscritorio.svelte';
  import { escritorio, restaurarTrabajo, programarOrganizacion } from './escritorio.svelte';
  import FondoEscritorio from './FondoEscritorio.svelte';
  import { fondo } from './fondos.svelte';
  import MenuInicio from './MenuInicio.svelte';
  let superficie: HTMLDivElement;
  let area = $state({ ancho:0, alto:0 });
  restaurarTrabajo();
  $effect(() => programarOrganizacion());
  $effect(() => {
    guardarTrabajo(escritorio.trabajos.map(v => ({ id:v.id, minimizada:v.minimizada, proyecto:v.navegacion.nav.proyecto, tarea:v.navegacion.nav.tarea, pestana:v.navegacion.nav.pestana })));
  });
  onMount(() => {
    const medir = () => { const ancho = superficie.clientWidth, alto = superficie.clientHeight; if (ancho !== area.ancho || alto !== area.alto) area = { ancho, alto }; };
    const observer = new ResizeObserver(medir);
    medir(); observer.observe(superficie);
    // Respaldo: al agrandar la ventana nativa (botón verde) WebKit a veces no avisa al observador.
    const alCambiar = () => requestAnimationFrame(medir);
    addEventListener('resize', alCambiar);
    return () => { observer.disconnect(); removeEventListener('resize', alCambiar); };
  });
  function menuContextual(e: MouseEvent) {
    const blanco = e.target as HTMLElement;
    if (blanco.closest('.ventana') && blanco.closest('button, nav, .ventana-cabecera, .barra-escritorio') && !blanco.closest('input, textarea, [contenteditable="true"]')) e.preventDefault();
  }
</script>
<svelte:window oncontextmenu={menuContextual} />
<div class="ventana" class:fondo-solido={fondo.tipo === 'color'} style={fondo.tipo === 'color' ? `--fondo-elegido:var(--fondo-par-${fondo.color})` : ''}>
  <FondoEscritorio />
  <MenuInicio />
  <div class="cuerpo">
    <div class="espacio-ventanas" bind:this={superficie}>
      {#each escritorio.trabajos as ventana (ventana.id)}
        <TrabajoVentana {ventana} {area} />
      {/each}
      {#if escritorio.aviso}<p transition:suave|global class="aviso-ventanas" role="status">{escritorio.aviso}<button class="b" onclick={() => escritorio.aviso = ''}>Entendido</button></p>{/if}
      <PanelesEscritorio {area} />
    </div>
  </div>
</div>
<style>
  .ventana { height:100dvh; position:relative; isolation:isolate; display:grid; grid-template-rows:minmax(0,1fr); padding:0; overflow:hidden; background:radial-gradient(ellipse at 12% 5%,var(--halo-escritorio),transparent 60%),radial-gradient(ellipse at 90% 85%,var(--sombra-escritorio),transparent 55%),var(--escritorio); }
  .ventana::before { content:''; position:absolute; inset:0; z-index:-1; pointer-events:none; background:url('../assets/workspace-grain.svg') repeat; opacity:.42; }
  .ventana.fondo-solido { background:var(--fondo-elegido); }
  .ventana.fondo-solido::before { display:none; }
  .cuerpo { position:relative; display:grid; grid-template-columns:minmax(0,1fr); min-height:0; }
  .espacio-ventanas { position:relative; min-width:0; min-height:0; }
  .aviso-ventanas { position:absolute; z-index:44; bottom:12px; left:12px; right:12px; padding:12px; border:1px solid var(--linea2); border-radius:12px; background:var(--panel); }
</style>
