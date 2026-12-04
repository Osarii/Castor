<script lang="ts">
  import type { Snippet } from 'svelte';

  let { etiqueta, children, acciones }: { etiqueta: string; children?: Snippet; acciones?: Snippet } = $props();
</script>

<div class="barra-panel" role="group" aria-label={etiqueta}>
  {#if children}<div class="controles">{@render children()}</div>{/if}
  {#if acciones}<div class="acciones">{@render acciones()}</div>{/if}
</div>

<style>
  .barra-panel, .controles, .acciones {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--s2);
    min-width: 0;
  }
  .controles { flex: 1 1 auto; }
  .acciones { margin-inline-start: auto; }
  .acciones:empty { display: none; }
</style>
