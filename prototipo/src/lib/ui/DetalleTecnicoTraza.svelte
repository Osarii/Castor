<script lang="ts">
  import { resumenPruebas } from '$lib/modulos/persistente/hechosActividadModelo';
  let { salida }: { comando?: string; salida?: string; crudo?: string } = $props();
  const resumen = $derived(resumenPruebas(salida ?? ''));
</script>

{#if resumen}<p>{resumen}</p>{/if}
