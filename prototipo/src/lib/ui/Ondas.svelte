<script lang="ts">
  import { ondas } from '$lib/util/ondas';

  let {
    n = 110,
    semilla = 7,
    pista = 'fde',
    alto = 26,
    patron,
  }: { n?: number; semilla?: number; pista?: 'fde' | 'emp'; alto?: number; patron?: (i: number) => boolean } = $props();

  const hablando = $derived(patron ?? ((i: number) => (pista === 'fde' ? i % 28 < 10 : i % 28 >= 10)));
  // Toda la onda es UN solo trazo SVG (antes eran n elementos sueltos: caro de dibujar).
  const trazo = $derived(
    ondas(n, semilla, hablando)
      .map((h, i) => {
        const x = i * 3 + 1, mitad = Math.max(0.6, (h / 100) * 12);
        return `M${x} ${13 - mitad}V${13 + mitad}`;
      })
      .join(''),
  );
</script>

<svg class="ondas {pista}" viewBox="0 0 {n * 3} 26" preserveAspectRatio="none" style:height="{alto}px" aria-hidden="true">
  <path d={trazo} />
</svg>

<style>
  .ondas { display: block; width: 100%; }
  path { fill: none; stroke-width: 2; stroke-linecap: round; vector-effect: non-scaling-stroke; }
  .fde path { stroke: var(--txt2); }
  .emp path { stroke: var(--txt2); }
</style>
