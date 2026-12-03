<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cerrarVideoFondo, iniciarVideoFondo, videoFondo } from './estado.svelte';
  import { pausarReproductor } from './modelo';
  import { getContext } from 'svelte';
  import { escritorio } from '$lib/shell/escritorio.svelte';
  const ventanaVisible = getContext<() => boolean>('quimera:ventana-visible') ?? (() => true);
  let documentoVisible = $state(true);
  let elemento = $state<HTMLVideoElement>();
  let fallo = $state(false);
  const minimizado = $derived(escritorio.trabajos.every(v => v.minimizada) && escritorio.paneles.every(p => p.minimizada));
  const pausado = $derived(pausarReproductor({ documentoVisible, ventanaVisible: ventanaVisible() && !minimizado, movimientoReducido: movimientoReducido() }));

  onMount(() => {
    void iniciarVideoFondo();
    const actualizar = () => documentoVisible = !document.hidden;
    actualizar(); document.addEventListener('visibilitychange', actualizar);
    return () => document.removeEventListener('visibilitychange', actualizar);
  });
  onDestroy(cerrarVideoFondo);

  $effect(() => {
    const url = videoFondo.url, activo = videoFondo.activo, pausa = pausado;
    if (!elemento || !url || !activo || pausa) { elemento?.pause(); return; }
    fallo = false;
    void elemento.play().catch(() => { fallo = true; });
  });
</script>

{#if videoFondo.activo && videoFondo.registro}
  <div class="fondo-video" style:background-image={`url("${videoFondo.posterUrl}")`} aria-hidden="true">
    <video bind:this={elemento} src={videoFondo.url} poster={videoFondo.posterUrl} muted loop playsinline preload="auto" onerror={() => fallo = true} class:oculto={fallo || pausado}></video>
  </div>
{/if}

<style>
  .fondo-video{position:absolute;inset:0;overflow:hidden;background-size:cover;background-position:center;background-repeat:no-repeat;pointer-events:none}
  video{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:1;transition:opacity .15s ease}.oculto{opacity:0}
  @media(prefers-reduced-motion:reduce){video{transition:none}}
</style>
