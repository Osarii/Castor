<script lang="ts">
  import Icono from '$lib/ui/Icono.svelte';
  import type { AvisoDb } from '../datos/tipos';

  let {
    aviso,
    onresolver,
    oncerrar,
    onverBandeja,
  }: {
    aviso: AvisoDb | null;
    onresolver: (id: string) => void;
    oncerrar: () => void;
    onverBandeja: () => void;
  } = $props();
</script>

{#if aviso}
  <aside class="banner-real" role="alert" aria-live="polite">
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
      <button type="button" class="b-pri" onclick={() => onresolver(aviso.id)}>
        Marcar resuelto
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
    background: var(--destacado);
    color: var(--destacado-tx);
    box-shadow: var(--sombra);
    display: grid;
    gap: 6px;
    animation: entra 0.2s var(--e-out);
  }
  .b-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .b-etq {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 11.5px var(--mono);
    color: var(--destacado-2);
  }
  .b-etq :global(.ic) { width: 14px; height: 14px; }
  .b-cerrar {
    width: 44px;
    height: 44px;
    margin: -10px -10px -10px 0;
    display: grid;
    place-items: center;
    border-radius: 10px;
    color: var(--destacado-tx);
  }
  .b-tit { margin: 0; font-weight: 700; font-size: 14.5px; line-height: 1.3; }
  .b-det { margin: 0; font-size: 12.5px; opacity: 0.88; }
  .b-acc { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 6px; }
  .b-pri, .b-ver { min-height: 44px; padding: 0 14px; border-radius: 10px; font-size: 13px; font-weight: 600; }
  .b-pri { background: var(--lima); color: var(--ac-on); }
  .b-ver { color: var(--destacado-2); text-decoration: underline; text-underline-offset: 3px; }
</style>
