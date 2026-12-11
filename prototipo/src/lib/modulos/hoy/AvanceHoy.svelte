<script lang="ts">
  import { colorEstado } from '$lib/ui/estadoColorModelo';
  import { MediaQuery } from 'svelte/reactivity';
  import { bucleLineal } from '$lib/ui/movimiento';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { segmentosAvanceHoy, vigilarBrilloHoy, type avanceHoy, type AnimacionAvanceHoy } from './panoramaHoyModelo';
  let { avance }: { avance: ReturnType<typeof avanceHoy> } = $props();
  const { partes, porcentaje } = $derived(segmentosAvanceHoy(avance));
  const texto = $derived(partes.map(({ valor, etiqueta }) => `${valor} ${etiqueta}`).join(' · '));
  const sistemaReducido = new MediaQuery('(prefers-reduced-motion: reduce)');

  function animar(nodo: HTMLElement, tipo: AnimacionAvanceHoy) {
    $effect(() => {
      if (sistemaReducido.current || movimientoReducido() || tipo === 'ninguna') return;
      const enCurso = tipo === 'en-curso';
      const ciclo = bucleLineal(nodo, enCurso ? [
        { offset: 0, transform: 'translateX(0)', opacity: .55 },
        { offset: .5, transform: 'translateX(8px)', opacity: 1 },
        { offset: 1, transform: 'translateX(16px)', opacity: .55 },
      ] : [
        { offset: 0, opacity: .12 },
        { offset: .5, opacity: .85 },
        { offset: 1, opacity: .12 },
      ], enCurso ? 1.8 : 4);
      if (!ciclo) return;
      const limpiar = vigilarBrilloHoy(ciclo, nodo.ownerDocument);
      return () => { limpiar(); ciclo.cancel(); };
    });
  }
</script>

{#if partes.length}
  <div class="avance">
    <div class="barra" aria-hidden="true" style:--huecos={`${(partes.length - 1) * 2}px`}>
      {#each partes as { estado, inicio, fraccion, animacion }, indice (estado)}
        <span class="segmento" style:background={colorEstado(estado)} data-estado={estado} style:--fraccion={fraccion}
          style:left={`calc(${inicio * 100}% + ${(indice - inicio * (partes.length - 1)) * 2}px)`}>
          {#if animacion !== 'ninguna'}<i data-animacion={animacion} use:animar={animacion}></i>{/if}
        </span>
      {/each}
    </div>
    <small><span>{texto} ·</span><span>{porcentaje} %</span></small>
  </div>
{/if}

<style>
  .avance { display:grid; gap:5px; }
  .barra { position:relative; height:7px; border-radius:var(--r-capsula); overflow:hidden; background:var(--panel-2); }
  .segmento { position:absolute; inset-block:0; width:calc((100% - var(--huecos)) * var(--fraccion)); border-radius:3.5px; overflow:hidden; background:var(--linea2); }
  i { position:absolute; inset:0; opacity:0; background:color-mix(in srgb,var(--txt) 65%,transparent); }
  i[data-animacion="en-curso"] { left:-16px; background:linear-gradient(135deg,color-mix(in srgb,var(--txt) 75%,transparent) 25%,color-mix(in srgb,var(--panel) 42%,transparent) 25% 50%,color-mix(in srgb,var(--txt) 75%,transparent) 50% 75%,color-mix(in srgb,var(--panel) 42%,transparent) 75%); background-size:16px 16px; }
  small { display:flex; justify-content:space-between; align-items:baseline; gap:5px; font-size:11px; color:var(--txt3); font-variant-numeric:tabular-nums; }
  small span:last-child { white-space:nowrap; }
  @media (prefers-reduced-motion: reduce) { i { display:none; } }
</style>
