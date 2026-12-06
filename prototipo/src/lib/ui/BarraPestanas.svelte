<script lang="ts">
  import Icono from './Icono.svelte';
  import type { NombreIcono } from '$lib/iconos';
  import { navegarPestanas } from './listaEscritorio';
  import { segmentado } from './movimiento';

  let { etiqueta, filas, activa, seleccionar }: {
    etiqueta: string; filas: readonly { id: string; titulo: string; icono?: NombreIcono }[];
    activa: string; seleccionar: (id: string, evento: MouseEvent) => void;
  } = $props();
</script>

<nav class="pestanas-seccion" aria-label={etiqueta} use:navegarPestanas use:segmentado={{ valor: activa, subrayado: true }}>
  {#each filas as fila (fila.id)}
    <button type="button" data-fila class="pestana" data-medicion={`Cambiar de pestaña · ${fila.titulo}`} aria-pressed={activa === fila.id} onclick={e => seleccionar(fila.id, e)}>
      {#if fila.icono}<Icono nombre={fila.icono} />{/if}{fila.titulo}
    </button>
  {/each}
</nav>

<style>
  .pestanas-seccion { display:flex; gap:12px; flex:none; align-items:stretch; padding:0 12px; overflow:auto; border-bottom:1px solid var(--linea); }
  .pestana { display:inline-flex; align-items:center; gap:6px; flex:none; white-space:nowrap; font-size:calc(13px * var(--escala-texto,1)); height:32px; padding:0 4px; color:var(--txt2); background:transparent; }
  .pestana :global(.ic) { width:15px; height:15px; }
  .pestana:hover,.pestana[aria-pressed='true'] { color:var(--txt); }
  .pestana[aria-pressed='true'] { font-weight:550; box-shadow:inset 0 -2px var(--atn); }
  .pestanas-seccion:global([data-pastilla]) button[aria-pressed='true'] { box-shadow:none; }
  .pestanas-seccion button:focus-visible { outline-offset:-2px; }
</style>
