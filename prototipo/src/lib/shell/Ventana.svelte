<script lang="ts">
  import { onMount, untrack } from 'svelte';
  import { nav } from '$lib/estado';
  import VentanaEscritorio from './VentanaEscritorio.svelte';
  import PanelesEscritorio from './PanelesEscritorio.svelte';
  import { escritorio, mostrarPrincipal, panelFases, alternarPanelFases } from './escritorio.svelte';
  import { apariencia } from './apariencia.svelte';
  import FondoEscritorio from './FondoEscritorio.svelte';
  import { fondo } from './fondos.svelte';
  import SelectorFondo from './SelectorFondo.svelte';
  import type { Snippet } from 'svelte';
  let { titulo, escritorioBarra, riel, arbol, derecho, children, arbolVisible = true, derechoVisible = true }: { titulo: Snippet; escritorioBarra: Snippet; riel: Snippet; arbol: Snippet; derecho: Snippet; children: Snippet; arbolVisible?: boolean; derechoVisible?: boolean } = $props();
  let superficie: HTMLDivElement;
  let area = $state({ ancho:0, alto:0 });
  let elegirFondo = $state(false);
  $effect(() => {
    void nav.seccion; void nav.proyecto; void nav.tarea; void nav.pestana; void nav.entrada;
    untrack(mostrarPrincipal);
  });
  onMount(() => {
    const medir = () => { area = { ancho:superficie.clientWidth, alto:superficie.clientHeight }; };
    medir(); const observer = new ResizeObserver(medir); observer.observe(superficie);
    return () => observer.disconnect();
  });
  function menuContextual(e: MouseEvent) {
    const blanco = e.target as HTMLElement;
    if (blanco.closest('.ventana') && blanco.closest('button, nav, .ventana-cabecera, .barra-escritorio') && !blanco.closest('input, textarea, [contenteditable="true"]')) e.preventDefault();
  }
