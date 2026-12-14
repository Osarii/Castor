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
        ? ['#A8B64F', '#E5E1E6']
        : variante === 'neutro'
          ? ['#252D40', '#E5E1E6']
          : ['#992F3D', '#E5E1E6']),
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
    border-radius: 9999px;
    background: #171c26;
    color: #e5e1e6;
    font: inherit;
    font-weight: 500;
    line-height: 1;
    letter-spacing: -0.01em;
    white-space: nowrap;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
    box-shadow:
      inset 0 0 0 1px rgb(229 225 230 / 0.1),
      0 2px 10px rgb(0 0 0 / 0.35);
    --glow-ring: max(1px, 0.085em);
    --glow-blur: 0.072em;
    --glow-haze: 0.145em;
  }

  .boton-brillo[data-variante='marca'] {
    background: #23141a;
    color: #ffffff;
  }

  .boton-brillo[data-variante='estado'] {
    background: #1b221a;
    color: #e5e1e6;
  }

  .boton-brillo[data-variante='neutro'] {
    background: #1d2433;
    color: #e5e1e6;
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
