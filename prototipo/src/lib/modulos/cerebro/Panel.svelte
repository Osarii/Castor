<script lang="ts">
  import { proyectos, chats, nav } from '$lib/estado';
  import Memoria from './Memoria.svelte';
  import Preguntas from './Preguntas.svelte';
  import Directorio from './Directorio.svelte';
  import Impacto from './Impacto.svelte';
  import Seguridad from './Seguridad.svelte';
  let elegido = $state('');
  let cupos = $state(false);
  const id = $derived(elegido || nav.proyecto || proyectos.lista[0]?.id || '');
  const proyecto = $derived(proyectos.lista.find(p => p.id === id));
  const repo = $derived(proyecto?.repo || chats.contextos[id]?.repo || '');
</script>

<section aria-label="Cerebro">
  <h2>Cerebro</h2>
  <p>Preguntas, memoria, archivos relacionados e impacto del trabajo de los agentes de este proyecto.</p>
  <label>Proyecto
    <select value={id} onchange={e => elegido = e.currentTarget.value}>
      {#each proyectos.lista as p (p.id)}<option value={p.id}>{p.nombre}</option>{/each}
    </select>
  </label>
  <button aria-expanded={cupos} onclick={() => cupos = !cupos}>{cupos ? 'Cerrar cupos y modelos' : 'Abrir cupos y modelos'}</button>
  {#if cupos}
    {#await import('./Cupos.svelte')}<p role="status">Cargando cupos…</p>
    {:then modulo}<modulo.default />
    {:catch}<p role="alert">No se pudo cargar Cupos. Cierra y vuelve a abrir esta sección.</p>{/await}
  {/if}
  {#if repo}{#key repo}<Preguntas {repo} /><Memoria {repo} /><Directorio {repo} /><Impacto {repo} /><Seguridad {repo} />{/key}
  {:else}<p role="status">Selecciona un proyecto con una carpeta local para ver sus preguntas y memoria.</p>{/if}
</section>

<style>
  h2 { margin:0 0 12px; font-size:1rem; }
  p { margin:0; color:var(--txt2); line-height:1.5; }
  section { display:grid;gap:16px;min-width:0; }
  label { display:grid;gap:6px;font-size:var(--f-sec);color:var(--txt2); }
  select { min-width:0;width:100%;min-height:2.75rem;padding:8px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit; }
  select:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
  button { justify-self:start;min-height:2.75rem;padding:8px 12px;border:1px solid var(--linea2);border-radius:var(--r-control);background:var(--campo);color:var(--txt);font:inherit;cursor:pointer; }
  button:hover { background:var(--hover); }
  button:focus-visible { outline:2px solid var(--focus-line);outline-offset:2px; }
</style>
