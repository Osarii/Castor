<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import TextoRespuesta from '../TextoRespuesta.svelte';
  import LlamadaHerramienta from './LlamadaHerramienta.svelte';
  import { segmentarPartes, type ParteMensaje } from './partesModelo';

  let {
    partes,
    mostrarAprobacion = false,
    aplicando = false,
    alAplicar,
    alDescartar,
  }: {
    partes: readonly ParteMensaje[];
    mostrarAprobacion?: boolean;
    aplicando?: boolean;
    alAplicar?: () => void;
    alDescartar?: () => void;
  } = $props();

  const segmentos = $derived(segmentarPartes(partes));

  function manejarTeclaGrupo(evento: KeyboardEvent) {
    if (!mostrarAprobacion || aplicando || evento.defaultPrevented || evento.isComposing) return;
    if (evento.key === 'Escape') {
      evento.preventDefault();
      evento.stopPropagation();
      alDescartar?.();
      return;
    }
    if (evento.key === 'Enter' && !evento.shiftKey && !evento.altKey && !evento.ctrlKey && !evento.metaKey) {
      const objetivo = evento.target as HTMLElement | null;
      if (objetivo?.closest('button, summary, a, input, textarea')) return;
      evento.preventDefault();
      alAplicar?.();
    }
  }
</script>

<div class="partes-mensaje">
  {#each segmentos as segmento (segmento.tipo + '-' + segmento.indice)}
    {#if segmento.tipo === 'herramientas'}
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
      <div
        class="grupo-herramientas"
        class:pendiente={mostrarAprobacion}
        role="group"
        aria-label="Acciones propuestas"
        tabindex={mostrarAprobacion ? 0 : undefined}
        onkeydown={manejarTeclaGrupo}
      >
        <div class="lista-herramientas">
          {#each segmento.partes as herramienta (herramienta.id)}
            <LlamadaHerramienta {herramienta} />
          {/each}
        </div>
        {#if mostrarAprobacion}
          <div class="pie-aprobacion">
            <button
              class="control-vista primaria-vista"
              type="button"
              use:relleno
              disabled={aplicando}
              onclick={() => alAplicar?.()}
            >Aplicar propuesta</button>
            <button
              class="control-vista"
              type="button"
              disabled={aplicando}
              onclick={() => alDescartar?.()}
            >Descartar</button>
          </div>
        {/if}
      </div>
    {:else if segmento.tipo === 'parte' && segmento.parte.tipo === 'texto'}
      <div class="parte-texto">
        <TextoRespuesta texto={segmento.parte.texto} />
      </div>
    {/if}
  {/each}
</div>

<style>
  .partes-mensaje {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .grupo-herramientas {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
    margin-inline: -8px;
  }

  .grupo-herramientas.pendiente {
    margin-inline: 0;
    padding: 6px;
    border: 1px solid var(--linea);
    border-radius: var(--r-md);
    background: var(--panel);
  }

  .lista-herramientas {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .pie-aprobacion {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin-top: 6px;
    padding-top: 8px;
    border-top: 1px solid var(--linea);
  }

  .parte-texto {
    min-width: 0;
  }
</style>
