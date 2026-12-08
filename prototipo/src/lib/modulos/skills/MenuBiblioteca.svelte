<script lang="ts">
  import type { Snippet } from 'svelte';
  import { menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';

  let { nombre, children }: { nombre: string; children: Snippet } = $props();
</script>

<details class="popover-vista" use:plegable={{ popover: true, efecto: menu }}>
  <summary class="control-vista icono-vista" aria-label={`Acciones de ${nombre}`} title="Más acciones">…</summary>
  <div class="contenido-popover-vista acciones">{@render children()}</div>
</details>

<style>
  .acciones { display:grid; gap:4px; min-width:12rem; padding:6px; }
  .acciones :global(button) { justify-content:start; text-align:start; }
</style>
