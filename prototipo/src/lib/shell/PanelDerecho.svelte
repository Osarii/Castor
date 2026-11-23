<script lang="ts">
  import { nav, tareasVisibles } from '$lib/estado';
  import FasesResumen from '$lib/modulos/persistente/FasesResumen.svelte';
  import DiffTarea from '$lib/modulos/proyecto/DiffTarea.svelte';
  import TableroProyecto from '$lib/modulos/proyecto/TableroProyecto.svelte';
  let vista = $state<'fases' | 'cambios' | 'tablero'>('fases');
  const tarea = $derived(tareasVisibles().find((t) => t.id === nav.tarea));
</script>
<aside class="panel" aria-label="Información de la tarea"><div role="tablist" aria-label="Panel derecho">{#each ['fases','cambios','tablero'] as id}<button role="tab" aria-selected={vista === id} class:activa={vista === id} onclick={() => vista = id as typeof vista}>{id === 'fases' ? 'Fases' : id === 'cambios' ? 'Cambios' : 'Tablero'}</button>{/each}</div><div class="contenido">{#if !tarea}<p>Selecciona una tarea para ver sus fases y cambios.</p>{:else if vista === 'fases'}<FasesResumen objetivo={tarea.objetivo} />{:else if vista === 'cambios'}<DiffTarea objetivo={tarea.objetivo} />{:else}<TableroProyecto proyecto={tarea.proyecto} />{/if}</div></aside>
<style>.panel{height:100%;display:grid;grid-template-rows:36px minmax(0,1fr);min-width:0}.panel>div[role=tablist]{display:flex;border-bottom:1px solid var(--linea)}.panel>div[role=tablist] button{flex:1;min-height:36px;color:var(--txt2);font-size:12px}.panel>div[role=tablist] button.activa{color:var(--txt);box-shadow:inset 0 -2px var(--pri)}.contenido{overflow:auto;padding:12px;min-height:0}.contenido :global(.fases){margin:0;padding:0;border:0;background:transparent}.contenido :global(.diff){gap:10px}.contenido :global(.diff>header){display:block}.contenido :global(.diff>header button){margin-top:8px}.contenido :global(.tablero){gap:8px}.contenido :global(.tablero .barra){display:block}.contenido :global(.tablero .lienzo){min-height:300px}</style>
