<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import { onDestroy, onMount } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { extraerCodigoQr } from '$lib/util/codigoQr';
  import { canjearCodigoMovil, sesion } from '../estado/sesion.svelte';

  let { oncancelar }: { oncancelar: () => void } = $props();

  let videoEl: HTMLVideoElement | undefined = $state();
  let stream: MediaStream | null = null;
  let destruido = false;
  let rafId = 0;
  let camaraEstado = $state<'iniciando' | 'activa' | 'denegada'>('iniciando');
  let mensajeCamara = $state<string | null>(null);
  let mostrarManual = $state(false);
  let codigoManual = $state('');
  let canjeando = $state(false);

  function detenerCamara() {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
    if (stream) {
      stream.getTracks().forEach((t) => t.stop());
      stream = null;
    }
  }

  async function intentarCanje(valor: string) {
    if (canjeando) return;
    const limpio = extraerCodigoQr(valor);
    if (!limpio) {
      sesion.error = 'Escribe un código válido de 6 a 8 caracteres.';
      return;
    }
    detenerCamara();
    canjeando = true;
    const ok = await canjearCodigoMovil(limpio);
    canjeando = false;
    if (!ok) {
      mostrarManual = true;
    }
  }

  async function iniciarLectura() {
    const canvas = document.createElement('canvas');
    const ctx = canvas.getContext('2d', { willReadFrequently: true });

    const Detector =
      typeof window !== 'undefined'
        ? (window as unknown as {
            BarcodeDetector?: new (opts: { formats: string[] }) => {
              detect(src: HTMLVideoElement): Promise<{ rawValue?: string }[]>;
            };
          }).BarcodeDetector
        : undefined;
    const detector = Detector ? new Detector({ formats: ['qr_code'] }) : null;
    const jsQR = detector ? null : (await import('jsqr')).default;
    if (destruido) return;

    let ultimoCiclo = 0;
    const ciclo = async (ahora: number) => {
      if (canjeando || !videoEl || camaraEstado !== 'activa') return;
      if (ahora - ultimoCiclo >= 250 && videoEl.readyState >= 2) {
        ultimoCiclo = ahora;
        try {
          if (detector) {
            const hallados = await detector.detect(videoEl);
            const valor = hallados[0]?.rawValue;
            if (valor) {
              await intentarCanje(valor);
              return;
            }
          } else if (ctx && videoEl.videoWidth > 0 && videoEl.videoHeight > 0) {
            canvas.width = videoEl.videoWidth;
            canvas.height = videoEl.videoHeight;
            ctx.drawImage(videoEl, 0, 0, canvas.width, canvas.height);
            const img = ctx.getImageData(0, 0, canvas.width, canvas.height);
            const res = jsQR?.(img.data, img.width, img.height);
            if (res?.data) {
              await intentarCanje(res.data);
              return;
            }
          }
        } catch {
          // Continúa intentando en el siguiente cuadro
        }
      }
      rafId = requestAnimationFrame(ciclo);
    };
    rafId = requestAnimationFrame(ciclo);
  }

  onMount(async () => {
    sesion.error = null;
    if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getUserMedia) {
      camaraEstado = 'denegada';
      mostrarManual = true;
      mensajeCamara = 'Este navegador no permite abrir la cámara. Escribe el código de Quimera de escritorio.';
      return;
    }
    try {
      stream = await navigator.mediaDevices.getUserMedia({
        video: { facingMode: { ideal: 'environment' } },
        audio: false,
      });
      if (destruido) { detenerCamara(); return; }
      camaraEstado = 'activa';
      if (videoEl) {
        videoEl.srcObject = stream;
        await videoEl.play().catch(() => {});
      }
      await iniciarLectura();
    } catch {
      camaraEstado = 'denegada';
      mostrarManual = true;
      mensajeCamara = 'No tenemos permiso para usar la cámara. Escribe el código que aparece en Quimera de escritorio.';
    }
  });

  onDestroy(() => { destruido = true; detenerCamara(); });

  function enviarManual(e: SubmitEvent) {
    e.preventDefault();
    void intentarCanje(codigoManual);
  }
</script>

