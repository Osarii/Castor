<script lang="ts">
  import { cargarTareas, type TareaVisible } from '$lib/estado';
  import { servicioObjetivos } from '$lib/servicios/objetivos';

  let { tarea, accion }: { tarea: TareaVisible; accion: 'Reanudar' | 'Descartar' } = $props();
  let proceso = $state(false);
  let error = $state('');

  async function ejecutar() {
    if (proceso) return;
    if (accion === 'Descartar' && !window.confirm(`¿Deseas descartar «${tarea.titulo}»? Las fases pendientes se cancelarán y se conservará el historial.`)) return;
    proceso = true;
    error = '';
    try {
      if (accion === 'Descartar') await servicioObjetivos.cancelar(tarea.id);
      else await servicioObjetivos.continuar(tarea.id, true);
      await cargarTareas(true);
    } catch (e) { error = e instanceof Error ? e.message : String(e); }
    finally { proceso = false; }
  }
</script>

<button class="control-vista" disabled={proceso} onclick={ejecutar}>{accion}</button>
{#if error}<small class="seleccionable" role="alert">{error}</small>{/if}
