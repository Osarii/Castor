<script lang="ts">
  import type { NombreIcono } from '$lib/iconos';
  import Icono from '$lib/ui/Icono.svelte';
  import Logo from '$lib/ui/Logo.svelte';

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
    oncastor,
  }: {
    items: readonly DestinoBarra[];
    activo: string;
    onelegir: (id: string) => void;
    oncastor?: () => void;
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
  {#if oncastor}
    <button type="button" class="boton-castor" aria-label="Nuevo trabajo con Castor" onclick={oncastor}>
      <span aria-hidden="true"><Logo /></span>
    </button>
  {/if}
</nav>

<style>
  .barra-inf {
    position: fixed;
    left: 50%;
    bottom: calc(14px + env(safe-area-inset-bottom));
    transform: translateX(-50%);
    z-index: 30;
    width: min(452px, calc(100% - 28px));
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .barra-inner {
    flex: 1;
    min-width: 0;
    background: var(--m-elevado);
    border: 1px solid #38322c;
    border-radius: 999px;
    padding: 5px;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 2px;
  }
  .tab-inf {
    min-height: 50px;
    padding: 5px 1px;
    border-radius: 999px;
    color: var(--txt2);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 3px;
    font-size: 10.5px;
    font-weight: 500;
    transition: background-color 0.16s, color 0.16s;
  }
  .tab-inf:hover { background: var(--hover); color: var(--txt); }
  .tab-inf.activa {
    background: #363029;
    color: var(--m-acento);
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
    font: 700 10.5px var(--mono);
    display: grid;
    place-items: center;
  }
  .etq { line-height: 1; }
  .boton-castor {
    width: 58px;
    height: 58px;
    flex: none;
    border-radius: 50%;
    background: var(--m-texto);
    display: grid;
    place-items: center;
  }
  .boton-castor span { width: 40px; height: 40px; }
</style>
