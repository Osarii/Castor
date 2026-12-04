<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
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
    if (cargando || integrando || ocupado) return;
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
  <header data-nivel={informe?.nivel}>
    <h3 bind:this={titulo} tabindex="-1">{informe ? titulosVeredicto[informe.nivel] : 'Revisión antes de integrar'}</h3>
    <p>Fase «{tarea}»</p>
  </header>
  {#if cargando}<EstadoVacio tipo="cargando" titulo="Comprobando el commit de la fase…" />{/if}
  {#if error}<EstadoVacio tipo="error" titulo="Vuelve a comprobar antes de integrar." detalle={error} />{/if}
  {#if informe}
    <p role="status">{informe.hallazgos.length} hallazgos · {informe.no_ejecutadas.length} comprobaciones sin ejecutar.</p>
    <p>El resultado corresponde a las comprobaciones habilitadas; no garantiza ausencia de problemas.</p>
    <details use:plegable>
      <summary>Commits y rama de esta revisión</summary>
      <dl><dt>Candidato</dt><dd><code>{informe.candidato}</code></dd><dt>Base</dt><dd><code>{informe.base}</code></dd><dt>Rama destino</dt><dd><code>{informe.rama_destino}</code></dd><dt>Destino actual</dt><dd><code>{informe.destino}</code></dd></dl>
    </details>
    {#if informe.no_ejecutadas.length}
      <h4>Comprobaciones que no corrieron</h4>
      <ul>{#each informe.no_ejecutadas as motivo}<li>{motivo}</li>{/each}</ul>
    {/if}
    <p>Las pruebas y la auditoría pertenecen a la verificación previa de la fase. Esta revisión no las vuelve a ejecutar ni arranca la app.</p>
    {#each grupos as grupo (grupo.origen)}
      <details use:plegable open={grupo.hallazgos.some(h => h.nivel === 'rompe')}>
        <summary>{grupo.origen} · {grupo.hallazgos.length} hallazgos</summary>
        <ul>{#each grupo.hallazgos as h}<li><strong>{h.nivel === 'rompe' ? 'Rompe' : h.nivel === 'revisar' ? 'Revisar' : 'Información'}:</strong> {h.mensaje}{#if h.archivo}<br /><code>{h.archivo}{h.linea ? `:${h.linea}` : ''}</code>{/if}</li>{/each}</ul>
      </details>
    {:else}<p class="sin-hallazgos">Sin hallazgos en lo comprobado. Revisa también las comprobaciones que no corrieron antes de decidir.</p>{/each}
    {#if informe.nivel === 'rompe'}
      <p class="error">Hay hallazgos que rompen. Recomendamos corregirlos antes de integrar.</p>
      <label><input type="checkbox" bind:checked={aceptarRompe} disabled={integrando || ocupado} /> Entiendo los hallazgos «rompe» y acepto integrar con ese riesgo.</label>
    {/if}
  {/if}
  <BarraAcciones etiqueta="Acciones de revisión">
    <button type="button" disabled={ocupado || cargando || integrando} onclick={() => void analizar()}>Volver a comprobar</button>
    <button type="button" disabled={integrando} onclick={cerrar}>Cerrar revisión</button>
    {#snippet acciones()}
      {#if informe}
    <button type="button" class="principal" disabled={ocupado || integrando || (informe.nivel === 'rompe' && !aceptarRompe)} onclick={integrar}>
      {integrando ? 'Integrando…' : informe.nivel === 'rompe' ? 'Integrar de todos modos con rompe' : 'Integrar esta fase'}
    </button>
      {/if}
    {/snippet}
  </BarraAcciones>
</section>

<style>
  .veredicto { padding: 1rem; background: var(--campo); border: 1px solid var(--linea2); border-radius: var(--r-panel); overflow-wrap: anywhere; color: var(--txt); font-size: var(--f-sec); min-width:0; }
  header { display:grid;gap:.35rem;margin-bottom:1rem; }
  header p { color:var(--txt2);margin:0; }
  header[data-nivel='rompe'] h3 { color:var(--rojo); }
  header[data-nivel='revisar'] h3 { color:var(--atn); }
  h3 { font-size: var(--f-base); margin: 0; }
  h4 { font-size: var(--f-sec); margin: 1.25rem 0 .5rem; }
  p, li { line-height: 1.5; }
  li + li { margin-top: .5rem; }
  dl { display:grid;gap:.25rem; }
  dt { color:var(--txt2);margin-top:.5rem; }
  dd { margin:0;min-width:0; }
  code { font-family: var(--mono); font-size: inherit; overflow-wrap: anywhere; }
  details { border-top: 1px solid var(--linea); padding: .75rem 0; }
  summary { cursor: pointer; min-height: 2.75rem;align-content:center; }
  summary:hover { color:var(--pri-t); }
  .sin-hallazgos { padding:.75rem;background:var(--panel);border-radius:var(--r-control); }
  label { display: flex; align-items: flex-start; gap: .5rem; line-height: 1.5; margin: .75rem 0; }
  input { margin-top: .25rem; accent-color: var(--pri); }
  button { min-height: 2.75rem; padding: .5rem .75rem; border: 1px solid var(--linea2); border-radius: var(--r-control); background: var(--panel); color: var(--txt); cursor: pointer; font: inherit;max-width:100%;overflow-wrap:anywhere; }
  button:hover:not(:disabled) { background: var(--hover); }
  button:active:not(:disabled) { border-color:var(--txt); }
  .principal, .principal:hover { background: var(--pri); color: var(--sobre-pri); border-color: var(--pri); }
  .error { color: var(--rojo); }
  button:disabled { opacity: .5; cursor: default; }
  button:focus-visible, input:focus-visible, summary:focus-visible, h3:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 3px; }
</style>
