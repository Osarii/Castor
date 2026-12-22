<script lang="ts">
  import { untrack } from 'svelte';
  import type { TareaVisible } from '$lib/estado/tareas.svelte';
  import { usarCuaderno } from './cuadernoProyecto.svelte';
  import VistaTableroIAs from './VistaTableroIAs.svelte';

  let { proyecto, tareas, nuevaTarea, abrir }: {
    proyecto: string; tareas: TareaVisible[]; nuevaTarea: (criterio: string) => void;
    abrir: (objetivo: string, fase: string, evento: MouseEvent) => void;
  } = $props();
  const cuaderno = usarCuaderno(untrack(() => proyecto));
</script>

<VistaTableroIAs proyectoId={proyecto} {tareas} manuales={cuaderno.preferencias.manuales} decisiones={cuaderno.preferencias.propuestasResueltas}
  error={cuaderno.error ? 'No se pudieron guardar los cambios en este equipo.' : ''}
  guardarManuales={cuaderno.guardarManuales} resolver={cuaderno.resolver} {nuevaTarea} {abrir} />
