<script lang="ts">
  import BarraAcciones from '$lib/ui/BarraAcciones.svelte';
  import PaginaHerramienta from '$lib/ui/pagina/PaginaHerramienta.svelte';
  import Tarjeta from '$lib/ui/pagina/Tarjeta.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import EstadoVacio from '$lib/ui/EstadoVacio.svelte';
  import { onMount, type Snippet } from 'svelte';
  import { plegable } from '$lib/ui/transicion';
  import { analizarVeredicto, integrarVeredicto } from './servicio';
  import { agruparHallazgos, titulosVeredicto, type Veredicto } from './veredicto';

  let { objetivo, tarea, ocupado, ejecutarAccion, cerrar, controles, metricas, ayuda }: {
    objetivo: string; tarea: string; ocupado: boolean; cerrar: () => void;
    controles?: Snippet; metricas?: Snippet; ayuda?: Snippet;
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

{#snippet confirmar()}
  {#if informe}
    {#if metricas}
      <button type="button" class="b primaria-vista" use:relleno
        disabled={ocupado || integrando || (informe.nivel === 'rompe' && !aceptarRompe)} onclick={integrar}>
        {integrando ? 'Integrando…' : informe.nivel === 'rompe' ? 'Integrar con hallazgos críticos' : 'Integrar esta fase'}
      </button>
    {:else}
      <button type="button" class="principal" disabled={ocupado || integrando || (informe.nivel === 'rompe' && !aceptarRompe)} onclick={integrar}>
        {integrando ? 'Integrando…' : informe.nivel === 'rompe' ? 'Integrar de todos modos con rompe' : 'Integrar esta fase'}
      </button>
    {/if}
  {/if}
{/snippet}

{#snippet ficha()}
  <section class="veredicto" class:integrada={!metricas} aria-label={`Revisión antes de integrar la fase ${tarea}`} aria-busy={cargando || integrando}>
    <header data-nivel={informe?.nivel}>
      <h3 bind:this={titulo} tabindex="-1">{informe ? titulosVeredicto[informe.nivel] : 'Revisión antes de integrar'}</h3>
      <p>Fase «{tarea}»</p>
    </header>
    {#if cargando}<EstadoVacio tipo="cargando" titulo="Comprobando el commit de la fase…" />{/if}
    {#if error}
      <EstadoVacio tipo="error" titulo="Vuelve a comprobar antes de integrar" detalle={error}>
        {#if metricas}<button class="b control-vista" onclick={() => void analizar()}>Volver a comprobar</button>{/if}
      </EstadoVacio>
    {/if}
    {#if informe}
      {#if !metricas}
        <p>El resultado corresponde a las comprobaciones habilitadas; no garantiza ausencia de problemas.</p>
      {/if}
      <p role="status">{informe.hallazgos.length} hallazgos · {informe.no_ejecutadas.length} comprobaciones sin ejecutar.</p>
      {#snippet commits(registro: Veredicto)}
        <dl><dt>Candidato</dt><dd><code>{registro.candidato}</code></dd><dt>Base</dt><dd><code>{registro.base}</code></dd><dt>Rama destino</dt><dd><code>{registro.rama_destino}</code></dd><dt>Destino actual</dt><dd><code>{registro.destino}</code></dd></dl>
      {/snippet}
      {#if metricas}
        <details use:plegable><summary>Commits y rama de esta revisión</summary>{@render commits(informe)}</details>
      {:else}
        <h4>Commits y rama de esta revisión</h4>
        {@render commits(informe)}
      {/if}
      {#if informe.no_ejecutadas.length}
        <h4>Comprobaciones que no corrieron</h4>
        <ul>{#each informe.no_ejecutadas as motivo}<li>{motivo}</li>{/each}</ul>
      {/if}
      {#if !metricas}
        <p>Las pruebas y la auditoría pertenecen a la verificación previa de la fase. Esta revisión no las vuelve a ejecutar ni arranca la app.</p>
      {/if}
      {#each grupos as grupo (grupo.origen)}
        {#snippet hallazgos()}
          <ul>{#each grupo.hallazgos as h}<li><strong>{h.nivel === 'rompe' ? 'Rompe' : h.nivel === 'revisar' ? 'Revisar' : 'Información'}:</strong> {h.mensaje}{#if h.archivo}<br /><code>{h.archivo}{h.linea ? `:${h.linea}` : ''}</code>{/if}</li>{/each}</ul>
        {/snippet}
        {#if metricas}
          <details use:plegable open={grupo.hallazgos.some(h => h.nivel === 'rompe')}>
            <summary>{grupo.origen} · {grupo.hallazgos.length} hallazgos</summary>
            {@render hallazgos()}
          </details>
        {:else}
          <h4>{grupo.origen} · {grupo.hallazgos.length} hallazgos</h4>
          {@render hallazgos()}
        {/if}
      {:else}<p class="sin-hallazgos">Sin hallazgos en lo comprobado. Revisa también las comprobaciones que no corrieron antes de decidir.</p>{/each}
      {#if informe.nivel === 'rompe'}
        <p class="error">Hay hallazgos que rompen. Recomendamos corregirlos antes de integrar.</p>
        <label><input type="checkbox" bind:checked={aceptarRompe} disabled={integrando || ocupado} /> Entiendo los hallazgos «rompe» y acepto integrar con ese riesgo.</label>
      {/if}
    {/if}
    {#if !metricas}
      <BarraAcciones etiqueta="Acciones de revisión">
        <button type="button" disabled={ocupado || cargando || integrando} onclick={() => void analizar()}>Volver a comprobar</button>
        <button type="button" disabled={integrando} onclick={cerrar}>Cerrar revisión</button>
        {#snippet acciones()}{@render confirmar()}{/snippet}
      </BarraAcciones>
    {/if}
  </section>
{/snippet}

{#if metricas}
  <PaginaHerramienta titulo="Integración de fases" descripcion="Revisa el candidato antes de confirmar la integración."
    {controles} {metricas} ocupado={cargando || integrando || ocupado}>
    {#snippet principal()}
      {@render confirmar()}
    {/snippet}
    {#snippet secundarias()}
      <button type="button" class="b control-vista" data-cierra-popover disabled={ocupado || cargando || integrando} onclick={() => void analizar()}>Volver a comprobar</button>
      <button type="button" class="b control-vista" data-cierra-popover disabled={integrando} onclick={cerrar}>Cerrar revisión</button>
    {/snippet}
    <Tarjeta>{@render ficha()}</Tarjeta>
    {@render ayuda?.()}
  </PaginaHerramienta>
{:else}
  {@render ficha()}
{/if}

<style>
  .veredicto { overflow-wrap: anywhere; color: var(--txt); font-size: var(--f-sec); min-width:0; }
  .integrada { padding:6px 0; border-block:1px solid var(--linea); }
  header { display:grid;gap:3px;margin-bottom:6px; }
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
  details { border-top: 1px solid var(--linea); padding: 2px 0; }
  summary { cursor: default; min-height: var(--h-control);align-content:center; }
  summary:hover { color:var(--pri-t); }
  .sin-hallazgos { color:var(--txt2); }
  label { display: flex; align-items: flex-start; gap: .5rem; line-height: 1.5; margin: .75rem 0; }
  input { margin-top: .25rem; accent-color: var(--pri); }
  .error { color: var(--rojo); }
  button:focus-visible, input:focus-visible, summary:focus-visible, h3:focus-visible { outline: 2px solid var(--focus-line); outline-offset: 3px; }
  @media (any-pointer:coarse) { button, summary, label { min-height:44px; } }
</style>
