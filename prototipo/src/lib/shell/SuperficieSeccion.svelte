<script lang="ts">
  import { setContext, untrack, type Snippet } from 'svelte';
  import { desde, duraciones } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

  let { visible, animar, children, cabecera, titulo, ruta }: {
    visible: boolean; animar: () => boolean; children: Snippet; cabecera?: HTMLElement; titulo?: string; ruta?: Snippet;
  } = $props();
  let superficie: HTMLElement;
  setContext('quimera:seccion-visible', () => visible);
  setContext('quimera:movimiento-de-entrada', () => false);
  setContext('quimera:cabecera-seccion', () => visible && cabecera && titulo ? { destino: cabecera, titulo, ruta } : undefined);

  $effect(() => {
    if (!visible || !untrack(animar) || movimientoReducido()) return;
    superficie.dataset.seccionEnMovimiento = '';
    const movimiento = desde(superficie, { y: 10, opacidad: 0 }, { dur: duraciones.control });
    let vigente = true;
    const terminar = () => { if (vigente) delete superficie.dataset.seccionEnMovimiento; };
    void movimiento.terminado.then(terminar);
    return () => { terminar(); vigente = false; movimiento.matar(); };
  });
</script>

<div class="superficie-seccion" bind:this={superficie} hidden={!visible}>{@render children()}</div>

<style>
  .superficie-seccion { height:100%; min-width:0; min-height:0; overflow:hidden; }
  .superficie-seccion[hidden] { display:none; }
</style>
