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
  <div class="herramientas">
    <div class="buscador">
      <Icono nombre="buscar" />
      <input
        type="search"
        placeholder="Buscar por título, ID de objetivo o tarea…"
        bind:value={consulta}
        aria-label="Buscar objetivos persistentes"
      />
      {#if consulta}
        <button type="button" class="btn-limpiar" onclick={() => (consulta = '')}>✕</button>
      {/if}
    </div>

    <div class="filtros">
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'todos'}
        onclick={() => (filtro = 'todos')}
      >
        Todos ({objetivosDelProyecto.length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'activos'}
        onclick={() => (filtro = 'activos')}
      >
        En ejecución ({objetivosDelProyecto.filter((o) => o.estado === 'en_curso').length})
      </button>
      <button
        type="button"
        class="btn-filtro urgente"
        class:activo={filtro === 'requiere_operador'}
        onclick={() => (filtro = 'requiere_operador')}
      >
        Requiere operador ({objetivosRequierenOperador.length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'pausados'}
        onclick={() => (filtro = 'pausados')}
      >
        En pausa ({objetivosDelProyecto.filter((o) => o.estado === 'pausado').length})
      </button>
      <button
        type="button"
        class="btn-filtro"
        class:activo={filtro === 'verificados'}
        onclick={() => (filtro = 'verificados')}
      >
        Verificados ({objetivosDelProyecto.filter((o) => o.estado === 'verificado').length})
      </button>

      <button
        type="button"
        class="btn-sec btn-sm"
        disabled={cargando || ocupado}
        onclick={cargarObjetivos}
        title="Actualizar lista desde el motor"
      >
        <Icono nombre="girando" clase={cargando ? "gira" : ""} />
      </button>
    </div>
  </div>


<style>
  /* Herramientas y Filtros */
  .herramientas {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    flex-wrap: wrap;
  }
  .buscador {
    display: flex;
    align-items: center;
    gap: 8px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    border-radius: var(--r-md);
    padding: 0 12px;
    height: 38px;
    min-width: 280px;
    flex: 1;
    max-width: 480px;
  }
  .buscador input {
    border: none;
    background: transparent;
    width: 100%;
    outline: none;
    font-size: 0.84375rem;
    color: var(--txt);
  }
  .btn-limpiar {
    color: var(--txt3);
    font-size: 0.75rem;
  }
  .filtros {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }
  .btn-filtro {
    padding: 6px 12px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea);
    color: var(--txt2);
    font-size: 0.78125rem;
    font-weight: 600;
  }
  .btn-filtro.activo {
    background: var(--panel);
    color: var(--txt);
    border-color: var(--linea2);
  }
  .btn-filtro.urgente {
    color: var(--atn);
  }
  .btn-filtro.urgente.activo {
    background: var(--atnf);
  }

  .btn-sm {
    height: 32px;
    padding: 0 10px;
  }
  .btn-sec {
    height: 36px;
    padding: 0 14px;
    border-radius: 9px;
    background: var(--panel);
    border: 1px solid var(--linea2);
    color: var(--txt);
    font-weight: 600;
    font-size: 0.8125rem;
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

</style>
