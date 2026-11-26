<script lang="ts">
  import { apariencia } from './apariencia.svelte';
  import FondoAscii from './FondoAscii.svelte';
  import type { Snippet } from 'svelte';
  let { titulo, riel, arbol, derecho, estado, children, arbolVisible = true, derechoVisible = true }: { titulo: Snippet; riel: Snippet; arbol: Snippet; derecho: Snippet; estado: Snippet; children: Snippet; arbolVisible?: boolean; derechoVisible?: boolean } = $props();
</script>
<div class="ventana" class:menu-compacto={apariencia.menuCompacto} class:sin-arbol={!arbolVisible} class:sin-derecho={!derechoVisible}><FondoAscii /><header>{@render titulo()}</header><div class="cuerpo">{@render riel()}<aside>{@render arbol()}</aside>{@render children()}{#if derechoVisible}<aside class="derecho">{@render derecho()}</aside>{/if}</div>{@render estado()}</div>
<style>
  .ventana { --ancho-menu:166px; height:100dvh; position:relative; isolation:isolate; display:grid; grid-template-rows:48px minmax(0,1fr) 26px; gap:12px; padding:12px; overflow:hidden; background:radial-gradient(ellipse at 12% 5%,var(--halo-escritorio),transparent 60%),radial-gradient(ellipse at 90% 85%,var(--sombra-escritorio),transparent 55%),var(--escritorio); }
  .ventana::before { content:''; position:absolute; inset:0; z-index:-1; pointer-events:none; background:url('../assets/workspace-grain.svg') repeat; opacity:.42; }
  .menu-compacto { --ancho-menu:52px; }
  header { min-width:0; border-radius:18px; overflow:hidden; box-shadow:0 2px 10px #0002; }
  .cuerpo { display:grid; grid-template-columns:var(--ancho-menu) 224px minmax(0,1fr) 300px; gap:12px; min-height:0; }
  .cuerpo > aside { min-width:0; min-height:0; overflow:auto; border:1px solid var(--linea2); border-radius:12px; box-shadow:var(--sombra-ventana); }
  .cuerpo :global(> main) { min-width:0; min-height:0; border:1px solid var(--linea2); border-radius:12px; overflow:hidden; box-shadow:var(--sombra-ventana); }
  .derecho { background:var(--panel); }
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
    .ventana { --h-navegacion:max(56px, calc(56px * var(--escala-texto, 1))); grid-template-rows:48px minmax(0,1fr) 28px; padding:6px; gap:6px; }
    .ventana.ventana .cuerpo { grid-template-columns:minmax(0,1fr); grid-template-rows:minmax(0,1fr) var(--h-navegacion); gap:6px; position:relative; }
    .cuerpo :global(> .riel) { grid-row:2; }
    .cuerpo :global(> main) { grid-area:1/1; }
    .cuerpo > aside:first-of-type { position:absolute; z-index:30; inset:0 auto calc(var(--h-navegacion) + 6px) 0; width:min(288px,85vw); pointer-events:none; overflow:hidden; }
    .cuerpo > aside.derecho { display:none; }
  }
</style>
