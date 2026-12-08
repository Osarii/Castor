<script lang="ts">
  import { proyectos, cargarProyectos, chats, nav, irSeccion } from '$lib/estado';
  import { onMount, tick } from 'svelte';
  import { proyectosConCarpeta } from '$lib/modulos/terminal/terminalVistaModelo';
  import Inspector from './Inspector.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
    <select class="control-vista" aria-label="Proyecto que inspeccionar" bind:this={selectorProyecto} value={proyecto?.id}
      onchange={e => elegirProyecto(e.currentTarget.value)}>
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  {/if}
{/snippet}

{#snippet estado()}
  {#if proyectos.error}
    <EstadoVacio tipo="error" titulo="No se pudieron actualizar los proyectos" detalle={proyectos.error.mensaje}>
      <button class="control-vista" onclick={cargarProyectos}>Reintentar</button>
    </EstadoVacio>
  {:else if proyectos.cargando && !proyecto}
    <CargaEscritorio mensaje="Cargando proyectos…" />
  {:else if !proyecto}
    <EstadoVacio icono="codigo" titulo="No hay proyectos para inspeccionar">
      <button class="control-vista" onclick={() => irSeccion('lista-proyectos')}>Ver proyectos</button>
    </EstadoVacio>
  {/if}
{/snippet}

{#key proyecto?.id}
  <Inspector {repo} integrada={false} proyecto={proyecto?.nombre} totalProyectos={proyectos.cargado || proyectos.lista.length ? proyectos.lista.length : undefined}
    {conCarpeta} controles={selector} estado={!proyecto || proyectos.error ? estado : undefined} />
{/key}

<style>
  select { max-width:min(35cqw,18rem); }
</style>
