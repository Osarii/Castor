<script lang="ts">
  import { bucleLineal, ms, progreso } from '$lib/ui/movimiento';
  import { demora } from '$lib/ui/movimiento/motor';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { segmentosAvanceHoy, vigilarBrilloHoy, type avanceHoy } from './panoramaHoyModelo';
  let { avance }: { avance: ReturnType<typeof avanceHoy> } = $props();
  const { partes, porcentaje } = $derived(segmentosAvanceHoy(avance));
  const texto = $derived(partes.map(({ valor, etiqueta }) => `${valor} ${etiqueta}`).join(' · '));
  let brillo = $state<HTMLElement>();

  function crecer(nodo: HTMLElement, entrada: { fraccion: number; indice: number }) {
    const valores = new Map<string, number>();
    const actualizar = (valor: number) => ({ valor, id: 'segmento', valores });
    const segmento = progreso(nodo, actualizar(entrada.fraccion));
    // Progreso conserva la pose visible. Escalonamos la animación que acaba de crear.
    const escalonar = (indice: number) => {
      const delay = ms(demora({ escalonar: .06 }, indice));
      if (delay) nodo.getAnimations?.().forEach(animacion => animacion.effect?.updateTiming({ delay }));
    };
    escalonar(entrada.indice);
    return {
      update(siguiente: typeof entrada) {
        if (siguiente.fraccion === entrada.fraccion) return;
        entrada = siguiente;
        segmento.update(actualizar(entrada.fraccion));
        escalonar(entrada.indice);
      },
      destroy: segmento.destroy,
    };
  }

  $effect(() => {
    if (!brillo || movimientoReducido()) return;
    const ciclo = bucleLineal(brillo, [
      { offset: 0, transform: 'translateX(-100%)' },
      { offset: 1, transform: 'translateX(100%)' },
    ], 2);
    if (!ciclo) return;
    const limpiar = vigilarBrilloHoy(ciclo, brillo.ownerDocument);
    return () => { limpiar(); ciclo.cancel(); };
  });
</script>

{#if partes.length}
  <div class="avance">
    <div class="barra" aria-hidden="true" style:--huecos={`${(partes.length - 1) * 2}px`}>
      {#each partes as { estado, inicio, fraccion, activa }, indice (estado)}
        <span class="segmento" class:en-curso={activa} data-estado={estado} use:crecer={{ fraccion, indice }}
          style:--radio={`${3.5 / fraccion}px`}
          style:left={`calc(${inicio * 100}% + ${(indice - inicio * (partes.length - 1)) * 2}px)`}>
          {#if activa}<i bind:this={brillo}></i>{/if}
        </span>
      {/each}
    </div>
    <small><span>{texto} ·</span><span>{porcentaje} %</span></small>
  </div>
{/if}

<style>
  .avance { display:grid; gap:5px; }
  .barra { position:relative; height:7px; border-radius:var(--r-capsula); overflow:hidden; background:var(--panel-2); }
  .segmento { position:absolute; inset-block:0; width:calc(100% - var(--huecos)); border-radius:var(--radio) / 3.5px; overflow:hidden; background:var(--linea2); transform-origin:left; }
  [data-estado="integradas"] { background:var(--ok); }
  [data-estado="verificadas"] { background:color-mix(in srgb,var(--ok) 48%,var(--panel)); }
  .en-curso { background:var(--traza-en-curso); }
  [data-estado="fallidas"] { background:var(--rojo); }
  [data-estado="descartadas"] { background:var(--linea); }
  i { position:absolute; inset:0; transform:translateX(-100%); }
  i::before { content:""; position:absolute; inset:0; background:linear-gradient(90deg,transparent,color-mix(in srgb,var(--txt) 22%,transparent),transparent); }
  small { display:flex; justify-content:space-between; align-items:baseline; gap:5px; font-size:11px; color:var(--txt3); font-variant-numeric:tabular-nums; }
  small span:last-child { white-space:nowrap; }
  @media (prefers-reduced-motion: reduce) { i { display:none; } }
</style>
