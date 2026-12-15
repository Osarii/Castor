<script lang="ts">
  import { getContext } from 'svelte';
  import { girarIndicador } from './movimiento';
  import { idsCargador, porcentajeCargador } from './cargadorProgresoModelo';

  let { porcentaje, tamano = 84, etiqueta }: {
    porcentaje: number; tamano?: number; etiqueta?: string;
  } = $props();
  const instancia = $props.id();
  const ids = idsCargador(instancia);
  const valor = $derived(porcentajeCargador(porcentaje));
  const visible = getContext<() => boolean>('quimera:seccion-visible') ?? (() => true);
</script>

<div class="cargador" role="img" aria-label={etiqueta ?? `En curso (${valor} %)`}
  style:width={`${tamano}px`} style:height={`${tamano}px`} style:--texto={`${tamano * .14}px`}>
  <svg viewBox="0 0 200 200" aria-hidden="true">
    <defs>
      <linearGradient id={ids.degradado} gradientUnits="userSpaceOnUse" x1="40" y1="40" x2="160" y2="160">
        <stop offset="0" stop-color="var(--cargador-rosa)" />
        <stop offset="1" stop-color="var(--cargador-naranja)" />
      </linearGradient>
      <filter id={ids.filtro} filterUnits="userSpaceOnUse" x="0" y="0" width="200" height="200">
        <feGaussianBlur in="SourceGraphic" stdDeviation="7" result="blur" />
        <feColorMatrix in="blur" mode="matrix" values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 20 -10" result="gooey" />
        <feComposite in="SourceGraphic" in2="gooey" operator="atop" />
      </filter>
    </defs>
    <!-- Sin skugga: un solo filtro, escalado en unidades del viewBox, para varias corridas. -->
    <g filter={`url(#${ids.filtro})`} fill="none" stroke={`url(#${ids.degradado})`} stroke-width="23" stroke-linecap="round">
      <!-- El path avanza antihorario; el círculo SVG avanza horario. -->
      <path class="halvan" stroke-dasharray="180 800" use:girarIndicador={{ segundos: 10, inverso: true, visible }}
        d="m 164,100 c 0,-35.346224 -28.65378,-64 -64,-64 -35.346224,0 -64,28.653776 -64,64 0,35.34622 28.653776,64 64,64 35.34622,0 64,-26.21502 64,-64 0,-37.784981 -26.92058,-64 -64,-64 -37.079421,0 -65.267479,26.922736 -64,64 1.267479,37.07726 26.703171,65.05317 64,64 37.29683,-1.05317 64,-64 64,-64" />
      <circle class="strecken" cx="100" cy="100" r="64" stroke-dasharray="26 54"
        use:girarIndicador={{ segundos: 3, visible }} />
    </g>
  </svg>
  <span aria-hidden="true">{valor}%</span>
</div>

<style>
  .cargador { position:relative; display:grid; place-items:center; flex:none; }
  svg { display:block; width:100%; height:100%; grid-area:1/1; }
  .halvan,.strecken { transform-box:view-box; transform-origin:100px 100px; }
  span { grid-area:1/1; color:var(--txt); font-family:var(--mono); font-size:var(--texto); font-weight:600; font-variant-numeric:tabular-nums; line-height:1; }
</style>
