<script lang="ts">
  import { enEscritorio, informar } from '$lib/shell/escritorio.svelte';
  import { bloquesRespuesta } from './conversarPaginaModelo';
  let { texto }: { texto: string } = $props();
  const bloques = $derived(bloquesRespuesta(texto));

  async function abrir(evento: MouseEvent, url: string) {
    if (!enEscritorio) return;
    evento.preventDefault();
    try { await (await import('@tauri-apps/plugin-opener')).openUrl(url); }
    catch (error) { informar(error); }
  }
</script>

{#snippet mostrar(tramos: Extract<(typeof bloques)[number], { tipo: 'parrafo' }>['tramos'])}
  {#each tramos as tramo}
    {#if tramo.tipo === 'codigo'}<code>{tramo.texto}</code>
    {:else if tramo.tipo === 'negrita'}<strong>{tramo.texto}</strong>
    {:else if tramo.tipo === 'enlace'}<a data-externo href={tramo.url} target="_blank" rel="noopener noreferrer" onclick={e => abrir(e, tramo.url)}>{tramo.texto}</a>
    {:else}{tramo.texto}{/if}
  {/each}
{/snippet}

{#each bloques as bloque}
  {#if bloque.tipo === 'codigo'}<pre><code>{bloque.texto}</code></pre>
  {:else if bloque.tipo === 'parrafo'}<p>{@render mostrar(bloque.tramos)}</p>
  {:else}
    <svelte:element this={bloque.tipo === 'ordenada' ? 'ol' : 'ul'} start={bloque.tipo === 'ordenada' ? bloque.inicio : undefined}>
      {#each bloque.elementos as item}<li>{@render mostrar(item)}</li>{/each}
    </svelte:element>
  {/if}
{/each}

<style>
  p,li{line-height:1.5;white-space:pre-wrap;overflow-wrap:anywhere}
  p,pre,ol,ul{margin:0 0 6px}
  :is(p,pre,ol,ul):last-child{margin-block-end:0}
  ol,ul{padding-inline-start:24px}
  pre{max-width:100%;overflow:auto;margin-block:6px;padding:10px;border:1px solid var(--linea);border-radius:var(--r-control);background:var(--campo)}
  code{font-family:var(--mono, monospace);font-size:.94em}
  :is(p,li) code{padding:1px 4px;border-radius:4px;background:var(--campo)}
  a{color:var(--pri-t);text-decoration:underline}
</style>
