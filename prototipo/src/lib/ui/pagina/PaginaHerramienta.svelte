<script lang="ts">
  import { getContext, type Snippet } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import BarraHerramientas from '$lib/ui/BarraHerramientas.svelte';
  import { aparecer, menu } from '$lib/ui/movimiento';
  import { plegable } from '$lib/ui/transicion';

  let { titulo, descripcion, controles, principal, secundarias, tarjetaEstado, metricas, children, ocupado = false, expandir = false, llenar = false, soloBarra = false, cabeceraLocal = false, sinEntrada = false, medirDesplazamiento }: {
    titulo?: string; descripcion?: string; controles?: Snippet; principal?: Snippet; secundarias?: Snippet;
    tarjetaEstado?: Snippet; metricas?: Snippet; children?: Snippet; ocupado?: boolean; expandir?: boolean; llenar?: boolean; soloBarra?: boolean; cabeceraLocal?: boolean; sinEntrada?: boolean; medirDesplazamiento?: string;
  } = $props();
  const animarEntrada = getContext<() => boolean>('quimera:movimiento-de-entrada');
  function entrar(nodo: HTMLElement, retraso: number) {
    if (sinEntrada) return;
    if (animarEntrada && !animarEntrada()) return;
    if (document.activeElement !== document.body && document.activeElement?.matches(':focus-visible')) return;
    return aparecer(nodo, movimientoReducido()
      ? { vars: { opacidad: 0 }, dur: .12, fundirReducido: true }
      : { vars: { y: 4, opacidad: 0 }, dur: .22, retraso });
  }
</script>

{#if titulo || controles || principal || secundarias}
<BarraHerramientas {titulo} local={cabeceraLocal} subtitulo={descripcion}>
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

{#if !soloBarra}
<div class="pagina-herramienta" class:expandir class:llenar aria-busy={ocupado} data-medir-desplazamiento={medirDesplazamiento}>
  {#if tarjetaEstado}<div class="estado" use:entrar={0}>{@render tarjetaEstado()}</div>{/if}
  {#if metricas}<div class="metricas" use:entrar={.02}>{@render metricas()}</div>{/if}
  <div class="contenido-herramienta" use:entrar={.04}>{@render children?.()}</div>
</div>
{/if}

<style>
  .pagina-herramienta { display:grid; align-content:start; gap:14px; width:min(100%, 1100px); margin-inline:auto; padding:clamp(12px, 2.5cqi, 24px); box-sizing:border-box; }
  .expandir,.llenar { width:100%; min-height:0; flex:1; }
  .expandir { overflow:auto; }
  .llenar { align-content:stretch; grid-template-rows:auto minmax(0,1fr); }
  .llenar .contenido-herramienta { min-height:0; }
  :global(.columnas-herramienta) { display:grid; align-items:start; gap:14px; grid-template-columns:minmax(0, 1fr) minmax(0, 2fr); min-width:0; }
  :global(.columnas-herramienta > :only-child) { grid-column:1 / -1; }
  :global(.columnas-herramienta > :first-child:not(:only-child)) { position:sticky; inset-block-start:0; max-height:min(55vh, 32rem); overflow:auto; }
  @container aplicacion (max-width:560px) {
    :global(.columnas-herramienta) { grid-template-columns:minmax(0, 1fr); }
    :global(.columnas-herramienta > :first-child:not(:only-child)) { position:static; max-height:16rem; }
  }
  .estado:empty,.metricas:empty,.contenido-herramienta:empty { display:none; }
  .metricas { display:grid; grid-template-columns:repeat(auto-fit,minmax(min(100%, 155px),1fr)); gap:12px; }
  .contenido-herramienta { display:grid; gap:14px; min-width:0; }
  .acciones { display:grid; gap:4px; }
  .acciones :global(button) { justify-self:stretch; text-align:start; }
  summary { font-size:1.3rem; justify-content:center; }
</style>
