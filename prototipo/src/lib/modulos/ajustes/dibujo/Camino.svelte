<script lang="ts">
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { recorrer } from '$lib/ui/movimiento';
  import { trazoDe } from './piezas';

  let { puntos, tono = 'luz', retraso = 1 }: {
    puntos: readonly [number, number][];
    /** luz: un tramo lo recorre. rojo: lo mismo, porque algo te necesita. corte: el tramo rojo no llega y se devuelve. quieto y firme: sin tramo. */
    tono?: 'luz' | 'rojo' | 'corte' | 'quieto' | 'firme'; retraso?: number;
  } = $props();
  const d = $derived(trazoDe(puntos));
  const inicio = $derived(puntos[0]), fin = $derived(puntos[puntos.length - 1]);
  const anda = $derived(tono === 'luz' || tono === 'rojo' || tono === 'corte');
  let tramo = $state<SVGPathElement>();
  $effect(() => {
    if (!tramo || movimientoReducido()) return;
    void d;
    const marcha = recorrer(tramo, tono === 'corte'
      ? { largo: .26, dur: 2.2, pausa: 1, retraso, vuelve: .56 }
      : { largo: .26, dur: 2.2, pausa: .7, retraso });
    // Con la ventana sin foco se queda donde está.
    const seguir = () => {
      const quieta = document.documentElement.hasAttribute('data-ventana-inactiva');
      for (const animacion of tramo?.getAnimations() ?? []) quieta ? animacion.pause() : animacion.play();
    };
    const foco = new MutationObserver(seguir);
    foco.observe(document.documentElement, { attributes: true, attributeFilter: ['data-ventana-inactiva'] });
    if (document.documentElement.hasAttribute('data-ventana-inactiva')) seguir();
    return () => { foco.disconnect(); marcha.matar(); };
  });
</script>

<path class="camino" class:firme={tono === 'firme'} {d} />
{#if anda}<path class="tramo" class:rojo={tono !== 'luz'} bind:this={tramo} {d} />{/if}
<path class="salida" d={`M${inicio[0] - 6} ${inicio[1]}l6 -6 6 6 -6 6z`} />
<path class="nodo" class:rojo={tono === 'rojo' || tono === 'corte'} class:apagado={tono === 'quieto'} d={`M${fin[0] - 9} ${fin[1]}l9 -9 9 9 -9 9z`} />

<style>
  .camino,.tramo { fill:none; stroke-width:7; stroke-linejoin:miter; }
  .camino { stroke:var(--aj-camino); }
  .camino.firme { stroke:var(--aj-camino-firme); }
  .tramo { stroke:var(--figura-lista); }
  .tramo.rojo { stroke:var(--figura-atencion); }
  .salida { fill:var(--aj-camino); }
  .nodo { fill:var(--aj-fondo); stroke:var(--figura-lista); stroke-width:3; }
  .nodo.rojo { stroke:var(--figura-atencion); }
  .nodo.apagado { stroke:var(--aj-camino); }
</style>
