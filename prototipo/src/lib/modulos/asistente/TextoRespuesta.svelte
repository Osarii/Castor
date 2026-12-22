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
  {:else if bloque.tipo === 'titulo'}
    <svelte:element this={bloque.nivel === 1 ? 'h2' : bloque.nivel === 2 ? 'h3' : 'h4'} class="titulo-respuesta" data-nivel={bloque.nivel}>
      {@render mostrar(bloque.tramos)}
    </svelte:element>
  {:else if bloque.tipo === 'parrafo'}<p>{@render mostrar(bloque.tramos)}</p>
  {:else}
    <svelte:element this={bloque.tipo === 'ordenada' ? 'ol' : 'ul'} start={bloque.tipo === 'ordenada' ? bloque.inicio : undefined}>
      {#each bloque.elementos as item}<li>{@render mostrar(item)}</li>{/each}
    </svelte:element>
  {/if}
{/each}

<style>
  .titulo-respuesta{margin:16px 0 6px;color:var(--hoy-titulo);font-family:var(--titulo);letter-spacing:-.02em;line-height:1.2;overflow-wrap:anywhere}
  .titulo-respuesta:first-child{margin-top:0}
  .titulo-respuesta[data-nivel='1']{font-size:1.35em;font-weight:700}
  .titulo-respuesta[data-nivel='2']{font-size:1.18em;font-weight:700}
  .titulo-respuesta[data-nivel='3']{font-size:1.04em;font-weight:650}
  p,li{line-height:1.62;white-space:pre-wrap;overflow-wrap:anywhere;color:var(--txt)}
  p,pre,ol,ul{margin:0 0 10px}
  :is(p,pre,ol,ul):last-child{margin-block-end:0}
  ol,ul{padding-inline-start:22px;display:grid;gap:4px}
  pre{max-width:100%;overflow:auto;margin-block:12px;padding:14px 16px;border:0;border-radius:12px;background:var(--hoy-fila);color:var(--txt)}
  code{font-family:var(--mono, monospace);font-size:.88em;line-height:1.55}
  :is(p,li,h2,h3,h4) code{padding:2px 6px;border-radius:6px;background:var(--hoy-fila);color:var(--hoy-titulo)}
  strong{color:var(--hoy-titulo);font-weight:650}
  a{color:var(--hoy-titulo);text-decoration:underline;text-underline-offset:3px}
</style>
