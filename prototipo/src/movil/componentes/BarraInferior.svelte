<script lang="ts">
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';

  export type DestinoBarra = {
    id: string;
    etiqueta: string;
    icono: NombreIcono;
    insignia?: number;
  };

  let {
    items,
    activo,
    onelegir,
  }: {
    items: readonly DestinoBarra[];
    activo: string;
    onelegir: (id: string) => void;
  } = $props();
</script>

<nav class="barra-inf" aria-label="Navegación principal">
  <div class="barra-inner">
    {#each items as item (item.id)}
      {@const isOn = activo === item.id}
      <button
        type="button"
        class="tab-inf"
        class:activa={isOn}
        aria-current={isOn ? 'page' : undefined}
        onclick={() => onelegir(item.id)}
      >
        <span class="ic-wrap">
          <Icono nombre={item.icono} />
          {#if item.insignia && item.insignia > 0}
            <span class="insignia" aria-label={`${item.insignia} pendientes`}>{item.insignia}</span>
          {/if}
        </span>
        <span class="etq">{item.etiqueta}</span>
      </button>
    {/each}
  </div>
</nav>

<style>
  .barra-inf {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 0;
    z-index: 30;
    background: var(--panel);
    border-top: 1px solid var(--linea);
    box-shadow: 0 -4px 18px -10px rgba(0, 0, 0, 0.2);
    padding: 6px calc(10px + env(safe-area-inset-right)) calc(6px + env(safe-area-inset-bottom)) calc(10px + env(safe-area-inset-left));
  }
  .barra-inner {
    max-width: 480px;
    margin-inline: auto;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 4px;
  }
  .tab-inf {
    min-height: 50px;
    padding: 6px 4px;
    border-radius: 13px;
    color: var(--txt2);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 3px;
    font-size: 0.71875rem;
    font-weight: 500;
    transition: background-color 0.16s, color 0.16s;
  }
  .tab-inf:hover { background: var(--hover); color: var(--txt); }
  .tab-inf.activa {
    background: var(--prif);
    color: var(--pri);
    font-weight: 700;
  }
  :global([data-theme='dark']) .tab-inf.activa {
    background: var(--prif);
    color: var(--pri);
  }
  .ic-wrap { position: relative; display: grid; place-items: center; }
  .insignia {
    position: absolute;
    top: -6px;
    right: -11px;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 99px;
    background: var(--atn);
    color: #fff;
    font: 700 0.65625rem var(--mono);
    display: grid;
    place-items: center;
  }
  .etq { line-height: 1.15; text-align: center; overflow-wrap: anywhere; }
</style>
