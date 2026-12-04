<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { NombreIcono } from '$lib/iconos';
  import CabeceraPanel from './CabeceraPanel.svelte';
  import './paginaPanel.css';

  let { titulo, detalle, icono, acciones, barra, children }: {
    titulo: string;
    detalle?: string;
    icono?: NombreIcono;
    acciones?: Snippet;
    barra?: Snippet;
    children: Snippet;
  } = $props();
</script>

<section class="pagina-panel" aria-label={titulo}>
  <CabeceraPanel {titulo} {detalle} {icono} {acciones} pagina />
  {#if barra}<div class="barra">{@render barra()}</div>{/if}
  <div class="contenido">{@render children()}</div>
</section>

<style>
  .pagina-panel { height: 100%; min-height: 0; display: flex; flex-direction: column; container: pagina / inline-size; }
  .barra { flex: none; padding: var(--s2) var(--s4); border-bottom: 1px solid var(--linea); }
  .contenido { flex: 1; min-height: 0; overflow: auto; display: grid; align-content: start; gap: var(--s4); padding: var(--s4); }
  @container pagina (max-width: 420px) {
    .barra, .contenido { padding-inline: var(--s3); }
  }
</style>
