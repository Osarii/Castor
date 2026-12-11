<script lang="ts">
  import { cargarTareas } from '$lib/estado/tareas.svelte';
  import { servicioObjetivos, type ObjetivoPersistente, type TareaObjetivo } from '$lib/servicios/objetivos';
  import type { botonesReintento } from './presentacionFaseModelo';
  import { motivoLegible, falloTrazaLegible } from './textoHumanoModelo';

  let { objetivo, fase, botones, deshabilitado = false }: {
    objetivo: ObjetivoPersistente;
    fase: TareaObjetivo;
    botones: ReturnType<typeof botonesReintento>;
    deshabilitado?: boolean;
  } = $props();
  let ocupado = $state(false);
  let error = $state('');
  let conservarCandidato = $state(true);
  const hayIntento = $derived(Boolean(fase.checkpoint || fase.historial_misiones?.length));
  const limite = 'Se alcanzó el límite de intentos. Puedes autorizar un intento nuevo.';
  const esperaCuota = $derived(fase.motivo.startsWith('CEREBRO_CUPOS_ESPERA:') ? motivoLegible(fase.motivo) : '');

  async function ejecutar(accion: 'reanudar' | 'reintentar') {
    if (ocupado || deshabilitado) return;
    if (accion === 'reintentar') {
      const ampliar = fase.motivo.startsWith('Se agotó el presupuesto de invocaciones del proyecto.')
        ? ' Si el presupuesto sigue agotado, autorizas invocaciones adicionales para este intento.' : '';
      const inicio = hayIntento && conservarCandidato
        ? '¿Reintentar desde el trabajo guardado? Se recuperará el candidato sobre su base original. El nuevo intento puede usar cuota.'
        : '¿Iniciar un intento nuevo desde la base Git actual? Se eliminará la copia de trabajo anterior de la fase y su punto de control guardado. El nuevo intento puede usar cuota.';
      if (!window.confirm(inicio + ampliar)) return;
    }
    ocupado = true;
    error = '';
    try {
      if (accion === 'reanudar') await servicioObjetivos.reanudarFase(objetivo.id, fase.id);
      else await servicioObjetivos.reintentarFase(objetivo.id, fase.id, hayIntento && conservarCandidato);
      await cargarTareas(true);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="acciones" role="group" aria-label="Recuperar la fase" aria-busy={ocupado}>
  {#if hayIntento}
    <label class="detalle"><input type="checkbox" bind:checked={conservarCandidato} disabled={ocupado || deshabilitado} /> Reintentar desde el trabajo guardado</label>
  {/if}
  {#each botones as boton (boton.accion)}
    <button type="button" class="control-vista" class:primaria-vista={boton.principal}
      disabled={ocupado || deshabilitado || boton.deshabilitado}
      title={boton.deshabilitado ? limite : esperaCuota || (boton.accion === 'reanudar'
        ? 'Continúa desde el punto de control guardado.' : hayIntento && conservarCandidato
          ? 'Reintenta desde el trabajo guardado sobre su base original.' : 'Inicia desde cero sobre la base Git actual.')}
      onclick={() => void ejecutar(boton.accion)}>{boton.texto}</button>
  {/each}
  {#if botones[0]?.deshabilitado}<span class="detalle">{limite}</span>{/if}
  <span class="detalle">{botones.find(boton => boton.principal)?.accion === 'reanudar'
    ? 'Se recomienda reanudar para conservar el trabajo y continuar desde el punto guardado.'
    : hayIntento && conservarCandidato ? 'Se recuperará el trabajo del intento anterior. Si los parches están incompletos, se conservará el respaldo y se explicará la causa.'
      : 'El intento comenzará desde la base actual con una nueva autorización.'}</span>
  {#if error}<span class="detalle error" role="alert">{falloTrazaLegible(error)}</span>{/if}
</div>

<style>
  .acciones { display:flex; flex-wrap:wrap; align-items:center; gap:6px 8px; }
  .detalle { flex-basis:100%; color:var(--txt2); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .error { color:var(--rojo); }
</style>
