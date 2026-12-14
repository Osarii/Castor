<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import { bordeBrillo, type ParColoresBrillo } from './movimiento';
  import { DURACION_BRILLO_DEFECTO } from './movimiento/bordeBrilloModelo';

  interface Props extends HTMLButtonAttributes {
    /** 'hover' (por defecto): mantiene un brillo sereno y recorre el borde al pasar el cursor o enfocar. */
    activar?: 'hover' | 'siempre';
    /** Segundos por vuelta completa (por defecto 8.5 s). */
    duracion?: number;
    /** Par de colores del borde luminoso: [primario, secundario]. */
    colores?: ParColoresBrillo;
    /** Variante visual adaptada a la paleta de Quimera. */
    variante?: 'marca' | 'estado' | 'neutro';
    children?: Snippet;
  }

  let {
    activar = 'hover',
    duracion = DURACION_BRILLO_DEFECTO,
    colores,
    variante = 'marca',
    type = 'button',
    class: claseExtra = '',
    disabled = false,
    children,
    ...resto
  }: Props = $props();

  const coloresEfectivos = $derived<ParColoresBrillo>(
    colores ??
      (variante === 'estado'
        ? ['#A8B64F', '#D1DF6C']
        : variante === 'neutro'
          ? ['#4F6394', '#E5E1E6']
          : ['#992F3D', '#D94B5E']),
  );
</script>

<button
  {type}
  {disabled}
  class="boton-brillo {claseExtra}"
  data-variante={variante}
  use:bordeBrillo={{ activar, duracion, colores: coloresEfectivos, deshabilitado: Boolean(disabled) }}
  {...resto}
>
  <span class="brillo-capa" data-capa="halo" aria-hidden="true">
    <span class="brillo-aro"></span>
  </span>
  <span class="brillo-capa" data-capa="resplandor" aria-hidden="true">
    <span class="brillo-aro"></span>
  </span>
  <span class="brillo-capa" aria-hidden="true">
    <span class="brillo-aro"></span>
  </span>
  <span class="brillo-etiqueta">
    {@render children?.()}
  </span>
</button>

<style>
  .boton-brillo {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.5em;
    padding: 0.72em 1.55em;
    border: 0;
    border-radius: 10px;
    background: rgba(153, 47, 61, 0.2);
    color: #e6828e;
    font: inherit;
    font-weight: 500;
    line-height: 1;
    letter-spacing: -0.01em;
    white-space: nowrap;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
    box-shadow: inset 0 0 0 1px rgba(153, 47, 61, 0.36);
    --glow-ring: max(1.2px, 0.08em);
    --glow-blur: 0.06em;
    --glow-haze: 0.12em;
  }

  .boton-brillo[data-variante='marca'] {
    background: rgba(153, 47, 61, 0.2);
    color: #e6828e;
    box-shadow: inset 0 0 0 1px rgba(153, 47, 61, 0.36);
  }

  .boton-brillo[data-variante='estado'] {
    background: rgba(168, 182, 79, 0.16);
    color: #a8b64f;
    box-shadow: inset 0 0 0 1px rgba(168, 182, 79, 0.34);
  }

  .boton-brillo[data-variante='neutro'] {
    background: rgba(42, 51, 72, 0.9);
    color: #e5e1e6;
    box-shadow: inset 0 0 0 1px rgba(229, 225, 230, 0.14);
  }

  .boton-brillo:focus-visible {
    outline: 2px solid rgb(229 225 230 / 0.7);
    outline-offset: 3px;
  }

  .boton-brillo:disabled {
    cursor: not-allowed;
    opacity: 0.5;
  }

  .brillo-etiqueta {
    position: relative;
    z-index: 1;
    display: inline-flex;
    align-items: center;
    gap: inherit;
  }

  .brillo-capa {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    mix-blend-mode: plus-lighter;
  }

  .brillo-capa[data-capa='resplandor'] {
    filter: blur(var(--glow-blur));
  }

  .brillo-capa[data-capa='halo'] {
    filter: blur(var(--glow-haze));
    opacity: 0.45;
  }

  .brillo-aro {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    padding: var(--glow-ring);
    background: var(--glow-arcs, none);
    -webkit-mask:
      linear-gradient(#000 0 0) content-box,
      linear-gradient(#000 0 0);
    -webkit-mask-composite: xor;
    mask:
      linear-gradient(#000 0 0) content-box exclude,
      linear-gradient(#000 0 0);
    mask-composite: exclude;
  }

  .brillo-capa[data-capa] .brillo-aro {
    inset: calc(var(--glow-ring) * -0.25);
    padding: calc(var(--glow-ring) * 1.5);
  }
</style>
