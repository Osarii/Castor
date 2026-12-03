<script module lang="ts">
  import { servicioObjetivos, type ObjetivoPersistente, type TareaObjetivo } from '$lib/servicios/objetivos';
  import type { EjecutarAccion } from './accionesFaseModelo';

  export function confirmarCancelacionFase(objetivoId: string, faseId: string, ejecutar: EjecutarAccion) {
    if (!window.confirm(`¿Cancelar la fase en curso «${faseId}»?`)) return;
    ejecutar(() => servicioObjetivos.cancelarFase(objetivoId, faseId), 'Fase cancelada.');
  }
</script>

<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { plegable, suave } from '$lib/ui/transicion';
  import { accionesPrincipales, decidirAccionesFase, type GestionFase, type ResultadoAccion } from './accionesFaseModelo';

  let { objetivo, tarea, gestion, ocupado, ejecutarAccion, resultado, alVerCambios, alVerActividad, alCerrarRevision }: {
    objetivo: ObjetivoPersistente;
    tarea: TareaObjetivo;
    gestion?: GestionFase;
    ocupado: boolean;
    ejecutarAccion: EjecutarAccion;
    resultado?: ResultadoAccion;
    alVerCambios?: () => void;
    alVerActividad: () => void;
    alCerrarRevision: () => void;
  } = $props();

  const decision = $derived(decidirAccionesFase(objetivo, tarea, !!gestion));
  const principal = $derived(decision.principal && accionesPrincipales[decision.principal]);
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
    <button type="submit" class="b" class:primario={esPrincipal} disabled={ocupado || objetivo.vencido || !base}>
      {accionesPrincipales.confirmarBase.texto}
    </button>
  </form>
{/snippet}

<section class="decision" aria-label="Decisiones de la fase">
  <p class="motivo">{decision.motivo}</p>
  {#if decision.informe}
    <p class="informe"><strong>Último informe</strong> {decision.informe}</p>
  {/if}

  {#if principal}
    {#if decision.principal === 'confirmarBase'}
      {@render formularioBase(true)}
    {:else}
      <button type="button" class="b primario" disabled={decision.principal !== 'actividad' && (ocupado || decision.deshabilitada)} onclick={hacerPrincipal}>
        <Icono nombre={decision.principal === 'continuar' || decision.principal === 'recuperar' ? 'play' : decision.principal === 'actividad' ? 'reloj' : 'escudo'} />
        {principal.texto}
      </button>
    {/if}
    {#if principal.consecuencia}<p class="consecuencia">{principal.consecuencia}</p>{/if}
  {/if}

  {#if decision.confirmarBase && decision.principal !== 'confirmarBase'}
    {@render formularioBase(false)}
  {/if}
  {#if alVerCambios}
    <button type="button" class="b" onclick={alVerCambios}><Icono nombre="ordenar" />Ver cambios</button>
  {/if}
  {#if decision.mas.length}
    <details use:plegable>
      <summary>Más acciones de la fase</summary>
      <div class="adicionales">
        {#each decision.mas as accion (accion)}
          {#if accion === 'dividir'}
            <button type="button" class="b" disabled={ocupado} onclick={() => gestion?.alAbrirDivision(objetivo.id, tarea.id, objetivo.revision_plan)}>
              <Icono nombre="nodo" />Dividir por archivos
            </button>
          {:else if accion === 'revertir'}
            <form onsubmit={(e) => { e.preventDefault(); gestion?.alPrepararReversion(objetivo.id, tarea.id, candidato); }}>
              <label for={`${idBase}-reversion`}>Commit candidato verificado (SHA de 40 caracteres)</label>
              <input id={`${idBase}-reversion`} type="text" pattern="[0-9a-fA-F]{40}" bind:value={candidato} disabled={ocupado} required />
              <button type="submit" class="b" disabled={ocupado || !candidato}>Preparar reversión</button>
              <p>Prepara un candidato para revisar antes de aplicar la reversión.</p>
            </form>
          {:else if accion === 'descartar'}
            <div class="opcion">
              <button type="button" class="b peligro" disabled={ocupado || objetivo.cancelado} onclick={() => gestion?.alDescartarTarea(objetivo.id, tarea.id)}>Descartar fase</button>
              <p>Se conserva el historial de la fase.</p>
            </div>
          {:else if accion === 'cancelar'}
            <button type="button" class="b peligro" disabled={ocupado} onclick={cancelar}>Cancelar fase</button>
          {:else if accion === 'reejecutar'}
            <button type="button" class="b" disabled={ocupado} onclick={reejecutar}>Reejecutar fase</button>
          {:else if accion === 'ampliar'}
            <button type="button" class="b" disabled={ocupado} onclick={ampliar}>Permitir todo el proyecto</button>
          {/if}
        {/each}
      </div>
    </details>
  {/if}
  {#if resultado}
    <p in:suave class="resultado" class:error={resultado.error} role={resultado.error ? 'alert' : 'status'}>{resultado.texto}</p>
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
  .informe, .consecuencia, .adicionales p { color:var(--txt2); }
  .b { max-width:100%; white-space:normal; text-align:start; padding-block:6px; }
  details { width:100%; border-top:1px solid var(--linea); }
  summary { width:fit-content; max-width:100%; padding:8px 0; cursor:pointer; }
  summary:focus-visible, input:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  .adicionales { display:flex; flex-wrap:wrap; align-items:start; gap:12px; padding-bottom:8px; }
  .opcion { display:grid; justify-items:start; gap:4px; }
  form { display:grid; grid-template-columns:minmax(0, 22rem) auto; align-items:end; gap:6px 8px; }
  form label, form p { grid-column:1/-1; }
  input { min-width:0; width:100%; min-height:var(--h-control-g); padding:6px 8px; background:var(--campo); color:var(--txt); border:1px solid var(--linea2); border-radius:var(--r-control); font-family:var(--mono); }
  .resultado { padding:8px 12px; border-radius:var(--r-control); background:var(--okf); color:var(--ok); }
  .resultado.error { background:var(--rojof); color:var(--rojo); }
  @container ventana (max-width:520px) {
    .decision > .primario, form { width:100%; }
    form { grid-template-columns:minmax(0,1fr); }
    .adicionales { display:grid; justify-items:start; }
  }
</style>
