<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { onMount } from 'svelte';
  import type { AgenteActivo } from './armazonModelo';

  type Resumen = { filas: { id: string; nombre: string; proyecto: string }[]; activos: AgenteActivo[] | null; consumo: string; disponible: boolean };
  let resumen = $state<Resumen>();
  let error = $state('');

  async function actualizar() {
    try { resumen = await invoke<Resumen | undefined>('escritorio_panel'); }
    catch (e) { error = String(e); }
  }

  function cerrar(evento: KeyboardEvent) {
    if (evento.key !== 'Escape') return;
    evento.preventDefault();
    void invoke('escritorio_cerrar_panel').catch(e => error = String(e));
  }

  function abrir(id?: string) {
    void invoke('escritorio_decision', { id }).catch(e => error = String(e));
  }

  onMount(() => {
    const evento = listen('escritorio:resumen', actualizar);
    void actualizar();
    return () => { void evento.then(cancelar => cancelar()); };
  });
</script>

<svelte:window onkeydown={cerrar} />

<main class="rapido" aria-label="Panel rápido de Quimera" use:navegarFilas>
  <header><h1>Quimera</h1><button class="control-vista" data-fila onclick={() => abrir()}>Abrir Quimera</button></header>
  {#if error}<p class="seleccionable" role="alert">{error}</p>{/if}
  <section aria-label="Decisiones">
    <h2>Esperan tu decisión {resumen?.disponible ? `· ${resumen.filas.length}` : ''}</h2>
    {#each resumen?.filas ?? [] as fila (fila.id)}
      <button class="decision" data-fila onclick={() => abrir(fila.id)}><span>{fila.nombre}</span><small>{fila.proyecto}</small></button>
    {:else}
      <p>{resumen?.disponible ? 'No hay decisiones pendientes.' : 'Sin datos de decisiones.'}</p>
    {/each}
  </section>
  <section aria-label="Agentes">
    <h2>Agentes trabajando {resumen?.activos ? `· ${resumen.activos.length}` : ''}</h2>
    {#each resumen?.activos ?? [] as agente}
      <p>{agente.nombre} · {agente.proyecto}</p>
    {:else}
      <p>{resumen?.activos ? 'Sin agentes trabajando.' : 'Sin datos de actividad.'}</p>
    {/each}
  </section>
  <section aria-label="Consumo"><h2>Consumo de hoy</h2><p>{resumen?.consumo ?? 'Sin dato'}</p></section>
</main>

<style>
  .rapido { height:100dvh; overflow:auto; background:var(--panel); }
  header { display:flex; align-items:center; justify-content:space-between; gap:8px; padding:8px 12px; border-bottom:1px solid var(--linea); }
  h1 { font-size:15px; margin:0; }
  h2 { font-size:12px; margin:0 0 3px; color:var(--txt2); }
  p,small { color:var(--txt3); font-size:11px; margin:0; }
  section { padding:8px 12px; border-bottom:1px solid var(--linea); }
  .decision { display:grid; padding:4px; width:100%; text-align:start; border-radius:6px; overflow-wrap:anywhere; font-size:13px; }
  .decision:hover { background:var(--hover); }
  .decision:active { background:var(--sel); }
</style>
