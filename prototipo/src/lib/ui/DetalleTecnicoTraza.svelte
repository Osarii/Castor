<script lang="ts">
  import { plegable } from './transicion';
  let { comando, salida, crudo }: { comando?: string; salida?: string; crudo?: string } = $props();
  let abierto = $state(false);
  const bloques = $derived([
    { etiqueta: 'Comando', contenido: comando },
    { etiqueta: 'Salida', contenido: salida },
    { etiqueta: 'Registro original', contenido: crudo },
  ]);
</script>

{#if comando || salida || crudo}
  <details use:plegable bind:open={abierto}>
    <summary>Ver detalle técnico</summary>
    {#if abierto}
      {#each bloques as { etiqueta, contenido } (etiqueta)}
        {#if contenido}
          <div>{etiqueta}</div>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex (El bloque tiene desplazamiento propio.) -->
          <pre tabindex="0" aria-label={etiqueta}>{contenido}</pre>
        {/if}
      {/each}
    {/if}
  </details>
{/if}

<style>
  details { min-width: 0; color: var(--txt2); font-size: var(--f-sec); }
  summary { cursor: default; }
  details div { margin-top: 6px; }
  pre { max-height: 11rem; overflow: auto; margin: 4px 0 0; padding: 8px; border-radius: var(--r-sm); background: var(--campo); white-space: pre-wrap; overflow-wrap: anywhere; font: var(--f-sec) var(--mono); }
  :is(summary, pre):focus-visible { outline: 2px solid var(--focus-line); outline-offset: -2px; }
</style>
