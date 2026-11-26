<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { faroles, fondoShoji, type Farol } from './fondoAscii';

  // Pocos cuadros por segundo: los paneles glass recalculan su desenfoque en cada uno.
  const CUADRO_MS = 110;
  let lienzo: HTMLCanvasElement;

  onMount(() => {
    const ctx = lienzo.getContext('2d');
    if (!ctx) return;
    let base: HTMLCanvasElement | null = null;
    let lista: Farol[] = [];
    let escala = 1;
    let inicio = performance.now();
    let reloj: ReturnType<typeof setInterval> | undefined;
    let espera: ReturnType<typeof setTimeout> | undefined;

    function dibujar() {
      if (!base || !ctx) return;
      const quieto = movimientoReducido();
      const t = (performance.now() - inicio) / 1000;
      ctx.clearRect(0, 0, lienzo.width, lienzo.height);
      ctx.globalAlpha = 1;
      ctx.drawImage(base, 0, 0);
      for (const f of lista) {
        const prendido = quieto ? 1 : Math.min(1, Math.max(0, (t - f.encendido) / 0.6));
        const llama = quieto ? 1 : 0.9 + 0.07 * Math.sin(t * 2.1 + f.fase) + 0.03 * Math.sin(t * 7.3 + f.fase * 3);
        const vaiven = quieto ? 0 : Math.sin(t * 0.6 + f.fase) * 3;
        ctx.globalAlpha = 0.1 + 0.9 * prendido * llama;
        ctx.drawImage(f.lienzo, Math.round((f.x + vaiven) * escala), Math.round(f.y * escala));
      }
    }

    function preparar() {
      const ancho = lienzo.clientWidth;
      const alto = lienzo.clientHeight;
      if (!ancho || !alto) return;
      escala = Math.min(2, window.devicePixelRatio || 1);
      lienzo.width = Math.ceil(ancho * escala);
      lienzo.height = Math.ceil(alto * escala);
      base = fondoShoji(ancho, alto, escala);
      lista = faroles(ancho, alto, escala);
      dibujar();
    }

    function animar() {
      clearInterval(reloj);
      reloj = undefined;
      if (!document.hidden) reloj = setInterval(() => { if (!movimientoReducido()) dibujar(); }, CUADRO_MS);
    }

    const tamano = new ResizeObserver(() => {
      clearTimeout(espera);
      espera = setTimeout(preparar, 150);
    });
    tamano.observe(lienzo);
    document.addEventListener('visibilitychange', animar);
    // Los caracteres se pintan una sola vez, así que se espera a que cargue la fuente.
    void document.fonts.ready.then(() => { inicio = performance.now(); preparar(); animar(); });

    return () => {
      tamano.disconnect();
      document.removeEventListener('visibilitychange', animar);
      clearTimeout(espera);
      clearInterval(reloj);
    };
  });
</script>

<canvas bind:this={lienzo} class="fondo-ascii" aria-hidden="true"></canvas>

<style>
  .fondo-ascii { position:absolute; inset:0; width:100%; height:100%; z-index:-1; pointer-events:none; opacity:.95; }
  :global(:root[data-theme='light']) .fondo-ascii { opacity:.4; }
  @media(max-width:720px) { .fondo-ascii { display:none; } }
</style>
