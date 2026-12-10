<script lang="ts">
  import { onDestroy } from 'svelte';
  import Orbe from '$lib/ui/orbe/Orbe.svelte';
  import type { EstadoOrbe } from '$lib/ui/orbe/orbeModelo';
  import { aparecer, bucleLineal } from '$lib/ui/movimiento';

  let {
    activo,
    validandoSesion = false,
    orbe,
    retraso = 300,
    minimo = 400,
  }: {
    activo: boolean;
    validandoSesion?: boolean;
    orbe: EstadoOrbe;
    retraso?: number;
    minimo?: number;
  } = $props();

  let visible = $state(false);
  let mostradoEn = 0;
  let temporizador: number | undefined;
  let etiquetaEl = $state<HTMLSpanElement>();
  let brilloAnimacion: Animation | undefined;

  const etiqueta = $derived(validandoSesion ? 'Comprobando sesión…' : 'Pensando…');

  $effect(() => {
    window.clearTimeout(temporizador);
    if (activo && !visible) {
      temporizador = window.setTimeout(() => {
        mostradoEn = Date.now();
        visible = true;
      }, retraso);
      return;
    }
    if (!activo && visible) {
      const restante = minimo - (Date.now() - mostradoEn);
      if (restante <= 0) {
        visible = false;
      } else {
        temporizador = window.setTimeout(() => { visible = false; }, restante);
      }
    }
  });

  $effect(() => {
    brilloAnimacion?.cancel();
    brilloAnimacion = undefined;
    if (!visible || !etiquetaEl) return;
    brilloAnimacion = bucleLineal(
      etiquetaEl,
      [
        { offset: 0, opacity: 0.45 },
        { offset: 0.5, opacity: 1 },
        { offset: 1, opacity: 0.45 },
      ],
      1.6,
    );
    return () => {
      brilloAnimacion?.cancel();
      brilloAnimacion = undefined;
    };
  });

  onDestroy(() => {
    window.clearTimeout(temporizador);
    brilloAnimacion?.cancel();
  });
</script>

<div class="indicador-pensando" class:oculto={!visible} role="status" aria-live="polite">
  {#if visible}
    <div class="contenido-pensando" use:aparecer={{ vars: { opacidad: 0 }, dur: 0.14, fundirReducido: true }}>
      <Orbe estado={orbe} tamano={20} decorativo />
      <span class="texto-pensando" bind:this={etiquetaEl}>{etiqueta}</span>
    </div>
  {/if}
</div>

<style>
  .indicador-pensando {
    min-height: 24px;
    display: flex;
    align-items: center;
  }

  .indicador-pensando.oculto {
    position: absolute;
    width: 1px;
    height: 1px;
    min-height: 0;
    margin: -1px;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .contenido-pensando {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--txt2);
    font-size: var(--f-sec);
    -webkit-user-select: none;
    user-select: none;
  }

  .texto-pensando {
    color: var(--txt2);
  }
</style>
