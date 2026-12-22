<script lang="ts">
  import type { Snippet } from 'svelte';
  let { frase, accion }: { frase: string; accion: Snippet } = $props();
</script>
<div class="vacio-pagina"><p>{frase}</p><div>{@render accion()}</div></div>
<style>
  .vacio-pagina { display:grid; justify-items:start; gap:16px; padding-block:12px; }
  p { margin:0; color:var(--txt2); font-size:17px; overflow-wrap:anywhere; }
</style>
