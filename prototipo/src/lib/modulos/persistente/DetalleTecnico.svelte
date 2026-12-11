<script lang="ts">
  import { falloTrazaLegible } from './textoHumanoModelo';
  let { texto }: { texto: string; etiqueta?: string; abierto?: boolean } = $props();
</script>

{#if texto}<p class="causa seleccionable">{falloTrazaLegible(texto)}</p>{/if}

<style>
  .causa { margin-block:6px; font-size:var(--f-sec); color:var(--txt2); overflow-wrap:anywhere; }
</style>
