<script lang="ts">
  import { suave } from '$lib/ui/transicion';
  import Icono from '$lib/ui/Icono.svelte';
  import type { AvisoDb } from '../datos/tipos';
  let procesando = $state(false);

  let {
    aviso,
    onresolver,
    oncerrar,
    onverBandeja,
  }: {
    aviso: AvisoDb | null;
    onresolver: (id: string) => Promise<unknown>;
    oncerrar: () => void;
    onverBandeja: () => void;
  } = $props();

  async function resolver(id: string) {
    if (procesando) return;
    procesando = true;
    try { await onresolver(id); }
    finally { procesando = false; }
  }
</script>

{#if aviso}
  <aside transition:suave|global class="banner-real" role="alert" aria-live="polite">
    <div class="b-top">
      <span class="b-etq"><Icono nombre="campana" />Nuevo aviso</span>
      <button type="button" class="b-cerrar" aria-label="Cerrar aviso" onclick={oncerrar}>
        <Icono nombre="cerrar" />
      </button>
    </div>
    <p class="b-tit">{aviso.titulo}</p>
    {#if aviso.detalle}
      <p class="b-det">{aviso.detalle}</p>
    {/if}
    <div class="b-acc">
      <button type="button" class="b-pri" disabled={procesando} onclick={() => void resolver(aviso.id)}>
        {procesando ? 'Guardando…' : 'Marcar resuelto'}
      </button>
      <button type="button" class="b-ver" onclick={() => { oncerrar(); onverBandeja(); }}>
        Ver avisos
      </button>
    </div>
  </aside>
{/if}

<style>
  .banner-real {
    padding: 14px 16px;
    border-radius: 16px;
    background: var(--pri);
    color: var(--sobre-pri);
    box-shadow: var(--sombra-panel);
    display: grid;
    gap: 6px;
    animation:none;
  }
  .b-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .b-etq {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 0.71875rem var(--mono);
    color: var(--sobre-pri);
  }
  .b-etq :global(.ic) { width: 14px; height: 14px; }
  .b-cerrar {
    width: 44px;
    height: 44px;
    margin: -10px -10px -10px 0;
    display: grid;
    place-items: center;
    border-radius: 10px;
    color: var(--sobre-pri);
  }
  .b-tit { margin: 0; font-weight: 700; font-size: 0.90625rem; line-height: 1.3; }
  .b-det { margin: 0; font-size: 0.78125rem; opacity: 0.88; }
  .b-acc { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }
  .b-pri, .b-ver { min-height: 44px; padding: 0 14px; border-radius: 10px; font-size: 0.8125rem; font-weight: 600; }
  .b-pri { background: var(--secundario); color: var(--sobre-secundario); }
  .b-pri:disabled { opacity: 0.65; }
  .b-ver { color: var(--sobre-pri); text-decoration: underline; text-underline-offset: 3px; }
</style>
