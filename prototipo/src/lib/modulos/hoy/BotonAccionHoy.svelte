<script lang="ts">
  import { cargarTareas } from '$lib/estado';
  import { textoHumano } from '$lib/modulos/persistente/textoHumanoModelo';
  import { servicioObjetivos } from '$lib/servicios/objetivos';
  import type { AccionPosibleHoy } from '$lib/servicios/planVivo';
  import { etiquetaAccion, notaCuota } from './portadaHoyModelo';

  let { objetivo, accion, clase, describe }: {
    objetivo: string;
    accion: AccionPosibleHoy;
    clase: string;
    /** Id de la nota que ya explica el gasto junto al botón. */
    describe?: string;
  } = $props();
  let ocupado = $state(false);
  let error = $state('');
  const enMarcha = $derived(accion.accion === 'volver_a_auditar' ? 'Auditando…' : accion.accion === 'pausar' ? 'Pausando…' : 'Continuando…');
  const ayuda = $derived(accion.accion === 'pausar' ? 'La fase en curso termina. No empieza la siguiente.' : notaCuota(accion));

  /** El clic es la autorización que pide el motor; cada acción se envía con ella solo desde acá. */
  async function ejecutar() {
    if (ocupado) return;
    ocupado = true;
    error = '';
    try {
      if (accion.accion === 'pausar') await servicioObjetivos.pausar(objetivo);
      else if (accion.accion === 'volver_a_auditar' && accion.fase) await servicioObjetivos.volverAAuditar(objetivo, accion.fase);
      else if (accion.accion === 'continuar' && accion.fase) await servicioObjetivos.reintentarFase(objetivo, accion.fase);
      else if (accion.accion === 'continuar') await servicioObjetivos.continuar(objetivo, true);
      await cargarTareas(true);
    } catch (e) { error = textoHumano(e instanceof Error ? e.message : String(e)).mensaje; }
    finally { ocupado = false; }
  }
</script>

<button type="button" class={clase} disabled={ocupado} aria-busy={ocupado} title={describe ? undefined : ayuda} aria-describedby={describe} onclick={ejecutar}>
  {ocupado ? enMarcha : etiquetaAccion(accion)}
</button>
{#if error}<small class="error seleccionable" role="alert">{error}</small>{/if}

<style>
  .error { flex-basis:100%; color:inherit; font-size:13px; overflow-wrap:anywhere; }
</style>
