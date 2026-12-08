<script lang="ts">
  import { bucleLineal } from './movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

  let { estado, animar = true }: { estado?: string; animar?: boolean } = $props();
  let punto: HTMLElement;
  $effect(() => {
    if (estado !== 'Trabajando' || !animar || movimientoReducido()) return;
    const ciclo = bucleLineal(punto, [
      { offset: 0, opacity: 1, transform: 'scale(1)' },
      { offset: .5, opacity: .54, transform: 'scale(.84)' },
      { offset: 1, opacity: 1, transform: 'scale(1)' },
    ], 2.8);
    const visibilidad = () => { if (document.hidden) ciclo?.pause(); else ciclo?.play(); };
    document.addEventListener('visibilitychange', visibilidad);
    visibilidad();
    return () => { ciclo?.cancel(); document.removeEventListener('visibilitychange', visibilidad); };
  });
</script>

<span bind:this={punto} aria-hidden="true" class:trabaja={estado === 'Trabajando'}
  class:atencion={['Requiere atención', 'Sin sesión', 'Falta llave'].includes(estado ?? '')}></span>

<style>
  span { display:inline-block; width:7px; height:7px; margin-inline:4px 3px; border-radius:50%; flex:none; background:var(--txt3); }
  .trabaja { background:var(--ok); }
  .atencion { background:var(--atn); }
</style>
