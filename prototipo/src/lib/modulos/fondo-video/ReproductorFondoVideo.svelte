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
  let listo = $state(false);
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
    const video = elemento;
    listo = false;
    if (!video || !url || !activo || pausa) { video?.pause(); return; }
    fallo = false;
    let vigente = true;
    let idFotograma: number | undefined;
    let idAnimacion: number | undefined;
    const solicitarFotograma = Reflect.get(video, 'requestVideoFrameCallback') as ((callback: () => void) => number) | undefined;
    const cancelarFotograma = Reflect.get(video, 'cancelVideoFrameCallback') as ((id: number) => void) | undefined;
    const mostrar = () => {
      if (vigente && video.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA && video.videoWidth > 0) listo = true;
    };
    void video.play().then(() => {
      if (!vigente) return;
      if (solicitarFotograma) idFotograma = solicitarFotograma.call(video, mostrar);
      else if (video.readyState >= HTMLMediaElement.HAVE_CURRENT_DATA) idAnimacion = requestAnimationFrame(mostrar);
      else video.addEventListener('loadeddata', mostrar, { once: true });
    }).catch(() => { if (vigente) { fallo = true; listo = false; } });
    return () => {
      vigente = false;
      video.removeEventListener('loadeddata', mostrar);
      if (idFotograma !== undefined) cancelarFotograma?.call(video, idFotograma);
      if (idAnimacion !== undefined) cancelAnimationFrame(idAnimacion);
      video.pause();
    };
  });
</script>

{#if videoFondo.activo && videoFondo.registro}
  <div class="fondo-video" style:background-image={`url("${videoFondo.posterUrl}")`} aria-hidden="true">
    <video bind:this={elemento} src={videoFondo.url} poster={videoFondo.posterUrl} muted loop playsinline preload="auto" onerror={() => { fallo = true; listo = false; }} class:oculto={fallo || pausado || !listo}></video>
  </div>
{/if}

<style>
  .fondo-video{position:absolute;inset:0;overflow:hidden;background-size:cover;background-position:center;background-repeat:no-repeat;pointer-events:none}
  video{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;opacity:1;transition:opacity .15s ease}.oculto{opacity:0}
  @media(prefers-reduced-motion:reduce){video{transition:none}}
</style>
