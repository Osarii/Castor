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
    <button class="control-vista fantasma" onclick={alVerCambios}>Ver cambios</button>
    {#key faseReintento.id}<ReintentarFase {objetivo} fase={faseReintento} botones={decision.reintento} />{/key}
  </section>
{:else if clave && accion && clave !== autorizada}
  <section class="aviso-decision" aria-label={pausado ? 'Proyecto en pausa' : 'Estado de la fase'}
    out:salida={{ vars: { escalaY: .15, opacidad: 0 }, dur: duraciones.control }}>
    <div class="motivo" role="status">
      {#if pausado}<strong>Proyecto en pausa</strong>
      {:else if decision}<strong>La fase {decision.numero} requiere atención</strong><p>{decision.porQue || decision.motivo}</p>{/if}
    </div>
    <button class="control-vista fantasma" onclick={alVerCambios}>Ver cambios</button>
    <button class="control-vista primaria-vista" use:relleno disabled={ocupado}
      onclick={ejecutar}><EtiquetaRodante>{ocupado ? 'Reanudando…' : accion.texto}</EtiquetaRodante></button>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </section>
{/if}
{#if confirmada}
  <div class="fase-confirmada">{#key confirmada}<Confirmacion marca={confirmada} mensaje="Reanudación confirmada" />{/key}</div>
{/if}

<style>
  .aviso-decision { display:flex; flex:none; flex-wrap:wrap; align-items:center; gap:6px 8px; inline-size:min(760px, 100% - 48px); margin:16px auto 0; transform-origin:top; }
  .motivo { flex:1 1 16rem; min-width:0; }
  .motivo strong { color:var(--hoy-rojo-texto); font-size:16px; font-weight:600; }
  .motivo p { margin:2px 0 0; color:var(--txt2); font-size:14px; line-height:1.45; overflow-wrap:anywhere; }
  .error { flex-basis:100%; margin:0; color:var(--hoy-rojo-texto); font-size:14px; }
  .fase-confirmada { display:flex; justify-content:flex-end; inline-size:min(760px, 100% - 48px); margin-inline:auto; }
</style>
