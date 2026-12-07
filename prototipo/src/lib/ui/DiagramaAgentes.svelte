<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import marca from '$lib/assets/quimera-panda-recortado.png';
  import IconoIa from './IconoIa.svelte';
  import { bucleLineal } from './movimiento';
  import {
    cuadrosPulsos, duracionPulso, ordenPulsos, pausaPulso, proveedoresDiagrama, tamanoDiagrama, trazarDiagrama,
  } from './diagramaAgentesModelo';

  const id = $props.id();
  const { ancho, alto } = tamanoDiagrama;
  const { centro, ladoCentral, radio, radioEsquina, rutas } = trazarDiagrama(proveedoresDiagrama.length, ancho, alto);
  const trazos = rutas.map(ruta => ruta.puntos.map(({ x, y }) => `${x},${y}`).join(' '));
  const lucesFijas = [0, 4, 5];

  let pulso = $state<SVGGElement>();
  let reducidoSistema = $state(false);
  const reducido = $derived(reducidoSistema || movimientoReducido());

  onMount(() => {
    const consulta = matchMedia('(prefers-reduced-motion: reduce)');
    const leer = () => { reducidoSistema = consulta.matches; };
    leer();
    consulta.addEventListener('change', leer);
    return () => consulta.removeEventListener('change', leer);
  });

  $effect(() => {
    if (!pulso) return;
    const orden = ordenPulsos(rutas.length, reducido);
    if (!orden.length) return;
    const animacion = bucleLineal(pulso, cuadrosPulsos(rutas, orden), orden.length * (duracionPulso + pausaPulso));
    if (!animacion) return;
    const leer = () => { if (document.hidden) animacion.pause(); else animacion.play(); };
    leer();
    document.addEventListener('visibilitychange', leer);
    return () => {
      document.removeEventListener('visibilitychange', leer);
      animacion.cancel();
    };
  });
</script>

<svg class="diagrama" viewBox={`0 0 ${ancho} ${alto}`} aria-hidden="true" focusable="false">
  <defs>
    <radialGradient id={`${id}-halo`}>
      <stop stop-color="var(--pri)" stop-opacity=".28" />
      <stop offset=".52" stop-color="var(--boton-pri)" stop-opacity=".17" />
      <stop offset="1" stop-color="var(--boton-pri)" stop-opacity="0" />
    </radialGradient>
    <linearGradient id={`${id}-centro`} x2="1" y2="1">
      <stop stop-color="var(--pri)" />
      <stop offset="1" stop-color="var(--boton-pri)" />
    </linearGradient>
    {#if !reducido}
      <radialGradient id={`${id}-pulso`}>
        <stop stop-color="var(--pri)" />
        <stop offset=".35" stop-color="var(--pri)" stop-opacity=".75" />
        <stop offset="1" stop-color="var(--boton-pri)" stop-opacity="0" />
      </radialGradient>
      <mask id={`${id}-rutas`} maskUnits="userSpaceOnUse" x="0" y="0" width={ancho} height={alto}>
        {#each trazos as trazo (trazo)}
          <polyline points={trazo} fill="none" stroke="var(--sobre-boton-pri)" stroke-width="3.5" stroke-linejoin="round" />
        {/each}
      </mask>
    {/if}
  </defs>

  <circle cx={centro.x} cy={centro.y} r="152" fill={`url(#${id}-halo)`} />
  {#each rutas as ruta, i (proveedoresDiagrama[i].id)}
    <g class="circuito" class:iluminado={reducido && lucesFijas.includes(i)}>
      <polyline points={trazos[i]} fill="none" stroke="currentColor" stroke-width="1.25" />
      {#each ruta.puntos.slice(1, -1) as punto (punto)}
        <circle cx={punto.x} cy={punto.y} r="2.5" fill="currentColor" />
      {/each}
    </g>
  {/each}

  {#if !reducido}
    <g mask={`url(#${id}-rutas)`}>
      <g class="pulso" bind:this={pulso}>
        <circle r="22" fill={`url(#${id}-pulso)`} />
        <circle r="1.6" fill="var(--sobre-boton-pri)" />
      </g>
    </g>
  {/if}

  {#each rutas as { satelite: { x, y } }, i (proveedoresDiagrama[i].id)}
    {@const proveedor = proveedoresDiagrama[i]}
    <g class="satelite" transform={`translate(${x} ${y})`} role="img" aria-label={proveedor.nombre}>
      <title>{proveedor.nombre}</title>
      <circle r={radio} fill="var(--nodo-fondo)" stroke="var(--trazo)" stroke-width="1" />
      {#if 'icono' in proveedor}
        <g transform="translate(-11 -11)"><IconoIa proveedor={proveedor.icono} tamano={22} /></g>
      {:else}
        <text text-anchor="middle" dominant-baseline="central">{proveedor.monograma}</text>
      {/if}
    </g>
  {/each}

  <rect x={centro.x - ladoCentral / 2} y={centro.y - ladoCentral / 2} width={ladoCentral} height={ladoCentral}
    rx={radioEsquina} fill={`url(#${id}-centro)`} stroke="var(--borde-centro)" />
  <image href={marca} x={centro.x - 37} y={centro.y - 37} width="74" height="74" />
</svg>

<style>
  .diagrama {
    --trazo: color-mix(in srgb, var(--linea2) 76%, var(--boton-pri));
    --nodo-fondo: color-mix(in srgb, var(--sobre-pri) 89%, var(--pri));
    --borde-centro: color-mix(in srgb, var(--pri) 79%, var(--sobre-boton-pri));
    display: block;
    width: min(100%, 600px);
    max-height: 100%;
    pointer-events: none;
  }
  .circuito { color: var(--trazo); }
  .iluminado { color: color-mix(in srgb, var(--pri) 72%, var(--trazo)); }
  .satelite { color: var(--sobre-boton-pri); }
  text { fill: currentColor; font: 600 18px var(--sans); }
  .pulso { opacity: 0; transform-box: view-box; transform-origin: 0 0; }
</style>
