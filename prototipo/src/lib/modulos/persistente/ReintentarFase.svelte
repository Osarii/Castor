<script lang="ts">
  import AjusteProximoIntento from './AjusteProximoIntento.svelte';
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
  const limite = 'Se alcanzó el límite de intentos. Puedes autorizar un intento nuevo.';
  const esperaCuota = $derived(fase.motivo.startsWith('CEREBRO_CUPOS_ESPERA:') ? motivoLegible(fase.motivo) : '');

  async function ejecutar(accion: 'reanudar' | 'reintentar' | 'desdeCero') {
    if (ocupado || deshabilitado) return;
    if (accion === 'desdeCero' && !window.confirm('¿Empezar de cero? Se descartará el trabajo guardado de esta fase y el próximo intento partirá de la base actual.')) return;
    ocupado = true;
    error = '';
    try {
      await servicioObjetivos.reintentarFase(objetivo.id, fase.id, accion !== 'desdeCero');
      await cargarTareas(true);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="acciones" role="group" aria-label="Recuperar la fase" aria-busy={ocupado}>
  {#if fase.checkpoint}<span class="detalle">Sigue desde el intento {fase.intentos} · {fase.checkpoint.archivos_tocados?.length ?? 0} archivos</span>{/if}
  {#each botones as boton (boton.accion)}
    <button type="button" class="control-vista" class:primaria-vista={boton.principal}
      disabled={ocupado || deshabilitado || boton.deshabilitado}
      title={boton.accion === 'desdeCero' ? 'Descarta el trabajo guardado después de confirmar.' : esperaCuota || 'Continúa desde el último trabajo guardado. El intento puede usar cuota.'}
      onclick={() => void ejecutar(boton.accion)}>{boton.texto}</button>
  {/each}
  {#if botones[0]?.deshabilitado}<span class="detalle">{limite}</span>{/if}
  {#if error}<span class="detalle error" role="alert">{falloTrazaLegible(error)}</span>{/if}
</div>

<AjusteProximoIntento objetivo={objetivo.id} fase={fase.id} reintento deshabilitado={ocupado || deshabilitado} />

<style>
  .acciones { display:flex; flex-wrap:wrap; align-items:center; gap:6px 8px; }
  .detalle { flex-basis:100%; color:var(--txt2); font-size:var(--f-sec); overflow-wrap:anywhere; }
  .error { color:var(--rojo); }
</style>
