<script lang="ts">
  import type { Snippet } from 'svelte';
  let { titulo, descripcion, control }: { titulo: string; descripcion?: string; control: Snippet<[string, string | undefined]> } = $props();
  const id = $props.id();
</script>

<div class="fila-ajuste">
  <div>
    <label for={id}>{titulo}</label>
    {#if descripcion}<p id={`${id}-ayuda`}>{descripcion}</p>{/if}
  </div>
  {@render control(id, descripcion ? `${id}-ayuda` : undefined)}
</div>

<style>
  .fila-ajuste { display:flex; flex-wrap:wrap; gap:7px 16px; align-items:center; justify-content:space-between; padding:9px 10px; }
  .fila-ajuste > div { flex:1 1 180px; }
  label { font-weight:650; }
  p { margin:3px 0 0; font-size:var(--f-sec); color:var(--txt2); line-height:1.45; }
</style>
