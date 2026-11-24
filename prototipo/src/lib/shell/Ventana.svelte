<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, riel, arbol, derecho, estado, children, arbolVisible = true, derechoVisible = true }: { titulo: Snippet; riel: Snippet; arbol: Snippet; derecho: Snippet; estado: Snippet; children: Snippet; arbolVisible?: boolean; derechoVisible?: boolean } = $props();
</script>
<div class="ventana" class:sin-arbol={!arbolVisible} class:sin-derecho={!derechoVisible}><header>{@render titulo()}</header><div class="cuerpo">{@render riel()}<aside>{@render arbol()}</aside>{@render children()}{#if derechoVisible}<aside class="derecho">{@render derecho()}</aside>{/if}</div>{@render estado()}</div>
<style>
  .ventana{height:100dvh;display:grid;grid-template-rows:40px minmax(0,1fr) 24px;overflow:hidden;background:transparent}header{min-width:0}.cuerpo{display:grid;grid-template-columns:52px 240px minmax(0,1fr) 320px;min-height:0}.cuerpo>aside{min-width:0;min-height:0;overflow:auto}.derecho{border-left:1px solid var(--linea);background:var(--panel)}
  .sin-derecho .cuerpo{grid-template-columns:52px 240px minmax(0,1fr)}.sin-arbol.sin-derecho .cuerpo{grid-template-columns:52px 0 minmax(0,1fr)}
  .sin-arbol .cuerpo{grid-template-columns:52px 0 minmax(0,1fr) 320px}.sin-arbol .cuerpo>aside:nth-of-type(1){visibility:hidden;overflow:hidden;pointer-events:none}
  @media(max-width:1280px){.cuerpo{grid-template-columns:52px 230px minmax(0,1fr)}.derecho{display:none}}
  @media(max-width:720px){.ventana{grid-template-rows:42px minmax(0,1fr) 26px}.ventana.ventana .cuerpo{display:grid;grid-template-columns:52px minmax(0,1fr);position:relative}.cuerpo>aside:first-of-type{position:absolute;z-index:30;inset:0 auto 0 52px;width:min(304px,calc(100vw - 96px));pointer-events:none;overflow:hidden}.cuerpo>aside:first-of-type :global(.sb-wrap){pointer-events:auto;height:100%;position:fixed!important}.cuerpo>aside.derecho{display:none}}
</style>
