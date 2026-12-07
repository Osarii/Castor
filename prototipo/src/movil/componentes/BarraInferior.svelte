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
    background: var(--bg);
    border-top: 3px solid var(--txt);
    box-shadow: none;
    padding: 6px calc(10px + env(safe-area-inset-right)) calc(6px + env(safe-area-inset-bottom)) calc(10px + env(safe-area-inset-left));
  }
  .barra-inner {
    max-width: 480px;
    margin-inline: auto;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0;
  }
  .tab-inf {
    min-height: 54px;
    padding: 6px 4px;
    border-radius: 0;
    color: var(--txt2);
    display: grid;
    justify-items: center;
    align-content: center;
    gap: 4px;
    font-size: 0.625rem;
    font-weight: 800;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    transition:none;
  }
  .tab-inf + .tab-inf { border-left: 1px solid var(--linea); }
  .tab-inf:hover { background: var(--hover); color: var(--txt); }
  .tab-inf.activa {
    background: var(--panel-2);
    color: var(--txt);
    font-weight: 700;
    box-shadow: inset 0 -5px 0 var(--pri);
  }
  .ic-wrap { position: relative; display: grid; place-items: center; }
  .insignia {
    position: absolute;
    top: -6px;
    right: -11px;
    min-width: 18px;
    height: 18px;
    padding: 0 5px;
    border-radius: 0;
    background: var(--pri);
    color: #fff;
    font: 700 0.65625rem var(--mono);
    display: grid;
    place-items: center;
  }
  .etq { line-height: 1.15; text-align: center; overflow-wrap: anywhere; }
</style>
