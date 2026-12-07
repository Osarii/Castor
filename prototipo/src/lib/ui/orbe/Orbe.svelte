<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cancelar, desde } from '$lib/ui/movimiento';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { MODE_FRAMES, paintFrame, resolvePreset } from './motor/engine.es.js';
  import { estilosOrbe, type EstadoOrbe } from './orbeModelo';
  import type { OrbSize } from './motor/types';

  let { estado = 'reposo', tamano = 32, decorativo = false, fijo = false }: {
    estado?: EstadoOrbe; tamano?: OrbSize; decorativo?: boolean; fijo?: boolean;
  } = $props();
  let canvas: HTMLCanvasElement;
  let anterior: HTMLCanvasElement;
  let sonda: HTMLSpanElement;
  const estilo = $derived(estilosOrbe[estado]);
  let animacionAnterior: string | undefined;

  $effect(() => {
    const config = estilo;
    const preset = resolvePreset(config.modo, tamano);
    const fijoActual = fijo;
    const ctx = canvas.getContext('2d');
    const previo = anterior.getContext('2d');
    if (!ctx || !previo) return;
    const ancho = Math.round(tamano * Math.min(window.devicePixelRatio || 1, 2));
    const escala = ancho / tamano;
    if (canvas.width !== ancho || canvas.height !== ancho) {
      canvas.width = canvas.height = anterior.width = anterior.height = ancho;
      animacionAnterior = undefined;
    }
    ctx.setTransform(escala, 0, 0, escala, 0, 0);

    let tiempo = 0, instante = 0, ultimaPintura = -Infinity;
    let repintar = true;
    let tinte = { r: 0, g: 0, b: 0 }, oscuro = false;
    const color = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    let cruce = animacionAnterior !== undefined && animacionAnterior !== config.modo;
    function colores() {
      if (color) {
        color.fillStyle = getComputedStyle(sonda).color;
        color.clearRect(0, 0, 1, 1);
        color.fillRect(0, 0, 1, 1);
        const bytes = color.getImageData(0, 0, 1, 1).data;
        const hex = (bytes[0] << 16) | (bytes[1] << 8) | bytes[2];
        tinte = { r: hex >> 16, g: (hex >> 8) & 255, b: hex & 255 };
      }
      oscuro = document.documentElement.dataset.theme === 'dark';
      repintar = true;
      reloj.pedir();
    }

    const reloj = lienzoVisible(canvas, () => {
      const ahora = performance.now();
      const quieto = fijoActual || movimientoReducido() || tiempo >= config.limite;
      if (cruce && !movimientoReducido()) {
        previo.clearRect(0, 0, ancho, ancho);
        previo.drawImage(canvas, 0, 0);
        desde(anterior, { opacidad: 1 }, { dur: .2 });
      }
      cruce = false;
      if (repintar || (!quieto && ahora - ultimaPintura >= 32)) {
        if (!quieto && instante) tiempo += Math.min((ahora - instante) / 1000, .1);
        instante = ultimaPintura = ahora;
        ctx.clearRect(0, 0, tamano, tamano);
        paintFrame(ctx, MODE_FRAMES[preset.mode](tamano, (.35 + tiempo) * config.velocidad * preset.speed, preset.opts), oscuro, tinte);
        animacionAnterior = config.modo;
        repintar = false;
      }
      return !quieto;
    });
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    const observador = new MutationObserver(colores);
    observador.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    preferencia.addEventListener('change', colores);
    colores();
    return () => {
      observador.disconnect();
      preferencia.removeEventListener('change', colores);
      reloj.destruir();
      cancelar(anterior);
      previo.clearRect(0, 0, ancho, ancho);
    };
  });
</script>

<span class="orbe" role={decorativo ? undefined : 'img'} aria-hidden={decorativo || undefined}
  aria-label={decorativo ? undefined : estilo.etiqueta} style:--tamano-orbe={tamano + 'px'}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <canvas bind:this={anterior} class="anterior" aria-hidden="true"></canvas>
  <span bind:this={sonda} class="sonda" style:color={'var(' + estilo.tono + ')'} aria-hidden="true"></span>
</span>

<style>
  .orbe { display:inline-grid; position:relative; flex:none; inline-size:var(--tamano-orbe); block-size:var(--tamano-orbe); }
  canvas { grid-area:1/1; inline-size:100%; block-size:100%; }
  .anterior { pointer-events:none; opacity:0; }
  .sonda { position:absolute; visibility:hidden; }
</style>
