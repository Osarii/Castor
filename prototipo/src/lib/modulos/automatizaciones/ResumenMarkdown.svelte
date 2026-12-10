<script lang="ts">
  import { bloquesMarkdown, tramosMarkdown } from './motor/markdown';
  import { enEscritorio } from '$lib/shell/escritorio.svelte';
  import { abrirGithub } from '$lib/shell/menuEntidad';

  let { texto }: { texto: string } = $props();
  const bloques = $derived(bloquesMarkdown(texto));
</script>

{#snippet linea(texto: string)}
  {#each tramosMarkdown(texto) as tramo}
    {#if tramo.tipo === 'codigo'}<code>{tramo.texto}</code>
    {:else if tramo.tipo === 'negrita'}<strong>{tramo.texto}</strong>
    {:else if tramo.tipo === 'cursiva'}<em>{tramo.texto}</em>
    {:else if tramo.tipo === 'enlace' && tramo.url}
      <a data-externo href={tramo.url} target="_blank" rel="noopener noreferrer" onclick={e => {
        if (enEscritorio) { e.preventDefault(); void abrirGithub(e.currentTarget.href); }
      }}>{tramo.texto}</a>
    {:else}{tramo.texto}{/if}
  {/each}
{/snippet}

<div class="resumen seleccionable">
  {#each bloques as bloque}
    {#if bloque.tipo === 'titulo'}
      <svelte:element this={`h${Math.min(6, bloque.nivel + 3)}`}>{@render linea(bloque.texto)}</svelte:element>
    {:else if bloque.tipo === 'codigo'}<pre><code>{bloque.texto}</code></pre>
    {:else if bloque.tipo === 'cita'}<blockquote>{@render linea(bloque.texto)}</blockquote>
    {:else if bloque.tipo === 'linea'}<hr />
    {:else if bloque.tipo === 'lista'}
      <svelte:element this={bloque.ordenada ? 'ol' : 'ul'} start={bloque.ordenada ? bloque.inicio : undefined}>
        {#each bloque.items as item}<li>{@render linea(item)}</li>{/each}
      </svelte:element>
    {:else if bloque.tipo === 'tabla'}
      <div class="tabla">
        <table>
          <thead><tr>{#each bloque.encabezados as texto}<th scope="col">{@render linea(texto)}</th>{/each}</tr></thead>
          <tbody>{#each bloque.filas as fila}<tr>{#each fila as texto}<td>{@render linea(texto)}</td>{/each}</tr>{/each}</tbody>
        </table>
      </div>
    {:else}<p>{@render linea(bloque.texto)}</p>{/if}
  {/each}
</div>

<style>
  .resumen { user-select:text; -webkit-user-select:text; overflow-wrap:anywhere; color:var(--txt); line-height:1.5; }
  .resumen :is(p,blockquote) { white-space:pre-line; }
  .resumen :global(h4), .resumen :global(h5), .resumen :global(h6) { margin:10px 0 4px; font-size:inherit; }
  .resumen :is(p,ul,ol,pre,blockquote) { margin:6px 0; }
  .resumen :is(pre,blockquote) { border-inline-start:2px solid var(--linea2); padding:4px 8px; background:var(--panel-2); }
  pre { white-space:pre-wrap; }
  .tabla { overflow:auto; }
  table { border-collapse:collapse; text-align:start; font-variant-numeric:tabular-nums; }
  th,td { text-align:start; padding:4px 8px; border:1px solid var(--linea); }
  hr { border:0; border-top:1px solid var(--linea); }
  a { color:var(--pri-t); text-decoration:underline; cursor:pointer; }
</style>
