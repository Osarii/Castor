<script lang="ts">
  import { resumenPruebas, lenguajeLlano } from './hechosActividadModelo';
  import { falloTrazaLegible } from './textoHumanoModelo';
  import { plegable } from '$lib/ui/transicion';
  import CaptureView from '$lib/modulos/design/CaptureView.svelte';
  import type { VistaEvidenciaFase } from './contrato';

  let { vista, arranque = true }: { vista: VistaEvidenciaFase; arranque?: boolean } = $props();
  const extra = $derived(vista.evidence.extra);
  const momentos = $derived([
    { titulo: 'Antes', captura: vista.before, dato: extra?.evidencia_fase?.antes },
    { titulo: 'Después', captura: vista.after, dato: extra?.evidencia_fase?.despues },
  ]);
</script>

{#if extra?.audit_session_isolated}<p>Auditoría con el mismo proveedor (sesión aislada)</p>{/if}
{#if arranque && extra?.arranque_fase}
  <section aria-label="Resumen de arranque"><h4>Resumen de arranque</h4><p>{lenguajeLlano(extra.arranque_fase)}</p></section>
{/if}
{#if extra?.comparacion_fase}
  <section aria-label="Comparación de la auditoría"><h4>Qué se cumplió</h4><p>{lenguajeLlano(extra.comparacion_fase)}</p></section>
{/if}
{#if momentos.some(m => m.captura || m.dato?.aviso || m.dato?.endpoints?.length)}
  <div class="comparacion">
    {#each momentos as momento (momento.titulo)}
      <section aria-label={momento.titulo}>
        <h4>{momento.titulo}</h4>
        {#if momento.captura}<CaptureView capture={momento.captura} />{/if}
        {#if momento.dato?.aviso}<p role="status">{lenguajeLlano(momento.dato.aviso)}</p>{/if}
        {#each momento.dato?.endpoints ?? [] as respuesta (respuesta.ruta)}
          <details use:plegable>
            <summary><code>{respuesta.metodo} {respuesta.ruta}</code> {respuesta.estado ?? 'Sin respuesta'}</summary>
            {#if respuesta.aviso}<p>{lenguajeLlano(respuesta.aviso)}</p>{/if}
            
          </details>
        {/each}
        {#if !momento.captura && !momento.dato?.aviso && !momento.dato?.endpoints?.length}<p>Sin evidencia registrada.</p>{/if}
      </section>
    {/each}
  </div>
{/if}
{#if extra?.failed_test_output}
  <p>{resumenPruebas(extra.failed_test_output) || falloTrazaLegible(extra.failed_test_output)}</p>
{/if}
{#if extra?.test_output}
  {#if resumenPruebas(extra.test_output)}<p>{resumenPruebas(extra.test_output)}</p>{/if}
{/if}

<style>
  .comparacion { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(210px, 100%), 1fr)); gap: 8px; }
  .comparacion > section { min-width: 0; overflow: hidden; contain: content; background: var(--campo); border: 1px solid var(--linea); border-radius: var(--r-sm); padding: 8px; }
  h4 { margin: 0 0 4px; font-size: .8125rem; }
  p { white-space: pre-wrap; overflow-wrap: anywhere; font-size: .8125rem; }
  summary { cursor: default; font-size: .8125rem; padding: 4px 0; }
</style>
