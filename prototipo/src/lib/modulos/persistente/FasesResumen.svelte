<script lang="ts">
  import { onMount } from 'svelte';
  import { fiber, cargarCorridas } from '$lib/estado/fiber.svelte';
  import { etiquetaEstadoTarea, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { duracionCorrida, evidenciaDeFase } from './faseModelo';

  let { objetivo }: { objetivo: ObjetivoPersistente } = $props();
  let abierta = $state<string | null>(null);
  onMount(() => { void cargarCorridas(); });
</script>

<section class="fases" aria-label="Línea de tiempo de fases">
  <h2>Fases del plan</h2>
  <ol>
    {#each objetivo.tareas as tarea, i (tarea.id)}
      {@const corridas = evidenciaDeFase(tarea, fiber.corridas)}
      <li>
        <button type="button" class="fase" aria-expanded={abierta === tarea.id} onclick={() => abierta = abierta === tarea.id ? null : tarea.id}>
          <span class="numero">{i + 1}</span><span><strong>{tarea.id}</strong><small>{etiquetaEstadoTarea(tarea.estado)}</small></span><span aria-hidden="true">{abierta === tarea.id ? '−' : '+'}</span>
        </button>
        {#if abierta === tarea.id}
          <div class="detalle">
            <p><strong>Se pidió:</strong> {tarea.criterio}</p>
            <p><strong>Agentes:</strong> {tarea.agentes.length ? tarea.agentes.join(', ') : 'Sin agente asignado'}</p>
            {#if fiber.error}<p role="alert">No se pudo leer la evidencia: {fiber.error}</p>{/if}
            {#each corridas as corrida (corrida.run_id)}
              <div class="corrida">
                <p><strong>Corrida:</strong> <code>{corrida.run_id}</code> · <strong>Auditoría:</strong> {corrida.audit_verdict ?? 'Sin veredicto'} · <strong>Duración registrada:</strong> {duracionCorrida(corrida) === null ? 'No disponible' : `${(duracionCorrida(corrida)! / 1000).toFixed(1)} s`}</p>
                <p><strong>Invocaciones:</strong> {corrida.receipts.length}</p>
                {#if corrida.receipts.length}<ul>{#each corrida.receipts as recibo, j (j)}<li>{recibo.agent} · {recibo.role} · salida {recibo.exit_code}</li>{/each}</ul>{/if}
                <p><strong>Archivos cambiados:</strong> {corrida.changed_files.length ? corrida.changed_files.join(', ') : 'Sin archivos registrados'}</p>
              </div>
            {:else}<p>Esta fase todavía no tiene una corrida Fiber vinculada.</p>{/each}
            <div class="sin-foto"><strong>Antes / Después</strong><p>No hay capturas vinculadas a esta fase. Design Mode conserva capturas por operación, pero la evidencia de esta fase no registra sus identificadores.</p></div>
            <p>El registro de la fase enumera archivos, pero no contiene un diff de líneas añadidas y quitadas.</p>
          </div>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .fases{margin:18px 0;padding:18px;background:var(--bloque);border:1px solid var(--line);border-radius:var(--r-lg)}h2{font-size:20px;margin:0 0 14px}ol{list-style:none;margin:0;padding:0;border-left:2px solid var(--line-2)}ol>li{margin-left:12px;padding:0 0 12px}.fase{width:100%;display:flex;align-items:center;gap:12px;text-align:left;padding:12px;background:var(--bloque-2);border-radius:10px;color:var(--tx)}.fase span:nth-child(2){flex:1;min-width:0}.fase strong,.fase small{display:block;overflow-wrap:anywhere}.fase small{color:var(--tx-2);margin-top:3px}.numero{width:28px;height:28px;display:grid;place-items:center;background:var(--lima);color:#0b2414;border-radius:50%;font-weight:700;flex:none}.detalle{padding:14px;overflow-wrap:anywhere}.detalle p{line-height:1.5}.corrida{border-top:1px solid var(--line);padding-top:8px}.corrida ul{padding-left:22px}.sin-foto{border:1px dashed var(--line-2);border-radius:10px;padding:14px;background:var(--bloque-2)}.sin-foto p{margin-bottom:0}.fase:focus-visible{outline:2px solid var(--ac);outline-offset:3px}@media(max-width:720px){.fases{padding:12px}.detalle{padding:10px}.fase{padding:10px}}@media(prefers-reduced-motion:reduce){.fase{scroll-behavior:auto}}
</style>
