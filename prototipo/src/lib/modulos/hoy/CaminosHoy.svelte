<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { alfaCamino, apotema, caminosPortada, type TramoCamino } from './caminosHoyModelo';

  let { figura, texto, lados }: { figura?: HTMLElement; texto?: HTMLElement; lados: number } = $props();

  // El parpadeo es lento: con 30 cuadros alcanza.
  const INTERVALO = 1000 / 30 - .5;
  let canvas: HTMLCanvasElement;

  $effect(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx || !figura || !texto) return;
    const f = figura, t = texto, n = lados;
    let tramos: TramoCamino[] = [], colores: string[] = [], junta = 1;
    let pendiente = true, ultimo = -Infinity, inicio: number | undefined;

    function pintar(ms: number | null) {
      const escala = Math.min(2, window.devicePixelRatio || 1), ancho = canvas.clientWidth, alto = canvas.clientHeight;
      if (!ctx || !ancho || !alto) return;
      const w = Math.round(ancho * escala), h = Math.round(alto * escala);
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      ctx.setTransform(escala, 0, 0, escala, 0, 0);
      ctx.clearRect(0, 0, ancho, alto);
      ctx.lineJoin = 'round';
      ctx.lineWidth = junta;
      for (const { puntos, tono, espera } of tramos) {
        ctx.beginPath();
        for (const [i, [x, y]] of puntos.entries()) ctx[i ? 'lineTo' : 'moveTo'](x, y);
        ctx.closePath();
        ctx.globalAlpha = alfaCamino(ms, espera);
        ctx.fillStyle = colores[tono];
        ctx.fill();
        // El contorno se recorta: deja ver el fondo en cualquier tema.
        ctx.globalCompositeOperation = 'destination-out';
        ctx.globalAlpha = 1;
        ctx.stroke();
        ctx.globalCompositeOperation = 'source-over';
      }
    }

    const reloj = lienzoVisible(canvas, ahora => {
      if (movimientoReducido() || !document.hasFocus()) {
        if (pendiente) pintar(null);
        pendiente = false;
        return false;
      }
      if (!pendiente && ahora - ultimo < INTERVALO) return true;
      ultimo = ahora;
      pendiente = false;
      inicio ??= ahora;
      pintar(ahora - inicio);
      return true;
    });
    function medir() {
      const estilo = getComputedStyle(canvas);
      colores = [1, 2, 3].map(i => estilo.getPropertyValue(`--camino-${i}`).trim());
      junta = Math.max(1, apotema(f.offsetWidth, n) * .037);
      tramos = caminosPortada({
        ancho: canvas.clientWidth, alto: canvas.clientHeight, lados: n,
        figura: { x: f.offsetLeft + f.offsetWidth / 2, y: f.offsetTop + f.offsetHeight / 2, lado: f.offsetWidth },
        texto: { x: t.offsetLeft, ancho: t.clientWidth - parseFloat(getComputedStyle(t).paddingInlineEnd), alto: t.offsetHeight },
      });
      pendiente = true;
      reloj.pedir();
    }
    const tema = new MutationObserver(medir);
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    const medida = new ResizeObserver(medir);
    for (const el of [canvas, f, t]) medida.observe(el);
    const preferencia = matchMedia('(prefers-reduced-motion: reduce)');
    preferencia.addEventListener('change', medir);
    window.addEventListener('focus', medir);
    window.addEventListener('blur', medir);
    medir();
    return () => {
      tema.disconnect();
      medida.disconnect();
      preferencia.removeEventListener('change', medir);
      window.removeEventListener('focus', medir);
      window.removeEventListener('blur', medir);
      reloj.destruir();
    };
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position:absolute; inset:0; inline-size:100%; block-size:100%; pointer-events:none; }
</style>
