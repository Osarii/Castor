<script lang="ts">
  let { texto, unaLinea = false }: { texto: string; unaLinea?: boolean } = $props();
  const contenido = $derived(unaLinea ? texto.trim().replace(/\s+/g, ' ') : texto);
</script>

<p class:una-linea={unaLinea} title={unaLinea ? texto : undefined}>{contenido}</p>

<style>
  p{margin:0;line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere}
  .una-linea{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
</style>