</script>
<svelte:window oncontextmenu={menuContextual} />
<div class="ventana" class:menu-compacto={apariencia.menuCompacto} class:sin-arbol={!arbolVisible} class:sin-derecho={!derechoVisible || panelFases.oculto} class:fondo-solido={fondo.tipo === 'color'} style={fondo.tipo === 'color' ? `--fondo-elegido:var(--fondo-par-${fondo.color})` : ''}>
  <FondoEscritorio />
  <div class="barra-superior">{@render escritorioBarra()}</div>
  <div class="cuerpo">
    {@render riel()}
    <aside>{@render arbol()}</aside>
    <div class="espacio-ventanas" bind:this={superficie}>
      {#if escritorio.principalMinimizada && escritorio.paneles.every(p => p.minimizada)}
        <div class="escritorio-vacio">
          <h1>Escritorio de Quimera</h1>
          <p>Abre un panel o recupera tus ventanas desde la barra superior.</p>
          <button class="b" onclick={mostrarPrincipal}>Volver al área de trabajo</button>
          <button class="b" onclick={() => elegirFondo = !elegirFondo} aria-expanded={elegirFondo}>Cambiar fondo</button>
          {#if elegirFondo}<div class="selector-en-escritorio"><SelectorFondo /></div>{/if}
        </div>
      {/if}
      <VentanaEscritorio id="principal" titulo="Área de trabajo" icono="maletin" {area} principal minimizada={escritorio.principalMinimizada}>
        {@render children()}
      </VentanaEscritorio>
      <PanelesEscritorio {area} />
    </div>
    {#if derechoVisible && !panelFases.oculto}<aside class="derecho"><button type="button" class="ocultar-fases" aria-label="Ocultar el panel de fases" title="Ocultar el panel de fases" onclick={() => alternarPanelFases(true)}>×</button>{@render derecho()}</aside>{/if}
  </div>
  <footer class="barra-inferior">{@render titulo()}</footer>
</div>
<style>
  .ventana { --ancho-menu:166px; height:100dvh; position:relative; isolation:isolate; display:grid; grid-template-rows:48px minmax(0,1fr) 48px; gap:12px; padding:12px; overflow:hidden; background:radial-gradient(ellipse at 12% 5%,var(--halo-escritorio),transparent 60%),radial-gradient(ellipse at 90% 85%,var(--sombra-escritorio),transparent 55%),var(--escritorio); }
  .ventana::before { content:''; position:absolute; inset:0; z-index:-1; pointer-events:none; background:url('../assets/workspace-grain.svg') repeat; opacity:.42; }
  .ventana.fondo-solido { background:var(--fondo-elegido); }
  .ventana.fondo-solido::before { display:none; }
  .menu-compacto { --ancho-menu:52px; }
  .barra-superior { min-width:0; display:flex; align-items:center; justify-content:center; padding-left:env(titlebar-area-x, 0px); }
  .barra-inferior { min-width:0; border-radius:18px; box-shadow:0 2px 10px #0002; }
  .cuerpo { display:grid; grid-template-columns:var(--ancho-menu) 224px minmax(0,1fr) 300px; gap:12px; min-height:0; }
  .cuerpo > aside { min-width:0; min-height:0; overflow:auto; border:1px solid var(--linea2); border-radius:12px; box-shadow:var(--sombra-ventana); }
  .espacio-ventanas { position:relative; min-width:0; min-height:0; }
  .escritorio-vacio { position:absolute; inset:0; display:flex; flex-direction:column; align-items:center; justify-content:center; gap:12px; width:min(100%,480px); height:fit-content; margin:auto; padding:32px 24px; border:1px solid var(--linea2); border-radius:var(--r-lg); background:var(--panel); box-shadow:var(--sombra-tarjeta); color:var(--txt); text-align:center; }
  .escritorio-vacio h1 { margin:0; font-size:1.5rem; }
  .escritorio-vacio p { margin:0; max-width:360px; font-size:.8125rem; }
  .selector-en-escritorio { width:min(560px,85vw); max-height:55vh; overflow:auto; text-align:left; }
  .derecho { position:relative; background:var(--panel); }
  .ocultar-fases { position:absolute; top:6px; right:6px; z-index:2; width:28px; height:28px; display:grid; place-items:center; border-radius:7px; color:var(--txt2); font-size:1rem; line-height:1; }
  .ocultar-fases:hover { background:var(--hover); color:var(--txt); }
  .sin-derecho .cuerpo { grid-template-columns:var(--ancho-menu) 224px minmax(0,1fr); }
  .sin-arbol .cuerpo { grid-template-columns:var(--ancho-menu) minmax(0,1fr) 300px; }
  .sin-arbol.sin-derecho .cuerpo { grid-template-columns:var(--ancho-menu) minmax(0,1fr); }
  .sin-arbol .cuerpo > aside:nth-of-type(1) { display:none; }
  @media(max-width:1280px) {
    .cuerpo, .sin-derecho .cuerpo { grid-template-columns:var(--ancho-menu) 206px minmax(0,1fr); }
    .sin-arbol .cuerpo, .sin-arbol.sin-derecho .cuerpo { grid-template-columns:var(--ancho-menu) minmax(0,1fr); }
    .derecho { display:none; }
  }
  @media(max-width:720px) {
    .ventana { --h-navegacion:max(56px, calc(56px * var(--escala-texto, 1))); grid-template-rows:48px minmax(0,1fr) 48px; padding:6px; gap:6px; }
    .barra-superior { padding-left:0; }
    .ventana.ventana .cuerpo { grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr) var(--h-navegacion); gap:6px; position:relative; }
    .cuerpo :global(> .riel) { grid-row:2; }
    .espacio-ventanas { grid-area:1/1; }
    .cuerpo > aside:first-of-type { position:absolute; z-index:30; inset:0 auto calc(var(--h-navegacion) + 6px) 0; width:min(288px,85vw); pointer-events:none; overflow:hidden; }
    .cuerpo > aside.derecho { display:none; }
  }
</style>
