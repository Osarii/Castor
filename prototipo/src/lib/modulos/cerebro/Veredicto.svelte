<script lang="ts">
  import { onMount } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { analizarVeredicto, integrarVeredicto } from './servicio';
  import { agruparHallazgos, titulosVeredicto, type Veredicto } from './veredicto';

  let { objetivo, tarea, ocupado, ejecutarAccion, cerrar }: {
    objetivo: string; tarea: string; ocupado: boolean; cerrar: () => void;
    ejecutarAccion: (fn: () => Promise<unknown>, mensaje?: string) => void;
  } = $props();
  let informe = $state<Veredicto | null>(null);
  let error = $state('');
  let cargando = $state(false);
  let integrando = $state(false);
  let aceptarRompe = $state(false);
  let titulo: HTMLHeadingElement;
  const grupos = $derived(agruparHallazgos(informe?.hallazgos ?? []));

  async function analizar() {
    cargando = true; informe = null; error = ''; aceptarRompe = false;
    try { informe = await analizarVeredicto(objetivo, tarea); }
    catch (e) { error = String(e); }
    finally { cargando = false; }
  }
  function integrar() {
    if (!informe || integrando || ocupado) return;
    const visto = informe;
    integrando = true;
    ejecutarAccion(async () => {
      try {
        const resultado = await integrarVeredicto(objetivo, tarea, visto, aceptarRompe);
        cerrar(); return resultado;
      } catch (e) {
        error = String(e); informe = null; aceptarRompe = false;
        throw e;
      } finally { integrando = false; }
    }, `Fase «${tarea}» integrada.`);
  }
  onMount(() => { titulo?.focus(); void analizar(); });
</script>

<section class="veredicto" aria-label={`Revisión antes de integrar la fase ${tarea}`} aria-busy={cargando || integrando}>
  <h3 bind:this={titulo} tabindex="-1">{informe ? titulosVeredicto[informe.nivel] : 'Revisión antes de integrar'}</h3>
  {#if cargando}<p role="status">Comprobando el commit de la fase…</p>{/if}
  {#if error}<p class="error" role="alert">{error} Vuelve a comprobar antes de integrar.</p>{/if}
  {#if informe}
    <p>Fase «{tarea}». El resultado corresponde a las comprobaciones habilitadas; no garantiza ausencia de problemas.</p>
    <p class="referencias">Candidato <code>{informe.candidato}</code><br />Base <code>{informe.base}</code><br />Rama destino <code>{informe.rama_destino}</code><br />Destino actual <code>{informe.destino}</code></p>
    {#if informe.no_ejecutadas.length}
      <h4>Comprobaciones que no corrieron</h4>
      <ul>{#each informe.no_ejecutadas as motivo}<li>{motivo}</li>{/each}</ul>
    {/if}
    <p>Las pruebas y la auditoría pertenecen a la verificación previa de la fase. Esta revisión no las vuelve a ejecutar ni arranca la app.</p>
    {#each grupos as grupo (grupo.origen)}
      <details use:plegable>
        <summary>{grupo.origen} · {grupo.hallazgos.length} hallazgos</summary>
        <ul>{#each grupo.hallazgos as h}<li><strong>{h.nivel === 'rompe' ? 'Rompe' : h.nivel === 'revisar' ? 'Revisar' : 'Información'}:</strong> {h.mensaje}{#if h.archivo}<br /><code>{h.archivo}{h.linea ? `:${h.linea}` : ''}</code>{/if}</li>{/each}</ul>
      </details>
    {:else}<p>Sin hallazgos en lo comprobado.</p>{/each}
    {#if informe.nivel === 'rompe'}
      <p class="error">Hay hallazgos que rompen. Recomendamos corregirlos antes de integrar.</p>
      <label><input type="checkbox" bind:checked={aceptarRompe} disabled={integrando || ocupado} /> Entiendo los hallazgos «rompe» y acepto integrar con ese riesgo.</label>
    {/if}
    <button type="button" class="principal" disabled={ocupado || integrando || (informe.nivel === 'rompe' && !aceptarRompe)} onclick={integrar}>
      {integrando ? 'Integrando…' : informe.nivel === 'rompe' ? 'Integrar de todos modos con rompe' : 'Integrar esta fase'}
    </button>
  {/if}
  <div class="acciones">
    <button type="button" disabled={ocupado || cargando || integrando} onclick={() => void analizar()}>Volver a comprobar</button>
    <button type="button" disabled={integrando} onclick={cerrar}>Cerrar revisión</button>
  </div>
</section>

<style>
  .veredicto { padding: 1rem; background: var(--campo); border: 1px solid var(--linea2); border-radius: var(--r-panel); overflow-wrap: anywhere; color: var(--txt); font-size: var(--f-sec); }
  h3 { font-size: var(--f-base); margin: 0 0 .75rem; }
  h4 { font-size: var(--f-sec); margin: 1.25rem 0 .5rem; }
  p, li { line-height: 1.5; }
  li + li { margin-top: .5rem; }
  .referencias { color: var(--txt2); }
  code { font-family: var(--mono); font-size: inherit; overflow-wrap: anywhere; }
  details { border-top: 1px solid var(--linea); padding: .75rem 0; }
  summary { cursor: pointer; min-height: 2rem; }
  label { display: flex; align-items: flex-start; gap: .5rem; line-height: 1.5; margin: .75rem 0; }
  input { margin-top: .25rem; accent-color: var(--pri); }
  button { min-height: 2.75rem; padding: .5rem .75rem; border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--panel); color: var(--txt); cursor: pointer; font-size: inherit; }
  button:hover { background: var(--hover); }
  .principal, .principal:hover { margin-top: .75rem; background: var(--pri); color: var(--sobre-pri); border-color: var(--pri); }
  .acciones { display: flex; flex-wrap: wrap; gap: .5rem; margin-top: .75rem; }
  .error { color: var(--rojo); }
  button:disabled { opacity: .5; cursor: default; }
  button:focus-visible, input:focus-visible, summary:focus-visible, h3:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 3px; }
</style>
