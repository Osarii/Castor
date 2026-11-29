<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { onDestroy, onMount } from 'svelte';

  let {
    onterminar,
  }: {
    onterminar?: (duracionSeg: number) => void;
  } = $props();

  const NUM_BARRAS = 32;
  let alturas = $state<number[]>(Array(NUM_BARRAS).fill(4));
  let grabando = $state(false);
  let segundos = $state(0);
  let mensaje = $state('Toca el botón para grabar');

  let stream: MediaStream | null = null;
  let recorder: MediaRecorder | null = null;
  let audioCtx: AudioContext | null = null;
  let analyser: AnalyserNode | null = null;
  let rafId = 0;
  let relojTimer = 0;

  const tiempoTexto = $derived(
    `${String(Math.floor(segundos / 60)).padStart(2, '0')}:${String(segundos % 60).padStart(2, '0')}`
  );

  function reposo() {
    alturas = Array(NUM_BARRAS).fill(4);
  }

  function limpiarRecursos() {
    if (relojTimer) { clearInterval(relojTimer); relojTimer = 0; }
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    if (recorder && recorder.state !== 'inactive') {
      try { recorder.stop(); } catch { /* sin acción */ }
    }
    recorder = null;
    if (stream) {
      stream.getTracks().forEach((t) => t.stop());
      stream = null;
    }
    if (audioCtx) {
      audioCtx.close().catch(() => {});
      audioCtx = null;
    }
    analyser = null;
  }

  function iniciarReloj() {
    const inicio = Date.now();
    segundos = 0;
    relojTimer = window.setInterval(() => {
      segundos = Math.floor((Date.now() - inicio) / 1000);
    }, 250);
  }

  function bucleFrecuencia() {
    if (!analyser) return;
    const datos = new Uint8Array(analyser.frequencyBinCount);
    const paso = () => {
      if (!analyser) return;
      if (document.hidden) { rafId = 0; return; }
      if (movimientoReducido()) {
        if (alturas.some(altura => altura !== 4)) reposo();
        rafId = requestAnimationFrame(paso);
        return;
      }
      analyser.getByteFrequencyData(datos);
      alturas = Array.from({ length: NUM_BARRAS }, (_, i) => {
        const idx = Math.floor((i * datos.length) / NUM_BARRAS / 2);
        return Math.max(4, Math.round((datos[idx] / 255) * 52));
      });
      rafId = requestAnimationFrame(paso);
    };
    paso();
  }

  onMount(() => {
    const alCambiarVisibilidad = () => {
      if (document.hidden) { cancelAnimationFrame(rafId); rafId = 0; }
      else if (analyser && !rafId) bucleFrecuencia();
    };
    document.addEventListener('visibilitychange', alCambiarVisibilidad);
    return () => document.removeEventListener('visibilitychange', alCambiarVisibilidad);
  });

  function sinMicrofono(texto: string) {
    limpiarRecursos();
    grabando = false;
    reposo();
    mensaje = texto;
  }

  function detener() {
    const duracion = segundos;
    limpiarRecursos();
    grabando = false;
    reposo();
    mensaje = 'Audio listo. Puedes continuar al resumen.';
    onterminar?.(duracion);
  }

  async function alternar() {
    if (grabando) {
      detener();
      return;
    }
    if (!navigator.mediaDevices?.getUserMedia) {
      sinMicrofono('Este equipo no permite grabar audio aquí.');
      return;
    }
    try {
      stream = await navigator.mediaDevices.getUserMedia({ audio: true });
      if (typeof MediaRecorder !== 'undefined') {
        recorder = new MediaRecorder(stream);
        recorder.start();
      }
      audioCtx = new AudioContext();
      analyser = audioCtx.createAnalyser();
      analyser.fftSize = 256;
      audioCtx.createMediaStreamSource(stream).connect(analyser);
        grabando = true;
      mensaje = 'Grabando… toca para terminar';
      iniciarReloj();
      bucleFrecuencia();
    } catch {
      sinMicrofono('No hay permiso para usar el micrófono. Actívalo en la configuración del sistema y vuelve a intentarlo.');
    }
  }

  onDestroy(() => limpiarRecursos());
</script>

<div class="rec">
  <div class="onda" aria-hidden="true">
    {#each alturas as h, i (i)}
      <i style:height={`${h}px`}></i>
    {/each}
  </div>

  <div class="tiempo" aria-live="off">{tiempoTexto}</div>

  <button
    type="button"
    class="rec-btn"
    class:on={grabando}
    aria-pressed={grabando}
    aria-label={grabando ? 'Detener grabación' : 'Empezar a grabar'}
    onclick={alternar}
  >
    {#if grabando}
      <svg width="34" height="34" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
        <rect x="6" y="6" width="12" height="12" rx="2.5" />
      </svg>
    {:else}
      <svg width="36" height="36" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <rect x="9" y="3" width="6" height="12" rx="3" />
        <path d="M5 11a7 7 0 0 0 14 0M12 18v3" />
      </svg>
    {/if}
  </button>

  <p class="ayuda" role="status" aria-live="polite">{mensaje}</p>
</div>

<style>
  .rec {
    display: grid;
    justify-items: center;
    gap: 14px;
    padding: 10px 0 12px;
  }
  .onda {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 3px;
    height: 56px;
    width: 100%;
    overflow: hidden;
  }
  .onda i {
    flex: 1 1 0;
    min-width: 2px;
    max-width: 4px;
    min-height: 4px;
    border-radius: 3px;
    background: var(--pri);
  }
  .tiempo {
    font: 600 1.375rem var(--mono);
    font-variant-numeric: tabular-nums;
  }
  .rec-btn {
    width: 104px;
    height: 104px;
    border-radius: 50%;
    background: var(--pri);
    color: var(--sobre-pri);
    display: grid;
    place-items: center;
    position: relative;
    transition: transform 0.15s, background-color 0.2s;
  }
  .rec-btn:active { transform: scale(0.96); }
  .rec-btn::after {
    content: '';
    position: absolute;
    inset: -10px;
    border-radius: 50%;
    border: 2px solid var(--pri);
    opacity: 0;
    transform: scale(0.9);
  }
  .rec-btn.on { background: var(--pri); color: var(--sobre-pri); }
  .rec-btn.on::after {
    animation: pulso-rec 1.4s ease-out infinite;
    border-color: var(--pri-t);
  }
  @keyframes pulso-rec {
    0% { opacity: 0.6; transform: scale(0.95); }
    100% { opacity: 0; transform: scale(1.28); }
  }
  .ayuda {
    margin: 0;
    color: var(--txt3);
    font-size: 0.84375rem;
    text-align: center;
  }
  @media (prefers-reduced-motion: reduce) {
    .rec-btn.on::after { animation: none; opacity: 0.4; }
  }
</style>
