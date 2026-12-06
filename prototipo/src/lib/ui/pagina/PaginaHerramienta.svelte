<script lang="ts">
  import type { Snippet } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import { aparecer, menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';

  let { titulo, descripcion, controles, principal, secundarias, tarjetaEstado, metricas, children, ocupado = false }: {
    titulo?: string; descripcion?: string; controles?: Snippet; principal?: Snippet; secundarias?: Snippet;
    tarjetaEstado?: Snippet; metricas?: Snippet; children: Snippet; ocupado?: boolean;
  } = $props();
  function entrar(nodo: HTMLElement, retraso: number) {
    if (document.activeElement !== document.body && document.activeElement?.matches(':focus-visible')) return;
    return aparecer(nodo, movimientoReducido()
      ? { vars: { opacidad: 0 }, dur: .12, fundirReducido: true }
      : { vars: { y: 4, opacidad: 0 }, dur: .22, retraso });
  }
</script>

{#if titulo || controles || principal || secundarias}
<BarraHerramientas {titulo} subtitulo={descripcion}>
  {@render controles?.()}
  {#if secundarias}
    <details class="popover-vista" use:plegable={{ popover: true, efecto: menu }}>
      <summary class="control-vista icono-vista" aria-label="Más acciones" title="Más acciones">…</summary>
      <div class="contenido-popover-vista acciones">{@render secundarias()}</div>
    </details>
  {/if}
  {@render principal?.()}
</BarraHerramientas>
{/if}

<div class="pagina-herramienta" aria-busy={ocupado}>
  {#if tarjetaEstado}<div class="estado" use:entrar={0}>{@render tarjetaEstado()}</div>{/if}
  {#if metricas}<div class="metricas" use:entrar={.02}>{@render metricas()}</div>{/if}
  <div class="contenido-herramienta" use:entrar={.04}>{@render children()}</div>
</div>

<style>
  .pagina-herramienta { display:grid; align-content:start; gap:14px; width:min(100%, 1100px); margin-inline:auto; padding:clamp(12px, 2.5cqi, 24px); box-sizing:border-box; }
  .estado:empty { display:none; }
  .metricas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%, 155px),1fr)); gap:12px; }
  .contenido-herramienta { display:grid; gap:14px; min-width:0; }
  .acciones { display:grid; gap:4px; }
  .acciones :global(button) { justify-self:stretch; text-align:start; }
  summary { font-size:1.3rem; justify-content:center; }
</style>
