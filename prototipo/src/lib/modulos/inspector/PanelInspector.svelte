<script lang="ts">
  import { proyectos, cargarProyectos, chats, nav, irSeccion } from '$lib/estado';
  import { onMount, tick } from 'svelte';
  import { proyectosConCarpeta } from '$lib/modulos/terminal/terminalVistaModelo';
  import Inspector from './Inspector.svelte';
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  import VacioPagina from '$lib/ui/pagina/VacioPagina.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';

  let elegido = $state('');
  let selectorProyecto = $state<HTMLSelectElement>();
  const proyecto = $derived(proyectos.lista.find(p => p.id === (elegido || nav.proyecto)) ?? proyectos.lista[0]);
  const conCarpeta = $derived(proyectosConCarpeta(proyectos.lista, chats.contextos).length);
  const repo = $derived(proyecto?.repo || (proyecto && chats.contextos[proyecto.id]?.repo) || '');
  onMount(() => { if (!proyectos.cargado && !proyectos.cargando) void cargarProyectos(); });

  async function elegirProyecto(id: string) {
    elegido = id;
    await tick();
    selectorProyecto?.focus();
  }
</script>

{#snippet selector()}
  {#if proyectos.lista.length}
    <select class="selector-proyecto" aria-label="Proyecto que inspeccionar" bind:this={selectorProyecto} value={proyecto?.id}
      onchange={e => elegirProyecto(e.currentTarget.value)}>
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  {/if}
{/snippet}

{#snippet estado()}
  {#if proyectos.error}
    <div role="alert">
      <VacioPagina frase={`No se pudieron actualizar los proyectos · ${proyectos.error.mensaje}`}>
        {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={cargarProyectos}>Reintentar</BotonPagina>{/snippet}
      </VacioPagina>
    </div>
  {:else if proyectos.cargando && !proyecto}
    <CargaEscritorio mensaje="Cargando proyectos…" />
  {:else if !proyecto}
    <VacioPagina frase="No hay proyectos para inspeccionar">
      {#snippet accion()}<BotonPagina tamano="fila" variante="suave" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</BotonPagina>{/snippet}
    </VacioPagina>
  {/if}
{/snippet}

{#key proyecto?.id}
  <Inspector {repo} integrada={false} totalProyectos={proyectos.cargado || proyectos.lista.length ? proyectos.lista.length : undefined}
    {conCarpeta} controles={selector} estado={!proyecto || proyectos.error ? estado : undefined} />
{/key}

<style>
  .selector-proyecto {
    box-sizing: border-box;
    max-width: min(35cqw, 18rem);
    min-height: 34px;
    padding: 6px 30px 6px 12px;
    border: 0;
    border-radius: 17px;
    background: var(--hoy-suave);
    color: var(--txt);
    font: 14px var(--sans);
  }
</style>