<section class="escanear" aria-label="Escanear código QR">
  <div class="esc-cab">
    <h1 class="movil-h1">Entrar con QR</h1>
    <p class="movil-sub">Apunta al código que aparece en Quimera de escritorio.</p>
  </div>

  {#if camaraEstado !== 'denegada'}
    <div class="visor-wrap">
      <!-- svelte-ignore a11y_media_has_caption -->
      <video bind:this={videoEl} class="visor-video" playsinline muted></video>
      <div class="guia" aria-hidden="true">
        <span class="esquina tl"></span>
        <span class="esquina tr"></span>
        <span class="esquina bl"></span>
        <span class="esquina br"></span>
      </div>
    </div>
  {:else if mensajeCamara}
    <p class="alerta-cam" role="status">{mensajeCamara}</p>
  {/if}

  {#if !mostrarManual}
    <button type="button" class="movil-sec" onclick={() => (mostrarManual = true)}>
      Escribir el código
    </button>
  {:else}
    <form class="form-codigo" onsubmit={enviarManual} novalidate>
      <label class="campo-cod">
        <span>Código de 6 a 8 caracteres</span>
        <input
          type="text"
          inputmode="text"
          autocomplete="one-time-code"
          autocapitalize="characters"
          maxlength="12"
          placeholder="Ej. K7M4P9X2"
          bind:value={codigoManual}
        />
      </label>

      {#if sesion.error}
        <p transition:suave|global class="err-cod" role="alert">{sesion.error}</p>
      {/if}

      <button type="submit" class="movil-cta" disabled={canjeando}>
        {canjeando ? 'Verificando código…' : 'Entrar con este código'}
      </button>
    </form>
  {/if}

  {#if !mostrarManual && sesion.error}
    <p transition:suave|global class="err-cod" role="alert">{sesion.error}</p>
  {/if}

  <button type="button" class="movil-link" onclick={() => { detenerCamara(); oncancelar(); }}>
    Cancelar
  </button>
</section>

<style>
  .escanear { display: grid; gap: 14px; }
  .esc-cab { text-align: center; }
  .visor-wrap {
    position: relative;
    width: 100%;
    aspect-ratio: 1 / 1;
    max-height: 320px;
    border-radius: 20px;
    overflow: hidden;
    background: var(--pri);
    border: 1px solid var(--linea2);
  }
  .visor-video { width: 100%; height: 100%; object-fit: cover; display: block; }
  .guia {
    position: absolute;
    inset: 18%;
    pointer-events: none;
  }
  .esquina {
    position: absolute;
    width: 24px;
    height: 24px;
    border-color: var(--pri-t);
    border-style: solid;
    border-width: 0;
  }
  .tl { top: 0; left: 0; border-top-width: 3px; border-left-width: 3px; border-top-left-radius: 8px; }
  .tr { top: 0; right: 0; border-top-width: 3px; border-right-width: 3px; border-top-right-radius: 8px; }
  .bl { bottom: 0; left: 0; border-bottom-width: 3px; border-left-width: 3px; border-bottom-left-radius: 8px; }
  .br { bottom: 0; right: 0; border-bottom-width: 3px; border-right-width: 3px; border-bottom-right-radius: 8px; }

  .alerta-cam {
    margin: 0;
    padding: 12px 14px;
    border-radius: 14px;
    background: var(--atnf);
    color: var(--atn);
    font-size: 0.84375rem;
    line-height: 1.45;
  }
  .form-codigo { display: grid; gap: 10px; }
  .campo-cod { display: grid; gap: 5px; font-size: 0.84375rem; font-weight: 600; }
  .campo-cod input {
    width: 100%;
    min-height: 48px;
    padding: 0 14px;
    border-radius: 12px;
    border: 1px solid var(--linea2);
    background: var(--panel);
    color: var(--txt);
    font: 700 1.125rem var(--mono);
    letter-spacing: 0.08em;
    text-transform: uppercase;
    text-align: center;
  }
  .err-cod {
    margin: 0;
    padding: 10px 12px;
    border-radius: 11px;
    background: var(--atnf);
    color: var(--atn);
    font-size: 0.8125rem;
  }
</style>
