<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { seleccion } from '$lib/estado';
  import { agentesDe, historialDe, type Evidencia, type IdAgente } from './orquestacion';

  let { agente, corridas }: { agente: IdAgente; corridas: Evidencia[] } = $props();
  const nodo = $derived(agentesDe(corridas[0]).find((a) => a.id === agente)!);
  const historial = $derived(historialDe(agente, corridas));
  const esPruebas = $derived(agente === 'sandbox');
</script>

<div class="panel" aria-label="Historial de {nodo.titulo}">
  <header>
    <div>
      <h3>{nodo.titulo}</h3>
      <small class="mono">Historial en este proyecto</small>
    </div>
    <button class="btn-ic" aria-label="Cerrar historial" onclick={() => (seleccion.agente = null)}><Icono nombre="cerrar" /></button>
  </header>

  {#if !historial.length}
    <div class="vacio">
      <Icono nombre="reloj" />
      <p>Aún no hay corridas de Fiber en las que haya participado este agente.</p>
      <small>Cuando se lance una misión para este proyecto, aquí aparecerán sus invocaciones, archivos, veredictos y reparaciones.</small>
    </div>
  {:else}
    <ol>
      {#each historial as h (h.run_id)}
        <li>
          <div class="fila"><span class="mono">run {h.run_id.slice(0, 8)}</span><span class="mono estado">{h.estado}</span></div>
          <p class="obj">{h.objetivo}</p>
          {#each h.invocaciones as inv, i (i)}
            <div class="inv" class:mal={!inv.ok}><Icono nombre={inv.ok ? 'hecho' : 'alerta'} /><span>{inv.rol}</span><span class="mono">salida {inv.salida} · {inv.terminacion}</span></div>
          {/each}
          {#if h.veredicto}<div class="dato"><span>Veredicto del auditor</span><b class="mono">{h.veredicto}</b></div>{/if}
          {#if esPruebas}<div class="dato"><span>Pruebas</span><b class="mono">{h.estado === 'Verificada' ? 'pasaron' : h.razon ?? 'sin resultado'}</b></div>{/if}
          {#if h.ciclos !== null && h.ciclos > 1}<div class="dato"><span>Reparaciones</span><b class="mono">{h.ciclos - 1}</b></div>{/if}
          {#if h.error}<div class="dato mal"><span>Error</span><b>{h.error}</b></div>{/if}
          {#if h.archivos.length}
            <details><summary class="mono">{h.archivos.length} archivo{h.archivos.length === 1 ? '' : 's'} tocado{h.archivos.length === 1 ? '' : 's'} en la corrida</summary>
              <ul>{#each h.archivos as f (f)}<li class="mono">{f}</li>{/each}</ul>
            </details>
          {/if}
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .panel { display: flex; flex-direction: column; }
  header { display: flex; justify-content: space-between; align-items: flex-start; gap: 8px; padding: 14px 14px 10px; border-bottom: 1px solid var(--linea); }
  h3 { margin: 0; font-size: 1rem; letter-spacing: -0.02em; }
  small { color: var(--txt3); font-size: 0.6875rem; }
  ol { list-style: none; margin: 0; padding: 10px 14px 14px; overflow: auto; display: flex; flex-direction: column; gap: 14px; }
  li { display: flex; flex-direction: column; gap: 6px; padding-bottom: 12px; border-bottom: 1px solid var(--linea); }
  li:last-child { border-bottom: 0; }
  .fila { display: flex; justify-content: space-between; font-size: 0.6875rem; color: var(--txt3); }
  .estado { color: var(--txt2); }
  .obj { margin: 0; font-size: 0.78125rem; color: var(--txt2); display: -webkit-box; -webkit-line-clamp: 3; line-clamp: 3; -webkit-box-orient: vertical; overflow: hidden; }
  .inv { display: flex; align-items: center; gap: 8px; font-size: 0.78125rem; }
  .inv :global(.ic) { width: 16px; height: 16px; color: var(--pri); flex: none; }
  .inv.mal :global(.ic), .mal b { color: #d8705f; }
  .inv .mono { margin-left: auto; font-size: 0.65625rem; color: var(--txt3); }
  .dato { display: flex; justify-content: space-between; gap: 10px; font-size: 0.75rem; color: var(--txt2); }
  .dato b { font-weight: 600; text-align: right; }
  details summary { cursor: pointer; font-size: 0.6875rem; color: var(--txt2); }
  details ul { list-style: none; padding: 6px 0 0; margin: 0; display: flex; flex-direction: column; gap: 3px; }
  details li { border: 0; padding: 0; font-size: 0.6875rem; color: var(--txt3); word-break: break-all; }
  .vacio { display: flex; flex-direction: column; gap: 8px; padding: 28px 18px; align-items: flex-start; color: var(--txt2); }
  .vacio :global(.ic) { width: 24px; height: 24px; color: var(--txt3); }
  .vacio p { margin: 0; font-size: 0.84375rem; }
</style>
