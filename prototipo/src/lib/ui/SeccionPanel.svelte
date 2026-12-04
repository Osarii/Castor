<script lang="ts">
  import type { Snippet } from 'svelte';

  let { titulo, detalle, children }: { titulo: string; detalle?: string; children: Snippet } = $props();
  const id = $props.id();
</script>

<section aria-labelledby={id}>
  <header>
    <h3 {id}>{titulo}</h3>
    {#if detalle}<span>{detalle}</span>{/if}
  </header>
  <div class="contenido">{@render children()}</div>
</section>

<style>
  section, .contenido { display: grid; gap: var(--s2); min-width: 0; }
  header { display: flex; align-items: baseline; flex-wrap: wrap; gap: var(--s2); min-width: 0; }
  h3 { font-size: var(--f-vista); line-height: 1.3; margin: 0; color: var(--txt); overflow-wrap: anywhere; }
  span { font-size: var(--f-sec); color: var(--txt2); font-variant-numeric: tabular-nums; }
</style>
