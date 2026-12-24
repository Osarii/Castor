<script lang="ts">
  import { prisma, puntos } from './piezas';
  /** Columna con volumen. `hueca` deja solo el contorno: lo que cabe o lo que está apagado. */
  let { x, y, ancho, alto, d, tono = 'lista', hueca = false }: { x: number; y: number; ancho: number; alto: number; d: number; tono?: 'lista' | 'pieza' | 'rojo'; hueca?: boolean } = $props();
  const c = $derived(prisma(x, y, ancho, alto, d));
</script>

<g class={hueca ? 'hueca' : tono}>
  <polygon class="costado" points={puntos(c.costado)} /><polygon class="tapa" points={puntos(c.tapa)} /><polygon class="frente" points={puntos(c.frente)} />
</g>

<style>
  .frente { fill:var(--figura-lista); } .costado { fill:var(--aj-costado); } .tapa { fill:var(--aj-tapa); }
  .pieza .frente { fill:var(--aj-pieza); } .pieza .costado { fill:var(--aj-pieza-costado); } .pieza .tapa { fill:var(--aj-pieza-tapa); }
  .rojo .frente { fill:var(--figura-atencion); } .rojo .costado { fill:var(--aj-rojo-costado); } .rojo .tapa { fill:var(--aj-rojo-tapa); }
  .hueca polygon { fill:none; stroke:var(--aj-hilo); stroke-width:1.2; stroke-linejoin:round; }
</style>
