<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  let { consulta = $bindable(), filtroEstado = $bindable(), filtroTipo = $bindable(), filtroPrioridad = $bindable(), total, limpiarFiltros }: {
    consulta: string; filtroEstado: string; filtroTipo: string; filtroPrioridad: string; total: number; limpiarFiltros: () => void;
  } = $props();
</script>

<div class="barra-herramientas">
  <div class="buscador entrada">
    <Icono nombre="buscar" />
    <input
      type="search"
      placeholder="Buscar por referencia, título, descripción, pasos o contacto…"
      bind:value={consulta}
      aria-label="Buscar en reportes de Escucha"
    />
    {#if consulta}
      <button type="button" aria-label="Borrar búsqueda" onclick={() => (consulta = '')}>✕</button>
    {/if}
  </div>

  <div class="filtros-grupo">
    <label class="filtro-item entrada">
      <span>Estado:</span>
      <select bind:value={filtroEstado}>
        <option value="todos">Todos ({total})</option>
        <option value="nuevo">Nuevo</option>
        <option value="en_revision">En revisión</option>
        <option value="planificado">Planificado</option>
        <option value="resuelto">Resuelto</option>
        <option value="cerrado">Cerrado</option>
      </select>
    </label>

    <label class="filtro-item entrada">
      <span>Tipo:</span>
      <select bind:value={filtroTipo}>
        <option value="todos">Todos los tipos</option>
        <option value="bug">Error (bug)</option>
        <option value="recomendacion">Idea</option>
        <option value="experiencia">Experiencia</option>
      </select>
    </label>

    <label class="filtro-item entrada">
      <span>Prioridad:</span>
      <select bind:value={filtroPrioridad}>
        <option value="todos">Todas</option>
        <option value="alta">Alta</option>
        <option value="media">Media</option>
        <option value="baja">Baja</option>
      </select>
    </label>

    {#if consulta || filtroEstado !== 'todos' || filtroTipo !== 'todos' || filtroPrioridad !== 'todos'}
      <button type="button" class="b fantasma chico" onclick={limpiarFiltros}>Limpiar</button>
    {/if}
  </div>
</div>
