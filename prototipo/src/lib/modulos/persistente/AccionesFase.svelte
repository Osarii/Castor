<script module lang="ts">
  import { servicioObjetivos, type ObjetivoPersistente, type TareaObjetivo } from '$lib/servicios/objetivos';
  import type { EjecutarAccion } from './accionesFaseModelo';

  export function confirmarCancelacionFase(objetivoId: string, faseId: string, ejecutar: EjecutarAccion) {
    if (!window.confirm(`¿Cancelar la fase en curso «${faseId}»?`)) return;
    ejecutar(() => servicioObjetivos.cancelarFase(objetivoId, faseId), 'Fase cancelada.');
  }
</script>

<script lang="ts">
  import { relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion from '$lib/ui/Confirmacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { motivoLegible } from '../proyecto/tableroModelo';
  import { corridaDetenida } from './corridaDetenida';
  import { servicioCorridaDetenida } from './corridaDetenidaServicio';
  import { accionPrincipalVisible, accionesPrincipales, decidirAccionesFase, type GestionFase, type ResultadoAccion } from './accionesFaseModelo';

  let { objetivo, tarea, gestion, ocupado, ejecutarAccion, resultado, decisionCompartida = false, alVerActividad, alCerrarRevision }: {
    objetivo: ObjetivoPersistente;
    tarea: TareaObjetivo;
    gestion?: GestionFase;
    ocupado: boolean;
    ejecutarAccion: EjecutarAccion;
    resultado?: ResultadoAccion;
    decisionCompartida?: boolean;
    alVerActividad: () => void;
    alCerrarRevision: () => void;
  } = $props();

  const decision = $derived(decidirAccionesFase(objetivo, tarea, !!gestion));
  const accion = $derived(accionPrincipalVisible(decision.principal, decisionCompartida));
  const principal = $derived(accion && accionesPrincipales[accion]);
  const motivo = $derived(motivoLegible(tarea.motivo) || decision.motivo);
  const detenida = $derived(corridaDetenida(tarea));
  let base = $state('');
  let candidato = $state('');
  let vistaVeredicto = $state<Promise<typeof import('$lib/modulos/cerebro/Veredicto.svelte')> | null>(null);
  const idBase = $props.id();

  function hacerPrincipal() {
    switch (decision.principal) {
      case 'continuar': gestion?.alAprobarTarea(objetivo.id, tarea.id, 'boton:AccionesFase'); break;
      case 'revisarRecuperacion': gestion?.alRevisarRecuperacion(objetivo.id, tarea.id); break;
      case 'recuperar': gestion?.alRecuperarUltima(objetivo.id, tarea.id); break;
      case 'revisarIntegracion': vistaVeredicto = import('$lib/modulos/cerebro/Veredicto.svelte'); break;
      case 'actividad': alVerActividad(); break;
    }
  }

  function reejecutar() {
    if (!window.confirm(`¿Reejecutar la fase «${tarea.id}»? Se descarta el trabajo de su rama, se ejecuta de nuevo sobre la base actual y consume cuota.`)) return;
    ejecutarAccion(() => servicioObjetivos.reejecutarFase(objetivo.id, tarea.id), 'Fase enviada a reejecutar.');
  }

  function ampliar() {
    if (!window.confirm('¿Permitir crear y modificar archivos en todo el proyecto? Git, secretos, enlaces y rutas externas siguen protegidos. La tarea seguirá en pausa y requerirá aprobación para ejecutar.')) return;
    ejecutarAccion(() => servicioObjetivos.ampliarAlcance(objetivo.id, tarea.id), 'Alcance ampliado a todo el proyecto.');
  }

  function cancelar() {
    confirmarCancelacionFase(objetivo.id, tarea.id, ejecutarAccion);
  }
</script>

{#snippet formularioBase(esPrincipal: boolean)}
  <form onsubmit={(e) => { e.preventDefault(); gestion?.alConfirmarBase(objetivo.id, tarea.id, base); }}>
    <label for={idBase}>Commit base integrado (SHA de 40 caracteres)</label>
    <input id={idBase} type="text" pattern="[0-9a-fA-F]{40}" bind:value={base} disabled={ocupado || objetivo.vencido} required />
    {#if esPrincipal}
      <button type="submit" class="control-vista primaria-vista" use:relleno disabled={ocupado || objetivo.vencido || !base}>
        <EtiquetaRodante>{accionesPrincipales.confirmarBase.texto}</EtiquetaRodante>
      </button>
    {:else}
      <button type="submit" class="control-vista" disabled={ocupado || objetivo.vencido || !base}>{accionesPrincipales.confirmarBase.texto}</button>
    {/if}
  </form>
{/snippet}

<section class="decision" aria-label="Decisiones de la fase">
  {#if !decisionCompartida}<p class="motivo">{motivo}</p>{/if}
  {#if tarea.motivo}
    <details class="detalle-motivo" use:plegable>
      <summary>Ver detalle</summary>
      <pre>{tarea.motivo}</pre>
    </details>
  {/if}

  {#if detenida && !decisionCompartida && !objetivo.cancelado && !objetivo.vencido}
    <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado}
      title="Reanuda desde el punto de control y puede usar cuota."
      onclick={() => ejecutarAccion(() => servicioCorridaDetenida.reanudar(objetivo.id, tarea.id))}><EtiquetaRodante>Reanudar corrida</EtiquetaRodante></button>
  {:else if principal && !(detenida && decisionCompartida && accion === 'recuperar')}
    {#if decision.principal === 'confirmarBase'}
      {@render formularioBase(true)}
    {:else}
      <button type="button" class="control-vista primaria-vista" use:relleno title={principal.consecuencia || undefined} disabled={decision.principal !== 'actividad' && (ocupado || decision.deshabilitada)} onclick={hacerPrincipal}>
        <EtiquetaRodante>
          <Icono nombre={decision.principal === 'continuar' || decision.principal === 'recuperar' ? 'play' : decision.principal === 'actividad' ? 'reloj' : 'escudo'} />
          {principal.texto}
        </EtiquetaRodante>
      </button>
    {/if}
  {/if}

  {#if decision.confirmarBase && accion !== 'confirmarBase'}
    {@render formularioBase(false)}
  {/if}
  {#if decision.mas.length || detenida}
      <div class="adicionales">
        {#if detenida && !objetivo.cancelado}
          <button type="button" class="control-vista peligro" disabled={ocupado}
            onclick={() => ejecutarAccion(() => servicioCorridaDetenida.cancelar(objetivo.id, tarea.id), 'Fase cancelada.')}>Cancelar corrida detenida</button>
        {/if}
        {#each decision.mas as accion (accion)}
          {#if accion === 'dividir'}
            <button type="button" class="control-vista" disabled={ocupado} onclick={() => gestion?.alAbrirDivision(objetivo.id, tarea.id, objetivo.revision_plan)}>
              <Icono nombre="nodo" />Dividir por archivos
            </button>
          {:else if accion === 'revertir'}
            <form onsubmit={(e) => { e.preventDefault(); gestion?.alPrepararReversion(objetivo.id, tarea.id, candidato); }}>
              <label for={`${idBase}-reversion`}>Commit candidato verificado (SHA de 40 caracteres)</label>
              <input id={`${idBase}-reversion`} type="text" pattern="[0-9a-fA-F]{40}" bind:value={candidato} disabled={ocupado} required />
              <button type="submit" class="control-vista" disabled={ocupado || !candidato}>Preparar reversión</button>
              <p>Prepara un candidato para revisar antes de aplicar la reversión.</p>
            </form>
          {:else if accion === 'descartar' && !detenida}
            <div class="opcion">
              <button type="button" class="control-vista peligro" disabled={ocupado || objetivo.cancelado} onclick={() => gestion?.alDescartarTarea(objetivo.id, tarea.id)}>Descartar fase</button>
              <p>Se conserva el historial de la fase.</p>
            </div>
          {:else if accion === 'cancelar'}
            <button type="button" class="control-vista peligro" disabled={ocupado} onclick={cancelar}>Cancelar fase</button>
          {:else if accion === 'reejecutar'}
            <button type="button" class="control-vista" disabled={ocupado} onclick={reejecutar}>Reejecutar fase</button>
          {:else if accion === 'ampliar'}
            <button type="button" class="control-vista" disabled={ocupado} onclick={ampliar}>Permitir todo el proyecto</button>
          {/if}
        {/each}
      </div>
  {/if}
  {#if resultado}
    <p class="resultado" class:error={resultado.error} role={resultado.error ? 'alert' : 'status'}>
      {#if resultado.confirmacion}{#key resultado.confirmacion}<Confirmacion marca={resultado.confirmacion} />{/key}{/if}
      {resultado.texto}
    </p>
  {/if}
  {#if decision.porIntegrar && vistaVeredicto}
    {#await vistaVeredicto}<p role="status">Abriendo revisión…</p>
    {:then vista}
      <vista.default objetivo={objetivo.id} tarea={tarea.id} {ocupado} {ejecutarAccion}
        cerrar={() => { vistaVeredicto = null; alCerrarRevision(); }} />
    {:catch}<p role="alert">No se pudo abrir la revisión. Pulsa «Revisar integración» para reintentar.</p>{/await}
  {/if}
</section>

<style>
  .decision { display:grid; justify-items:start; gap:8px; padding:12px 0; min-width:0; overflow-wrap:anywhere; }
  .decision > *, form, .opcion { max-width:100%; min-width:0; }
  p { margin:0; }
  .motivo { font-weight:600; font-size:var(--f-base); }
  .adicionales p { color:var(--txt2); }
  .control-vista { max-width:100%; white-space:normal; text-align:start; padding-block:6px; }
  .detalle-motivo pre { margin:0; padding:8px; white-space:pre-wrap; overflow-wrap:anywhere; background:var(--campo); font-family:var(--mono); }
  .peligro { color:var(--rojo); }
  summary { width:fit-content; max-width:100%; padding:4px 0; cursor:pointer; color:var(--txt2); }
  summary:focus-visible, input:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .adicionales { display:flex; flex-wrap:wrap; align-items:start; gap:12px; padding-bottom:8px; }
  .opcion { display:grid; justify-items:start; gap:4px; }
  form { display:grid; grid-template-columns:minmax(0, 22rem) auto; align-items:end; gap:6px 8px; }
  form label, form p { grid-column:1/-1; }
  input { min-width:0; width:100%; min-height:var(--h-control-g); padding:6px 8px; background:var(--campo); color:var(--txt); border:1px solid var(--linea2); border-radius:var(--r-control); font-family:var(--mono); }
  .resultado { padding:8px 12px; border-radius:var(--r-control); background:var(--okf); color:var(--ok); }
  .resultado.error { background:var(--rojof); color:var(--rojo); }
  @container ventana (max-width:520px) {
    form { width:100%; }
    form { grid-template-columns:minmax(0,1fr); }
    .adicionales { display:grid; justify-items:start; }
  }
</style>
