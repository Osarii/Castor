<script lang="ts">
  import type { Snippet } from 'svelte';

  // Dibuja el contenido en la "capa superior" del navegador: queda por encima de cualquier
  // ventana, panel o z-index, sin quedar atrapado donde se abrió.
  let { children }: { children: Snippet } = $props();

  function aLaCapaSuperior(nodo: HTMLElement) {
    (document.getElementById('app') ?? document.body).appendChild(nodo);
    nodo.showPopover?.();
    return { destroy: () => nodo.remove() };
  }
</script>

<div class="portal-origen"><div class="portal" popover="manual" use:aLaCapaSuperior>{@render children()}</div></div>

<style>
  .portal-origen { display: contents; }
  /* Anula el aspecto por defecto de popover: la capa no se ve ni captura clics por sí sola. */
  .portal {
    position: fixed; inset: 0; width: 100%; height: 100%; max-width: none; max-height: none;
    margin: 0; padding: 0; border: 0; background: transparent; color: inherit; overflow: visible;
    z-index: 1000; pointer-events: none;
  }
  .portal > :global(*) { pointer-events: auto; }
</style>
