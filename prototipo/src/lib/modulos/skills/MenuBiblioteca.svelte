<script lang="ts">
  import type { Snippet } from 'svelte';
  import { menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';

  let { nombre, children }: { nombre: string; children: Snippet } = $props();
</script>

<details class="popover-biblioteca" use:plegable={{ popover: true, efecto: menu }}>
  <summary class="boton-menu" aria-label={`Acciones de ${nombre}`} title="Más acciones">…</summary>
  <div class="contenido-menu">{@render children()}</div>
</details>

<style>
  .popover-biblioteca { position: relative; flex: none; }
  .boton-menu { display: inline-grid; place-items: center; min-width: 34px; min-height: 34px; padding: 0 8px; border-radius: 17px; background: transparent; color: var(--txt2); font: 600 16px/1 var(--sans); list-style: none; cursor: default; }
  .boton-menu::-webkit-details-marker { display: none; }
  .boton-menu:hover, .popover-biblioteca[open] > .boton-menu { background: var(--hoy-suave); color: var(--txt); }
  .boton-menu:focus-visible { outline: 2px solid var(--hoy-titulo); outline-offset: 2px; }
  .contenido-menu { position: absolute; inset-inline-end: 0; inset-block-start: calc(100% + 4px); z-index: 30; display: grid; gap: 2px; min-width: 14rem; padding: 6px; border-radius: 12px; background: var(--hoy-fila); box-shadow: 0 10px 28px color-mix(in srgb, var(--bg) 40%, transparent); }
  .contenido-menu :global(button) { display: inline-flex; align-items: center; gap: 8px; width: 100%; min-height: 34px; padding: 6px 10px; border: 0; border-radius: 8px; background: transparent; color: var(--txt); font: 500 13px var(--sans); text-align: start; justify-content: flex-start; }
  .contenido-menu :global(button:hover:not(:disabled)) { background: var(--hoy-suave-hover); }
  .contenido-menu :global(button:disabled) { opacity: 0.55; }
  .contenido-menu :global(button.peligro) { color: var(--hoy-rojo-texto); }
  .contenido-menu :global(button:focus-visible) { outline: 2px solid var(--hoy-titulo); outline-offset: -2px; }
</style>
