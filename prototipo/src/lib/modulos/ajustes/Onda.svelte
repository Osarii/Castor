<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { lienzoVisible } from '$lib/ui/movimiento/lienzoVisible';
  import { prisma } from './dibujo/piezas';

  /** Preciso junta más muestras; Rápido, menos y más gruesas. `apagada` la deja plana y gris. */
  let { fina = true, apagada = false }: { fina?: boolean; apagada?: boolean } = $props();
  let canvas: HTMLCanvasElement;
  $effect(() => {
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    const n = fina ? 30 : 13, plana = apagada;
    let colores = ['', '', ''], ultimo = -Infinity, pendiente = true;
    function pintar(t: number) {
      const ancho = canvas.clientWidth, alto = canvas.clientHeight;
      if (!ctx || !ancho || !alto) return;
      const escala = Math.min(2, window.devicePixelRatio || 1), w = Math.round(ancho * escala), h = Math.round(alto * escala);
      if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
      ctx.setTransform(escala, 0, 0, escala, 0, 0);
      ctx.clearRect(0, 0, ancho, alto);
      const d = fina ? 5 : 11, paso = (ancho - d) / n, medio = alto / 2;
      for (let i = 0; i < n; i++) {
        const u = i / (n - 1), sobre = Math.sin(Math.PI * u) ** .8;
        const a = plana ? 10 : Math.max(8, 14 + sobre * (66 + 58 * Math.sin(u * (fina ? 19 : 9) + t * 1.7) * Math.cos(u * 6 - t * 1.1)));
        const { frente, costado, tapa } = prisma(i * paso, medio + a / 2, paso * .48, a, d);
        for (const [cara, color] of [[costado, colores[1]], [tapa, colores[2]], [frente, colores[0]]] as const) {
          ctx.beginPath();
          for (const [k, [x, y]] of cara.entries()) ctx[k ? 'lineTo' : 'moveTo'](x, y);
          ctx.closePath();
          ctx.fillStyle = color;
          ctx.fill();
        }
      }
    }
    const reloj = lienzoVisible(canvas, ahora => {
      const quieta = plana || movimientoReducido() || !document.hasFocus();
      // Con 30 cuadros alcanza: es una ola lenta.
      if (!pendiente && !quieta && ahora - ultimo < 1000 / 30 - .5) return true;
      if (quieta && !pendiente) return false;
      ultimo = ahora; pendiente = false;
      pintar(movimientoReducido() ? 1 : ahora / 1000);
      return !quieta;
    });
    function repintar() {
      const estilo = getComputedStyle(canvas);
      colores = (plana ? ['--aj-pieza', '--aj-pieza-costado', '--aj-pieza-tapa'] : ['--figura-lista', '--aj-costado', '--aj-tapa']).map(c => estilo.getPropertyValue(c).trim());
      pendiente = true;
      reloj.pedir();
    }
    const tema = new MutationObserver(repintar);
    tema.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-daltonismo', 'data-estimulacion'] });
    const medida = new ResizeObserver(repintar);
    medida.observe(canvas);
    window.addEventListener('focus', repintar);
    repintar();
    return () => { tema.disconnect(); medida.disconnect(); window.removeEventListener('focus', repintar); reloj.destruir(); };
  });
</script>
<canvas bind:this={canvas} aria-hidden="true"></canvas>
<style>canvas { display:block; width:100%; height:200px; }</style>
