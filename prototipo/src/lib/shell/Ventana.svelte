<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, riel, arbol, derecho, estado, children, arbolVisible = true }: { titulo: Snippet; riel: Snippet; arbol: Snippet; derecho: Snippet; estado: Snippet; children: Snippet; arbolVisible?: boolean } = $props();
</script>
<div class="ventana" class:sin-arbol={!arbolVisible}><header>{@render titulo()}</header><div class="cuerpo">{@render riel()}<aside>{@render arbol()}</aside>{@render children()}<aside class="derecho">{@render derecho()}</aside></div>{@render estado()}</div>
<style>
  .ventana{height:100dvh;display:grid;grid-template-rows:42px minmax(0,1fr) 26px;overflow:hidden;border:1px solid var(--linea2);background:var(--centro)}header{min-width:0}.cuerpo{display:grid;grid-template-columns:52px 244px minmax(0,1fr) 320px;min-height:0}.cuerpo>aside{min-width:0;min-height:0;overflow:auto}.derecho{border-left:1px solid var(--linea);background:var(--panel)}
  .sin-arbol .cuerpo{grid-template-columns:52px 0 minmax(0,1fr) 320px}.sin-arbol .cuerpo>aside:nth-of-type(1){display:none}
  @media(max-width:1280px){.cuerpo{grid-template-columns:52px 230px minmax(0,1fr)}.derecho{display:none}}
  @media(max-width:720px){.ventana{grid-template-rows:42px minmax(0,1fr) 26px}.cuerpo{display:grid;grid-template-columns:1fr;position:relative}.cuerpo> :global(nav.riel){display:none}.cuerpo>aside:first-of-type{position:absolute;z-index:30;inset:0 auto 0 0;width:min(304px,calc(100vw - 44px));pointer-events:none;overflow:visible}.cuerpo>aside:first-of-type :global(.sb-wrap){pointer-events:auto;height:100%;position:fixed!important}.cuerpo>aside.derecho{display:none}}
</style>
