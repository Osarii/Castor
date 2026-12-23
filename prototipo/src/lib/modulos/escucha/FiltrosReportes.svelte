<script lang="ts">
  import BotonPagina from '$lib/ui/pagina/BotonPagina.svelte';
  let { consulta = $bindable(), filtroEstado = $bindable(), filtroTipo = $bindable(), filtroPrioridad = $bindable(), total, limpiarFiltros }: {
    consulta: string; filtroEstado: string; filtroTipo: string; filtroPrioridad: string; total: number; limpiarFiltros: () => void;
  } = $props();
</script>

<div class="barra-filtros">
  <div class="buscador-reportes">
    <input
      type="search"
      placeholder="Buscar reportes"
      bind:value={consulta}
      aria-label="Buscar en reportes de Escucha por título, descripción, pasos o contacto"
    />
    {#if consulta}
      <button type="button" class="limpiar-busqueda" aria-label="Borrar búsqueda" onclick={() => (consulta = '')}>✕</button>
    {/if}
  </div>

  <div class="filtros-grupo">
    <label class="filtro-item">
      <span class="solo-lectores">Estado</span>
      <select aria-label="Filtrar por estado" bind:value={filtroEstado}>
        <option value="todos">Estado: Todos ({total})</option>
        <option value="nuevo">Nuevo</option>
        <option value="en_revision">En revisión</option>
        <option value="planificado">Planificado</option>
        <option value="resuelto">Resuelto</option>
        <option value="cerrado">Cerrado</option>
      </select>
    </label>

    <label class="filtro-item">
      <span class="solo-lectores">Tipo</span>
      <select aria-label="Filtrar por tipo" bind:value={filtroTipo}>
        <option value="todos">Tipo: Todos</option>
        <option value="bug">Error (bug)</option>
        <option value="recomendacion">Idea</option>
        <option value="experiencia">Experiencia</option>
      </select>
    </label>

    <label class="filtro-item">
      <span class="solo-lectores">Prioridad</span>
      <select aria-label="Filtrar por prioridad" bind:value={filtroPrioridad}>
        <option value="todos">Prioridad: Todas</option>
        <option value="alta">Alta</option>
        <option value="media">Media</option>
        <option value="baja">Baja</option>
      </select>
    </label>

    {#if consulta || filtroEstado !== 'todos' || filtroTipo !== 'todos' || filtroPrioridad !== 'todos'}
      <BotonPagina tamano="fila" variante="discreto" onclick={limpiarFiltros}>Limpiar</BotonPagina>
    {/if}
  </div>
</div>
