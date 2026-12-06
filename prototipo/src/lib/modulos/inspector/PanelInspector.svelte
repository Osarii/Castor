<script lang="ts">
  import { proyectos, cargarProyectos, chats, nav } from '$lib/estado';
  import { onMount } from 'svelte';
  import Inspector from './Inspector.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import CargaEscritorio from '$lib/ui/CargaEscritorio.svelte';

  let elegido = $state('');
  const proyecto = $derived(proyectos.lista.find(p => p.id === (elegido || nav.proyecto)) ?? proyectos.lista[0]);
  const repo = $derived(proyecto?.repo || (proyecto && chats.contextos[proyecto.id]?.repo) || '');
  onMount(() => { if (!proyectos.cargado && !proyectos.cargando) void cargarProyectos(); });
</script>

{#snippet selector()}
  {#if proyectos.lista.length}
    <select aria-label="Proyecto que inspeccionar" value={proyecto?.id} onchange={(e) => elegido = e.currentTarget.value}>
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
    <EstadoVacio icono="codigo" titulo="No hay proyectos para inspeccionar" detalle="Abre o crea un proyecto desde Proyectos y selecciona un archivo en el Inspector." />
  {/if}
{/snippet}

{#key proyecto?.id}
  <Inspector {repo} integrada={false} controles={selector} estado={!proyecto || proyectos.error ? estado : undefined} />
{/key}

<style>
  select { max-width:min(35cqw,18rem); min-width:0; min-height:32px; padding-inline:8px; border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); color:var(--txt); font:inherit; }
</style>
