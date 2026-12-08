<script lang="ts">
  import { servicioObjetivos, type ObjetivoPersistente, type TareaObjetivo } from '$lib/servicios/objetivos';
  import { tick } from 'svelte';
  import { relleno } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion from '$lib/ui/Confirmacion.svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import ReauditarFase from './ReauditarFase.svelte';
  import type { presentarFase } from './presentacionFaseModelo';
  import { servicioCorridaDetenida } from './corridaDetenidaServicio';
  import { accionesPrincipales, type EjecutarAccion, type GestionFase, type ResultadoAccion } from './accionesFaseModelo';

  let { objetivo, tarea, gestion, ocupado, ejecutarAccion, resultado, decision, enRevision, alVerCambios, alActualizar, alErrorAuditoria, alRevisarIntegracion }: {
    objetivo: ObjetivoPersistente;
    tarea: TareaObjetivo;
    gestion?: GestionFase;
    ocupado: boolean;
    enRevision: boolean;
    ejecutarAccion: EjecutarAccion;
    resultado?: ResultadoAccion;
    decision: ReturnType<typeof presentarFase>;
    alVerCambios: () => void;
    alActualizar: () => void | Promise<void>;
    alErrorAuditoria: (error: string) => void;
    alRevisarIntegracion: () => void;
  } = $props();

  const accion = $derived(decision.accion);
  const principal = $derived(accion && accion !== 'cambios' && accion !== 'reauditar' && accion !== 'reanudar'
    ? accionesPrincipales[accion] : undefined);
  const detenida = $derived(decision.detenida);
  let base = $state('');
  let candidato = $state('');
  let confirmacion = $state<'continuar' | 'cancelar'>();
  let activar = $state<HTMLButtonElement>();
  let cancelar = $state<HTMLButtonElement>();
  let volver = $state<HTMLButtonElement>();
  const pideConfirmacion = $derived(confirmacion === 'continuar' && accion === 'continuar' && !decision.deshabilitada
    || confirmacion === 'cancelar' && decision.mas.includes('cancelar'));
  const idBase = $props.id();

  async function pedir(tipo: 'continuar' | 'cancelar') {
    confirmacion = tipo;
    await tick();
    volver?.focus();
  }

  async function cerrarConfirmacion(evento?: KeyboardEvent) {
    if (evento && evento.key !== 'Escape') return;
    evento?.preventDefault();
    evento?.stopPropagation();
    const eraCancelar = confirmacion === 'cancelar';
    confirmacion = undefined;
    await tick();
    (eraCancelar ? cancelar : activar)?.focus();
  }

  function confirmarAccion() {
    if (!pideConfirmacion || ocupado) return;
    const tipo = confirmacion;
    confirmacion = undefined;
    if (tipo === 'continuar') gestion?.alAprobarTarea(objetivo.id, tarea.id, 'boton:AccionesFase');
    else ejecutarAccion(() => servicioObjetivos.cancelarFase(objetivo.id, tarea.id), 'Fase cancelada.');
  }

  function hacerPrincipal() {
    switch (accion) {
      case 'continuar':
        if (objetivo.politica.permisos === 'completo') gestion?.alAprobarTarea(objetivo.id, tarea.id, 'boton:AccionesFase');
        else void pedir('continuar');
        break;
      case 'revisarRecuperacion': gestion?.alRevisarRecuperacion(objetivo.id, tarea.id); break;
      case 'recuperar': gestion?.alRecuperarUltima(objetivo.id, tarea.id); break;
      case 'revisarIntegracion': alRevisarIntegracion(); break;
    }
  }

  function reejecutar() {
    if (!window.confirm(`¿Reejecutar esta fase? Se descarta el trabajo de su rama, se ejecuta de nuevo sobre la base actual y consume cuota.`)) return;
    ejecutarAccion(() => servicioObjetivos.reejecutarFase(objetivo.id, tarea.id), 'Fase enviada a reejecutar.');
  }

  function ampliar() {
    if (!window.confirm('¿Permitir crear y modificar archivos en todo el proyecto? Git, secretos, enlaces y rutas externas siguen protegidos. La tarea seguirá en pausa y requerirá aprobación para ejecutar.')) return;
    ejecutarAccion(() => servicioObjetivos.ampliarAlcance(objetivo.id, tarea.id), 'Alcance ampliado a todo el proyecto.');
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
  <div class="controles">
    {#if pideConfirmacion}
      <p role="status">{confirmacion === 'continuar' ? 'Esta fase usará cuota de los agentes.' : 'Cancelar detendrá la fase en curso.'}</p>
      <button type="button" class="control-vista" bind:this={volver} onkeydown={cerrarConfirmacion} onclick={() => void cerrarConfirmacion()}>Volver</button>
      <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado} onkeydown={cerrarConfirmacion} onclick={confirmarAccion}>
        <EtiquetaRodante>{confirmacion === 'continuar' ? 'Confirmar inicio' : 'Confirmar cancelación'}</EtiquetaRodante>
      </button>
    {:else}
    {#if accion === 'reauditar'}
      <ReauditarFase objetivo={objetivo.id} fase={tarea} compacto {ocupado} {alActualizar} alError={alErrorAuditoria} />
    {:else if accion === 'reanudar'}
      <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado}
        title="Reanuda desde el punto de control y puede usar cuota."
        onclick={() => ejecutarAccion(() => servicioCorridaDetenida.reanudar(objetivo.id, tarea.id))}><EtiquetaRodante>Reanudar corrida</EtiquetaRodante></button>
    {:else if accion === 'cambios'}
      <button type="button" class="control-vista primaria-vista" use:relleno onclick={alVerCambios}>
        <EtiquetaRodante><Icono nombre="codigo" />Ver cambios</EtiquetaRodante>
      </button>
    {:else if accion === 'confirmarBase'}
      {@render formularioBase(true)}
    {:else if principal && !enRevision}
      <button type="button" class="control-vista primaria-vista" use:relleno title={principal.consecuencia || undefined} bind:this={activar}
        disabled={ocupado || decision.deshabilitada} data-comando-fase={accion === 'continuar' ? 'fase-aprobar' : undefined} onclick={hacerPrincipal}>
        <EtiquetaRodante>
          <Icono nombre={accion === 'continuar' || accion === 'recuperar' ? 'play' : 'escudo'} />
          {principal.texto}
        </EtiquetaRodante>
      </button>
    {/if}
    {#if decision.confirmarBase && accion !== 'confirmarBase'}
      {@render formularioBase(false)}
    {/if}
    {#if detenida && !objetivo.cancelado}
      <button type="button" class="control-vista peligro" disabled={ocupado}
        onclick={() => ejecutarAccion(() => servicioCorridaDetenida.cancelar(objetivo.id, tarea.id), 'Fase cancelada.')}>Cancelar corrida detenida</button>
    {/if}
    {#each decision.mas as secundaria (secundaria)}
      {#if secundaria === 'dividir'}
        <button type="button" class="control-vista" disabled={ocupado} onclick={() => gestion?.alAbrirDivision(objetivo.id, tarea.id, objetivo.revision_plan)}>
          <Icono nombre="nodo" />Dividir por archivos
        </button>
      {:else if secundaria === 'revertir'}
        <form onsubmit={(e) => { e.preventDefault(); gestion?.alPrepararReversion(objetivo.id, tarea.id, candidato); }}>
          <label for={`${idBase}-reversion`}>Commit candidato verificado (SHA de 40 caracteres)</label>
          <input id={`${idBase}-reversion`} type="text" pattern="[0-9a-fA-F]{40}" bind:value={candidato} disabled={ocupado} required />
          <button type="submit" class="control-vista" disabled={ocupado || !candidato}>Preparar reversión</button>
        </form>
      {:else if secundaria === 'descartar' && !detenida}
        <button type="button" class="control-vista peligro" disabled={ocupado || objetivo.cancelado}
          data-comando-fase="fase-descartar" onclick={() => gestion?.alDescartarTarea(objetivo.id, tarea.id)}>Descartar fase</button>
      {:else if secundaria === 'cancelar'}
        <button type="button" class="control-vista peligro" disabled={ocupado} bind:this={cancelar} onclick={() => void pedir('cancelar')}>Cancelar fase</button>
      {:else if secundaria === 'reejecutar'}
        <button type="button" class="control-vista" disabled={ocupado} onclick={reejecutar}>Reejecutar fase</button>
      {:else if secundaria === 'ampliar'}
        <button type="button" class="control-vista" disabled={ocupado} onclick={ampliar}>Permitir todo el proyecto</button>
      {/if}
    {/each}
    {/if}
  </div>
  {#if resultado}
    <p class="resultado" class:error={resultado.error} role={resultado.error ? 'alert' : 'status'}>
      {#if resultado.confirmacion}{#key resultado.confirmacion}<Confirmacion marca={resultado.confirmacion} />{/key}{/if}
      {resultado.error ? 'No se pudo completar la acción. Consulta Evidencia para ver el detalle.' : resultado.texto}
    </p>
  {/if}
</section>

<style>
  .decision { display:grid; gap:8px; min-width:0; overflow-wrap:anywhere; }
  .decision:has(.controles:empty):not(:has(.resultado)) { display:none; }
  .controles { display:flex; flex-wrap:wrap; align-items:center; gap:8px; }
  .controles:empty { display:none; }
  p { margin:0; }
  .control-vista { white-space:normal; text-align:start; }
  .peligro { color:var(--rojo); }
  input:focus-visible { outline:2px solid var(--focus-line); outline-offset:2px; }
  form { display:grid; grid-template-columns:minmax(0, 22rem) auto; align-items:end; gap:6px 8px; }
  form label { grid-column:1/-1; }
  input { min-width:0; width:100%; min-height:var(--h-control-g); padding:6px 8px; background:var(--campo); color:var(--txt); border:1px solid var(--linea2); border-radius:var(--r-control); font-family:var(--mono); }
  .resultado { padding:8px 12px; border-radius:var(--r-control); background:var(--okf); color:var(--ok); }
  .resultado.error { background:var(--rojof); color:var(--rojo); }
  @container ventana (max-width:520px) {
    form { width:100%; }
    form { grid-template-columns:minmax(0,1fr); }
  }
</style>
