<script lang="ts">
  import Icono from './Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { navegarPestanas } from './listaEscritorio';
  import { segmentado } from './movimiento';

  let { etiqueta, filas, activa, seleccionar, panel }: {
    etiqueta: string; filas: readonly { id: string; titulo: string; icono?: NombreIcono; cantidad?: number; ayuda?: string }[];
    activa: string; seleccionar: (id: string, evento: MouseEvent) => void;
    panel?: string;
  } = $props();
  let enfocada = $state<string>();
  const entrada = $derived(enfocada ?? (filas.some(f => f.id === activa) ? activa : filas[0]?.id));
</script>

<div class="pestanas-seccion" role="tablist" aria-label={etiqueta} use:navegarPestanas use:segmentado={{ valor: activa, subrayado: true, rapido: true }}
  onfocusout={e => { if (!e.currentTarget.contains(e.relatedTarget as Node | null)) enfocada = undefined; }}>
  {#each filas as fila (fila.id)}
    <button type="button" role="tab" data-fila class="pestana" data-medicion={`Cambiar de pestaña · ${fila.titulo}`}
      id={panel && `${panel}-${fila.id}`} aria-controls={panel} aria-selected={activa === fila.id}
      tabindex={entrada === fila.id ? 0 : -1} onfocus={() => enfocada = fila.id}
      title={fila.ayuda} onclick={e => seleccionar(fila.id, e)}>
      {#if fila.icono}<Icono nombre={fila.icono} />{/if}{fila.titulo}{#if fila.cantidad}<small>{fila.cantidad}</small>{/if}
    </button>
  {/each}
</div>

<style>
  .pestanas-seccion { display:flex; gap:12px; flex:none; align-items:stretch; padding:0 12px; overflow:auto; border-bottom:1px solid var(--linea); }
  .pestana { display:inline-flex; align-items:center; gap:6px; flex:none; white-space:nowrap; font-size:calc(13px * var(--escala-texto,1)); height:32px; padding:0 4px; color:var(--txt2); background:transparent; }
  .pestana :global(.ic) { width:15px; height:15px; }
  .pestana small { color:var(--txt2); font-size:.87em; font-weight:500; font-variant-numeric:tabular-nums; }
  .pestana:hover,.pestana[aria-selected='true'] { color:var(--txt); }
  .pestana[aria-selected='true'] { font-weight:550; box-shadow:inset 0 -2px var(--atn); }
  .pestanas-seccion:global([data-pastilla]) button[aria-selected='true'] { box-shadow:none; }
  .pestanas-seccion button:focus-visible { outline-offset:-2px; }
</style>
