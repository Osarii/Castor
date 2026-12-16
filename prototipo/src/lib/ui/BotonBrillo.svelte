<script lang="ts">
  /**
   * Versión quieta de compatibilidad (sin border glow: decisión de Jared, 2026-12-16).
   * Mantiene la firma de props para no romper contratos, renderizando un botón normal con su variante.
   */
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import type { ParColoresBrillo } from './movimiento';

  interface Props extends HTMLButtonAttributes {
    activar?: 'hover' | 'siempre';
    duracion?: number;
    colores?: ParColoresBrillo;
    variante?: 'marca' | 'estado' | 'neutro';
    children?: Snippet;
  }

  let {
    variante = 'marca',
    type = 'button',
    class: claseExtra = '',
    disabled = false,
    children,
    ...resto
  }: Props = $props();
</script>

<button
  {type}
  {disabled}
  class="control-vista boton-quieto {claseExtra}"
  class:primaria-vista={variante === 'marca'}
  data-variante={variante}
  {...resto}
>
  {@render children?.()}
</button>

<style>
  .boton-quieto {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.5em;
    padding: 0.65em 1.25em;
    border: 1px solid var(--linea2);
    border-radius: var(--r-control);
    font: inherit;
    font-weight: 550;
    line-height: 1;
    white-space: nowrap;
    cursor: pointer;
  }

  .boton-quieto[data-variante='estado'] {
    background: color-mix(in srgb, var(--ok) 14%, var(--panel));
    color: var(--ok);
    border-color: color-mix(in srgb, var(--ok) 40%, var(--linea));
  }

  .boton-quieto[data-variante='neutro'] {
    background: var(--campo);
    color: var(--txt);
    border-color: var(--linea2);
  }

  .boton-quieto:hover:not(:disabled) {
    border-color: var(--linea2);
    background: var(--hover);
  }

  .boton-quieto[data-variante='marca']:hover:not(:disabled) {
    background: color-mix(in srgb, var(--pri) 90%, var(--txt));
  }

  .boton-quieto:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 2px;
  }

  .boton-quieto:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }
</style>
