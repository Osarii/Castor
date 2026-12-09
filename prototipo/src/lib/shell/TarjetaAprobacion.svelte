<script lang="ts">
  import { cargarTareas } from '$lib/estado';
  import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { duraciones, relleno, salida } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import { accionAvisoChat, type decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
  import { servicioCorridaDetenida } from '$lib/modulos/persistente/corridaDetenidaServicio';
  import ReintentarFase from '$lib/modulos/persistente/ReintentarFase.svelte';

  let { objetivo, decision, alVerCambios, alRevisar }: {
    objetivo: ObjetivoPersistente;
    decision: ReturnType<typeof decisionTarea>;
    alVerCambios: (evento: MouseEvent) => void;
    alRevisar: (fase: string) => void;
  } = $props();
  let ocupado = $state(false);
  let error = $state('');
  let autorizada = $state('');
  let confirmada = $state.raw<MarcaConfirmacion>();
  const idObjetivo = $derived(objetivo.id);
  $effect(() => { void idObjetivo; confirmada = undefined; });

  const pausado = $derived(objetivo.pausado && !objetivo.cancelado && !objetivo.vencido);
  const faseReintento = $derived(decision?.reintento.length ? objetivo.tareas.find(f => f.id === decision?.id) : undefined);
  const clave = $derived(pausado ? `pausa:${objetivo.id}` : decision?.clave);
  const accion = $derived(accionAvisoChat(objetivo, decision, {
    continuar: servicioObjetivos.continuar,
    fase: servicioCorridaDetenida.reanudar,
    aprobar: servicioObjetivos.aprobarTarea,
    revisar: alRevisar,
  }));

  async function ejecutar() {
    if (!accion || !clave || ocupado || autorizada === clave) return;
    if (!pausado && decision?.accion === 'revisar') { accion.ejecutar(); return; }
    const actual = accion;
    const objetivoId = objetivo.id;
    const iniciada = clave;
    ocupado = true;
    error = '';
    try {
      await actual.ejecutar();
      if (objetivo.id === objetivoId) {
        confirmada = marcarConfirmacion();
        autorizada = iniciada;
      }
      await cargarTareas(true);
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }

  $effect(() => {
    if (clave !== autorizada) autorizada = '';
  });
</script>

{#if faseReintento && decision}
  <section class="aviso-decision" aria-label="Estado de la fase">
    <div class="motivo" role="status">
      <strong>La fase {decision.numero} requiere atención</strong><p>{decision.porQue || decision.motivo}</p>
    </div>
    <button class="control-vista ver" onclick={alVerCambios}>Ver cambios</button>
    {#key faseReintento.id}<ReintentarFase {objetivo} fase={faseReintento} botones={decision.reintento} />{/key}
  </section>
{:else if clave && accion && clave !== autorizada}
  <section class="aviso-decision" aria-label={pausado ? 'Proyecto en pausa' : 'Estado de la fase'}
    out:salida={{ vars: { escalaY: .15, opacidad: 0 }, dur: duraciones.control }}>
    <div class="motivo" role="status">
      {#if pausado}<strong>Proyecto en pausa</strong>
      {:else if decision}<strong>La fase {decision.numero} requiere atención</strong><p>{decision.porQue || decision.motivo}</p>{/if}
    </div>
    <button class="control-vista ver" onclick={alVerCambios}>Ver cambios</button>
    <button class="control-vista primaria-vista" use:relleno disabled={ocupado}
      onclick={ejecutar}><EtiquetaRodante>{ocupado ? 'Reanudando…' : accion.texto}</EtiquetaRodante></button>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </section>
{/if}
{#if confirmada}
  <div class="fase-confirmada">{#key confirmada}<Confirmacion marca={confirmada} mensaje="Reanudación confirmada" />{/key}</div>
{/if}

<style>
  .aviso-decision { display:flex; flex:none; flex-wrap:wrap; align-items:center; gap:4px 8px; padding:8px 12px; border-bottom:1px solid var(--borde-vista); background:var(--lateral-vista); transform-origin:top; }
  .motivo { display:flex; flex:1 1 14rem; align-items:baseline; gap:4px 10px; flex-wrap:wrap; min-width:0; }
  .motivo strong { display:inline-flex; align-items:center; gap:8px; }
  .motivo strong::before { content:''; flex:none; width:7px; height:7px; border-radius:50%; background:var(--rojo); }
  .motivo p { margin:0; color:var(--txt2); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .ver { border:1px solid var(--borde-vista); }
  .error { flex-basis:100%; margin:0; color:var(--rojo); }
  .fase-confirmada { display:flex; justify-content:flex-end; padding-inline:12px; }
</style>
