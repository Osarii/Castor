<script lang="ts">
  import { proyectos, chats, nav } from '$lib/estado';
  import Inspector from './Inspector.svelte';
  let elegido = $state('');
  const id = $derived(elegido || nav.proyecto || proyectos.lista[0]?.id || '');
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(proyecto?.repo || chats.contextos[id]?.repo || '');
</script>

<div class="panel-inspector">
  {#if proyectos.lista.length}
    <label>Proyecto que inspeccionar
      <select value={id} onchange={(e) => elegido = e.currentTarget.value}>
        {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
      </select>
    </label>
    {#key id}<Inspector {repo} />{/key}
  {:else}
    <div class="vacio" role="status">
      <strong>No hay proyectos para inspeccionar</strong>
      <p>Abre o crea un proyecto desde Proyectos para consultar sus archivos.</p>
    </div>
  {/if}
</div>

<style>
  :global(.panel-escritorio):has(> .panel-inspector){height:100%}
  .panel-inspector{display:grid;grid-template-rows:auto minmax(0,1fr);gap:12px;min-width:0;height:100%}
  label{display:grid;gap:6px;font-size:var(--f-sec);color:var(--txt2)}
  select{width:100%;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit}
  select:focus-visible{outline:2px solid var(--focus-line);outline-offset:2px}
</style>
