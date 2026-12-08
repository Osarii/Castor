<script lang="ts">
  import { cargarTareas } from '$lib/estado';
  import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { duraciones, relleno, salida } from '$lib/ui/movimiento';
  import EtiquetaRodante from '$lib/ui/botones/EtiquetaRodante.svelte';
  import Confirmacion, { marcarConfirmacion, type MarcaConfirmacion } from '$lib/ui/Confirmacion.svelte';
  import type { decisionTarea } from '$lib/modulos/proyecto/tareaInterior';
  import { servicioCorridaDetenida } from '$lib/modulos/persistente/corridaDetenidaServicio';

  let { objetivo, decision, alVerCambios, alRevisar }: {
    objetivo: ObjetivoPersistente;
    decision: ReturnType<typeof decisionTarea>;
    alVerCambios: (evento: MouseEvent) => void;
    alRevisar: (fase: string, evento: MouseEvent) => void;
  } = $props();
  let ocupado = $state(false);
  let error = $state('');
  let autorizada = $state('');
  let confirmada = $state.raw<MarcaConfirmacion>();
  const idObjetivo = $derived(objetivo.id);
  $effect(() => { void idObjetivo; confirmada = undefined; });

  async function continuar(evento: MouseEvent) {
    if (!decision || ocupado || autorizada === decision.clave) return;
    const { id, accion, clave } = decision;
    const objetivoId = objetivo.id;
    if (accion === 'revisar') { alRevisar(id, evento); return; }
    if (accion === 'aprobar' && objetivo.politica.permisos !== 'completo' && !window.confirm('Esta fase usará cuota de los agentes. ¿Continuar?')) return;
    ocupado = true;
    error = '';
    try {
      if (accion === 'reanudar') await servicioCorridaDetenida.reanudar(objetivoId, id);
      else await servicioObjetivos.aprobarTarea(objetivoId, id, 'boton:TarjetaAprobacion');
      if (objetivo.id === objetivoId) {
        confirmada = marcarConfirmacion();
        autorizada = clave;
      }
      await cargarTareas(true);
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { ocupado = false; }
  }

  $effect(() => {
    if (decision?.clave !== autorizada) autorizada = '';
  });
</script>

{#if decision && decision.clave !== autorizada}
  <section class="aviso-decision" aria-label="Decisión de la fase"
    out:salida={{ vars: { escalaY: .15, opacidad: 0 }, dur: duraciones.control }}>
    <div class="motivo" role="status">
      <strong>La fase {decision.numero} espera tu decisión</strong>
      <p>{decision.motivo}</p>
    </div>
    <button class="control-vista ver" onclick={alVerCambios}>Ver cambios</button>
    <button class="control-vista primaria-vista" use:relleno disabled={ocupado}
      title={decision.accion === 'revisar' ? 'Abre la fase para revisar la decisión pendiente.' : 'Continuar puede iniciar agentes y usar cuota.'}
      onclick={(evento) => void continuar(evento)}><EtiquetaRodante>{ocupado ? 'Continuando…' : 'Continuar'}</EtiquetaRodante></button>
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  </section>
{/if}
{#if confirmada}
  <div class="fase-confirmada">{#key confirmada}<Confirmacion marca={confirmada} mensaje="Continuación de la fase confirmada" />{/key}</div>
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
