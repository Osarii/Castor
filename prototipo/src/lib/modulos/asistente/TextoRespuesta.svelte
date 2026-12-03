<script lang="ts">
  let { texto, unaLinea = false, animar = true }: { texto: string; unaLinea?: boolean; animar?: boolean } = $props();
  const partes = $derived((unaLinea ? texto.trim().replace(/\s+/g, ' ') : texto).split(/(\s+)/));
  const paso = $derived(Math.min(45, 300 / Math.max(1, partes.length / 2 - 1)));
</script>

<p class:una-linea={unaLinea} class:animar title={unaLinea ? texto : undefined}>
  {#each partes as parte, i}
    {#if i % 2}{parte}{:else}<span style:--demora={`${i / 2 * paso}ms`}>{parte}</span>{/if}
  {/each}
</p>

<style>
  p{margin:0;line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere}
  .una-linea{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
  .animar span{animation:palabra 280ms var(--e-out) var(--demora) both}
  @keyframes palabra{from{opacity:0;filter:blur(4px);transform:translateY(4px)}}
  .animar span{display:inline-block;max-width:100%}
  @media(prefers-reduced-motion:reduce){.animar span{animation:none}}
  :global([data-estimulacion='reducida']) .animar span{animation:none}
</style>
