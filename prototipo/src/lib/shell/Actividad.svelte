<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { abrirPestanaTarea, cargarTareas, irTarea, tareasUI, tareasVisibles } from '$lib/estado';
  import { resumenTarea } from '$lib/estado/tareasModelo';
  import { enTauri } from '$lib/util/tauri';
  import IconoEstado from './IconoEstado.svelte';

  const tareas = $derived(tareasVisibles());
  const pendientes = $derived(tareas.filter(t => t.estado === 'necesita'));
  const trabajando = $derived(tareas.filter(t => t.estado === 'trabajando'));
  function abrir(t: (typeof tareas)[number]) {
    abrirPestanaTarea(t.id);
    irTarea(t.proyecto.id, t.id, t.estado === 'necesita' ? 'fases' : 'chat');
  }
</script>

<section class="actividad" aria-label="Actividad de tareas">
  <header><div><small>ESTADO ACTUAL</small><h2>Actividad</h2></div><button onclick={() => void cargarTareas(true)} disabled={tareasUI.cargando || !enTauri()}>{tareasUI.cargando ? 'Actualizando…' : 'Actualizar'}</button></header>
  {#if tareasUI.error}<p transition:suave|global role="alert">No se pudo actualizar: {tareasUI.error}</p>{/if}
  {#if !tareasUI.cargado && tareasUI.cargando}<p role="status">Cargando tareas…</p>{/if}
  {#if !tareasUI.cargado && !tareasUI.cargando}<p role="status">Todavía no hay datos de tareas disponibles.</p>{/if}
  {#if tareasUI.cargado}
  <div class="resumen"><span><strong>{pendientes.length}</strong> necesitan tu decisión</span><span><strong>{trabajando.length}</strong> tareas trabajando</span></div>
  <h3>Te necesitan</h3>
  {#each pendientes as t (t.id)}<button class="tarea" onclick={() => abrir(t)}><IconoEstado estado={t.estado} /><span><strong>{t.titulo}</strong><small>{t.proyecto.nombre} · {resumenTarea(t.objetivo, t.estado)}</small></span></button>{:else}<p class="vacio">Ninguna tarea espera tu decisión.</p>{/each}
  <h3>Trabajando</h3>
  {#each trabajando as t (t.id)}<button class="tarea" onclick={() => abrir(t)}><IconoEstado estado={t.estado} /><span><strong>{t.titulo}</strong><small>{t.proyecto.nombre}{t.agente ? ` · ${t.agente}` : ''}</small></span></button>{:else}<p class="vacio">No hay tareas trabajando.</p>{/each}
  {/if}
</section>

<style>
  .actividad{display:grid;gap:10px;color:var(--txt)}header{display:flex;flex-wrap:wrap;align-items:center;justify-content:space-between;gap:10px}h2,h3,p{margin:0}h2{font-size:1.25rem}h3{font-size:.875rem;margin-top:8px}small{color:var(--txt3);font-size:var(--f-sec)}header small{font-family:var(--mono)}header button{padding:6px 10px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt)}header button:disabled{opacity:.6}.resumen{display:flex;flex-wrap:wrap;gap:8px}.resumen span{padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--panel);font-size:var(--f-sec)}.resumen strong{color:var(--pri-t)}.tarea{display:flex;align-items:center;gap:10px;width:100%;min-height:48px;padding:8px;border:1px solid var(--linea);border-radius:var(--r-control);text-align:left;color:var(--txt)}.tarea:hover{background:var(--hover)}.tarea span{display:grid;min-width:0}.tarea strong,.tarea small{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.vacio{padding:8px;color:var(--txt3);font-size:var(--f-sec)}
  @media(pointer:coarse) { header button { min-height:44px; } }
</style>
