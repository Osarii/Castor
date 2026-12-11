<script lang="ts">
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

  const offset = $derived(circunferencia * (1 - proporcion));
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
  .pista { stroke: var(--linea2); }
  .valor { stroke: var(--txt2); }
  .num { position: absolute; inset: 0; display: grid; place-content: center; text-align: center; }
  b { font-size: 2.25rem; letter-spacing: -0.04em; color: var(--txt2); line-height: 1; font-variant-numeric: tabular-nums; }
  .mono { color: var(--txt3); margin-top: 2px; }
</style>
