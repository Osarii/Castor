<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import { plegable } from '$lib/ui/transicion';
  import { MAX_FIJADOS } from '$lib/shell/navegacionModelo';
  import { fijarProyecto, preferenciasNavegacion } from '$lib/shell/preferenciasNavegacion.svelte';
  import { irSeccion } from '$lib/estado/navegacion.svelte';

  let { id, nombre }: { id: string; nombre: string } = $props();
  const fijado = $derived(preferenciasNavegacion.fijados.includes(id));
  const lleno = $derived(!fijado && preferenciasNavegacion.fijados.length >= MAX_FIJADOS);
</script>

<details class="popover-vista" use:plegable={{ popover: true }}>
  <summary class="control-vista icono-vista" data-opciones-proyecto aria-label={`Opciones de ${nombre}`} title={`Opciones de ${nombre}`}><Icono nombre="ordenar" /></summary>
  <div class="contenido-popover-vista">
    <button class="control-vista" data-cierra-popover onclick={() => irSeccion('automatizaciones', id)}>Abrir automatizaciones</button>
    <button class="control-vista" data-cierra-popover disabled={lleno} onclick={() => fijarProyecto(id)}>{fijado ? 'Quitar de Fijados' : 'Fijar proyecto'}</button>
    {#if lleno}<p class="estado-escritorio">Puedes fijar hasta cinco proyectos.</p>{/if}
  </div>
</details>
