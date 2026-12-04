<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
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

<BarraAcciones etiqueta="Buscar y filtrar objetivos">
  <div class="entrada buscador">
    <Icono nombre="buscar" />
    <input type="search" placeholder="Buscar por título, ID de objetivo o tarea…" bind:value={consulta} aria-label="Buscar objetivos persistentes" />
    {#if consulta}<button type="button" aria-label="Limpiar búsqueda" onclick={() => (consulta = '')}><Icono nombre="cerrar" /></button>{/if}
  </div>
  <select aria-label="Estado del objetivo" bind:value={filtro}>
    <option value="todos">Todos ({objetivosDelProyecto.length})</option>
    <option value="activos">En ejecución ({objetivosDelProyecto.filter((o) => o.estado === 'en_curso').length})</option>
    <option value="requiere_operador">Requiere operador ({objetivosRequierenOperador.length})</option>
    <option value="pausados">En pausa ({objetivosDelProyecto.filter((o) => o.estado === 'pausado').length})</option>
    <option value="verificados">Verificados ({objetivosDelProyecto.filter((o) => o.estado === 'verificado').length})</option>
  </select>
  <button type="button" class="b" disabled={cargando || ocupado} onclick={cargarObjetivos} title="Actualizar lista desde el motor">
    <Icono nombre="girando" clase={cargando ? 'gira' : ''} />Actualizar
  </button>
</BarraAcciones>

<style>
  .buscador { flex:1 1 16rem; }
  select { min-height:var(--h-control-g); padding:var(--s1) var(--s2); border:1px solid var(--linea2); border-radius:var(--r-control); background:var(--campo); }
  @media (pointer:coarse) { .buscador { min-height:44px; } }
</style>
