<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';
  import FiguraProyecto from '$lib/modulos/hoy/FiguraProyecto.svelte';
  import Anillo from './Anillo.svelte';
  import Camino from './Camino.svelte';

  /** La figura a la izquierda y un camino por cada dato. En angosto, los datos van abajo. */
  let { ancho, lados, numero, filas, final }: {
    ancho: number; lados: readonly TonoLado[]; numero?: string | number;
    filas: readonly { titulo: string; dice: string; tono?: 'luz' | 'rojo' | 'corte' | 'quieto' | 'firme' }[];
    /** Lo que va al final del camino, a la derecha. Recibe su posición. */
    final?: Snippet<[number, number]>;
  } = $props();
  const angosto = $derived(ancho < 520);
  const alto = $derived(Math.max(236, filas.length * 78 + 20));
  const cy = $derived(angosto ? 110 : alto / 2);
  const cx = $derived(angosto ? ancho / 2 : 112);
  const fin = $derived(ancho - (final && ancho >= 640 ? 190 : 14));
  const y = (i: number) => cy + (i - (filas.length - 1) / 2) * 78;
  const y0 = (i: number) => cy + (i - (filas.length - 1) / 2) * Math.min(50, 120 / filas.length);
</script>

<div class="plano" style:min-height={angosto ? undefined : `${alto}px`}>
  <svg width={ancho} height={angosto ? 220 : alto} aria-hidden="true">
    <Anillo {cx} {cy} radio={86} />
    {#if !angosto}{#each filas as f, i (i)}
      <Camino puntos={[[222, y0(i)], [234 + Math.abs(y(i) - y0(i)) * .7, y(i)], [fin, y(i)]]} tono={f.tono} retraso={1 + i * .35} />
    {/each}{#if final && ancho >= 640}{@render final(fin + 14, cy)}{/if}{/if}
  </svg>
  <div class="figura" style:left="{cx}px" style:top="{cy}px"><FiguraProyecto {lados} cambia centro={numero !== undefined && numero !== ''} />{#if numero !== undefined}<b>{numero}</b>{/if}</div>
  <dl class:angosto>
    {#each filas as f, i (i)}
      <div style:top={angosto ? undefined : `${y(i) - 35}px`} style:width={angosto ? undefined : `${fin - 300}px`}><dt>{f.titulo}</dt><dd class:rojo={f.tono === 'corte' || f.tono === 'rojo'}>{f.dice}</dd></div>
    {/each}
  </dl>
</div>

<style>
  .plano { position:relative; }
  svg { display:block; overflow:visible; }
  .figura { position:absolute; display:grid; place-items:center; width:158px; transform:translate(-50%,-50%); }
  .figura > :global(*) { grid-area:1/1; }
  b { font:700 46px/1 var(--titulo); color:var(--hoy-titulo); font-variant-numeric:tabular-nums; }
  dl { margin:0; }
  dl div { position:absolute; left:276px; display:grid; gap:15px; min-width:0; }
  dt, dd { margin:0; overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  dt { font-size:17px; font-weight:600; line-height:24px; color:var(--txt); }
  dd { font-size:14px; line-height:20px; color:var(--txt2); }
  .rojo { color:var(--hoy-rojo-texto); }
  .angosto { display:grid; gap:10px; margin-top:10px; }
  .angosto div { position:static; gap:0; }
  .angosto :is(dt,dd) { white-space:normal; overflow-wrap:anywhere; }
</style>
