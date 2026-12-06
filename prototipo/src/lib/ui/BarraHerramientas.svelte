<script lang="ts">
  import { getContext, type Snippet } from 'svelte';
  import './panelEscritorio.css';

  let { titulo, subtitulo, children, recorrido, local = false }: { titulo?: string; subtitulo?: string; children?: Snippet; recorrido?: string; local?: boolean } = $props();
  const cabecera = getContext<() => { destino: HTMLElement; titulo: string; ruta?: Snippet } | undefined>('quimera:cabecera-seccion');
  const sitio = $derived(titulo && !local ? cabecera?.() : undefined);
  let ancla: HTMLElement;
  let barra: HTMLElement;
  $effect(() => {
    if (!sitio) return;
    sitio.destino.append(barra);
    return () => { ancla.append(barra); };
  });
</script>

<div class="ancla" bind:this={ancla}>
<svelte:element this={titulo ? 'header' : 'div'} class="herramientas-escritorio" bind:this={barra}>
  {#if titulo}
    <div class="titulo-seccion">
      <h2>{#if sitio?.ruta}{@render sitio.ruta()}{:else}{sitio?.titulo ?? titulo}{/if}</h2>
      {#if subtitulo}<p data-recorrido={recorrido}>{subtitulo}</p>{/if}
    </div>
  {/if}
  <div class="herramientas-controles">{@render children?.()}</div>
</svelte:element>
</div>

<style>
  .titulo-seccion { min-width:0; }
  .ancla { display:contents; }
  p { margin:2px 0 0; color:var(--txt2); font-size:var(--f-sec); overflow-wrap:anywhere; }
</style>
