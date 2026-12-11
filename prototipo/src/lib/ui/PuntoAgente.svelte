<script lang="ts">
  import { getContext } from 'svelte';
  import { MediaQuery } from 'svelte/reactivity';
  import { familiaDeEstado, colorEstado } from './estadoColorModelo';
  import { bucleLineal } from './movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';

  let { estado, animar = true }: { estado?: string; animar?: boolean } = $props();
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
  const reducido = new MediaQuery('(prefers-reduced-motion: reduce)');
  let punto: HTMLElement;
  $effect(() => {
    if (familiaDeEstado(estado ?? '') !== 'activo' || !animar || !visible() || reducido.current || movimientoReducido()) return;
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

<span bind:this={punto} aria-hidden="true" style:background={colorEstado(estado ?? '')}></span>

<style>
  span { display:inline-block; width:7px; height:7px; margin-inline:4px 3px; border-radius:50%; flex:none; background:var(--txt3); }
</style>
