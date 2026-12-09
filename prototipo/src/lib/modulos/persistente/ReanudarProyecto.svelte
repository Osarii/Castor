<script lang="ts">
  import { cargarTareas } from '$lib/estado/tareas.svelte';
  import { servicioObjetivos, type ObjetivoPersistente } from '$lib/servicios/objetivos';
  import { relleno } from '$lib/ui/movimiento';
  import { accionReanudarProyecto } from './modelo';

  let { objetivo, deshabilitado = false }: { objetivo: ObjetivoPersistente; deshabilitado?: boolean } = $props();
  const accion = $derived(accionReanudarProyecto(objetivo, servicioObjetivos.continuar));
  let ocupado = $state(false);
  let error = $state('');

  async function reanudar() {
    if (!accion || ocupado) return;
    ocupado = true;
    error = '';
    try {
      await accion.ejecutar();
      await cargarTareas(true);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      ocupado = false;
    }
  }
</script>

{#if accion || error}
  {#if accion}
    <button type="button" class="control-vista primaria-vista" use:relleno disabled={ocupado || deshabilitado}
      onclick={reanudar}>{ocupado ? 'Reanudando…' : accion.texto}</button>
  {/if}
  {#if error}<span role="alert">{error}</span>{/if}
{/if}
