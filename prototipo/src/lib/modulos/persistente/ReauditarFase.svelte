<script lang="ts">
  import { servicioObjetivos, type TareaObjetivo } from '$lib/servicios/objetivos';
  import { cargarTareas } from '$lib/estado/tareas.svelte';
  import { relleno } from '$lib/ui/movimiento';
  import { detalleAuditoria, pruebasDeAuditoriaConfirmadas, tituloAuditoriaIncompleta } from './auditoriaModelo';

  let { objetivo, fase, compacto = false, ocupado: ocupadoExterno = false, alActualizar, alError }: {
    objetivo: string;
    fase: TareaObjetivo;
    compacto?: boolean;
    ocupado?: boolean;
    alError?: (error: string) => void;
    alActualizar?: () => void | Promise<void>;
  } = $props();
  let ocupado = $state(false);
  let error = $state('');
  const detalle = $derived(detalleAuditoria(fase.motivo));

  async function auditar() {
    if (ocupado || ocupadoExterno) return;
    ocupado = true;
    error = '';
    alError?.('');
    try {
      await servicioObjetivos.volverAAuditar(objetivo, fase.id);
      await cargarTareas(true);
      await alActualizar?.();
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
      alError?.(error);
    } finally {
      ocupado = false;
    }
  }
</script>

<div class="auditoria" class:compacto>
  {#if !compacto}
    <div class="detalle">
      <strong>{tituloAuditoriaIncompleta(fase.motivo)}</strong>
      <small>Implementación terminada · {pruebasDeAuditoriaConfirmadas(fase.motivo) ? 'Pruebas OK' : 'Pruebas históricas sin confirmar'}</small>
      {#if detalle}<small>{detalle}</small>{/if}
    </div>
  {/if}
  <button type="button" class="control-vista primaria-vista" use:relleno
    title={alError ? undefined : detalle || tituloAuditoriaIncompleta(fase.motivo)} aria-busy={ocupado} aria-disabled={ocupado || ocupadoExterno}
    onclick={() => void auditar()}>{ocupado ? 'Auditando…' : 'Volver a auditar'}</button>
  {#if error}<small class="error" role="alert">{alError ? 'No se pudo auditar. Consulta Evidencia para ver el detalle.' : error}</small>{/if}
</div>

<style>
  .auditoria { display:flex; align-items:flex-start; gap:8px; flex-wrap:wrap; min-width:0; }
  .detalle { display:grid; gap:3px; flex:1 1 220px; }
  strong { color:var(--atn); font-size:var(--f-sec); }
  small { color:var(--txt2); font-size:var(--f-etiqueta); overflow-wrap:anywhere; }
  .error { flex-basis:100%; color:var(--rojo); }
  .compacto { gap:2px; }
  button { white-space:nowrap; }
</style>
