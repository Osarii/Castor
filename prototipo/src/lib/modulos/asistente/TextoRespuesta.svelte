<script lang="ts">
  import { partesRespuesta } from './conversarPaginaModelo';
  let { texto, unaLinea = false }: { texto: string; unaLinea?: boolean } = $props();
</script>

{#if unaLinea}
  <p class="una-linea" title={texto}>{texto.trim().replace(/\s+/g, ' ')}</p>
{:else}
  {#each partesRespuesta(texto) as parte}
    {#if parte.bloque}
      <pre><code>{parte.texto}</code></pre>
    {:else if parte.texto.trim()}
      <p>{#each parte.partes as tramo, i}{#if i % 2}<code>{tramo}</code>{:else}{tramo}{/if}{/each}</p>
    {/if}
  {/each}
{/if}

<style>
  p{margin:0;line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere}
  .una-linea{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  pre{max-width:100%;overflow:auto;margin-block:6px;padding:10px;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--campo)}
  code{font-family:var(--mono, monospace);font-size:.94em}
  p code{padding:1px 4px;border-radius:4px;background:var(--campo)}
</style>
