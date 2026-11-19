<script lang="ts">
  import { onMount } from 'svelte';

  let {
    valor,
    maximo = 5,
    subtitulo = 'de 5',
    tamano = 144,
    etiqueta,
  }: {
    valor: number;
    maximo?: number;
    subtitulo?: string;
    tamano?: number;
    etiqueta?: string;
  } = $props();

  const radio = $derived(Math.round(tamano * 0.4));
  const centro = $derived(tamano / 2);
  const circunferencia = $derived(2 * Math.PI * radio);
  const proporcion = $derived(Math.max(0, Math.min(1, valor / maximo)));
  const aria = $derived(etiqueta ?? `Puntuación ${valor.toFixed(1)} ${subtitulo}`);

  let animado = $state(false);
  const offset = $derived(animado ? circunferencia * (1 - proporcion) : circunferencia);

  onMount(() => {
    const raf1 = requestAnimationFrame(() => {
      requestAnimationFrame(() => { animado = true; });
    });
    return () => cancelAnimationFrame(raf1);
  });
</script>

<div class="anillo" style:width={`${tamano}px`} style:height={`${tamano}px`} role="img" aria-label={aria}>
  <svg width={tamano} height={tamano} viewBox={`0 0 ${tamano} ${tamano}`} aria-hidden="true">
    <circle class="pista" cx={centro} cy={centro} r={radio} />
    <circle
      class="valor"
      cx={centro}
      cy={centro}
      r={radio}
      stroke-dasharray={circunferencia}
      stroke-dashoffset={offset}
    />
  </svg>
  <div class="num">
    <b>{valor.toFixed(1)}</b>
    {#if subtitulo}<span class="mono">{subtitulo}</span>{/if}
  </div>
</div>

<style>
  .anillo { position: relative; flex: none; }
  svg { transform: rotate(-90deg); display: block; }
  circle { fill: none; stroke-width: 11; stroke-linecap: round; }
  .pista { stroke: var(--line-2); }
  .valor { stroke: var(--lima); transition: stroke-dashoffset 0.7s var(--e-out); }
  .num { position: absolute; inset: 0; display: grid; place-content: center; text-align: center; }
  b { font-size: 36px; letter-spacing: -0.04em; color: var(--ac); line-height: 1; font-variant-numeric: tabular-nums; }
  .mono { color: var(--tx-3); margin-top: 2px; }
</style>
