<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { ObjetivoPersistente } from './contrato';
  let { consulta = $bindable(), filtro = $bindable(), objetivosDelProyecto, objetivosRequierenOperador, ocupado, cargando, cargarObjetivos }: {
    consulta: string;
    filtro: 'todos' | 'activos' | 'requiere_operador' | 'pausados' | 'verificados';
    objetivosDelProyecto: ObjetivoPersistente[];
    objetivosRequierenOperador: ObjetivoPersistente[];
    ocupado: boolean;
    cargando: boolean;
    cargarObjetivos: () => Promise<void>;
  } = $props();
</script>

<div class="filtros" role="group" aria-label="Buscar y filtrar objetivos">
  <div class="entrada buscador">
    <Icono nombre="buscar" />
    <input type="search" placeholder="Buscar por título, ID de objetivo o tarea…" bind:value={consulta} aria-label="Buscar objetivos persistentes" />
    {#if consulta}<button type="button" aria-label="Limpiar búsqueda" onclick={() => (consulta = '')}><Icono nombre="cerrar" /></button>{/if}
  </div>
  <select class="control-vista" aria-label="Estado del objetivo" bind:value={filtro}>
    <option value="todos">Todos ({objetivosDelProyecto.length})</option>
    <option value="activos">En ejecución ({objetivosDelProyecto.filter((o) => o.estado === 'en_curso').length})</option>
    <option value="requiere_operador">Requiere operador ({objetivosRequierenOperador.length})</option>
    <option value="pausados">En pausa ({objetivosDelProyecto.filter((o) => o.estado === 'pausado').length})</option>
    <option value="verificados">Verificados ({objetivosDelProyecto.filter((o) => o.estado === 'verificado').length})</option>
  </select>
  <button type="button" class="control-vista icono-vista" aria-label="Actualizar" disabled={cargando || ocupado} onclick={cargarObjetivos} title="Actualizar lista desde el motor">
    <Icono nombre="girando" clase={cargando ? 'gira' : ''} />
  </button>
</div>

<style>
  .filtros { display:flex; align-items:center; gap:5px; flex:1; min-width:0; }
  .buscador { flex:1; min-width:40px; height:32px; border-radius:var(--r-sm); }
  .buscador :global(.ic) { width:14px; height:14px; }
  select { max-width:44%; }
  @media (any-pointer:coarse) { .buscador { height:44px; } .buscador button { min-height:44px; min-width:44px; } }
</style>
