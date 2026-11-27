<script lang="ts">
  import type { Snippet } from 'svelte';

  // Dibuja el contenido en la raíz de la app: así los diálogos no quedan atrapados
  // dentro de un panel o una ventana flotante que los tape o recorte.
  let { children }: { children: Snippet } = $props();

  function aLaRaiz(nodo: HTMLElement) {
    (document.getElementById('app') ?? document.body).appendChild(nodo);
    return { destroy: () => nodo.remove() };
  }
</script>

<div class="portal-origen"><div class="portal" use:aLaRaiz>{@render children()}</div></div>

<style>
  .portal-origen, .portal { display: contents; }
</style>
