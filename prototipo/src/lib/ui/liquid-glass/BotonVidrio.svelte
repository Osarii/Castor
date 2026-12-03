<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';
  import LiquidGlass, { type GlassOptions } from './LiquidGlass.svelte';

  let {
    children, elemento = $bindable(), class: classes, type = 'button',
    material, appearance, radius = 9999, refraction, bezel, blur, saturation, brightness,
    dispersion, fallbackBlur, mode, interactive, motion, tint,
    ...attrs
  }: Omit<HTMLButtonAttributes, 'children'> & GlassOptions & {
    children: Snippet;
    elemento?: HTMLButtonElement;
  } = $props();
</script>

<button {...attrs} bind:this={elemento} {type} class={['boton-vidrio', classes]} data-liquid-glass-control>
  <LiquidGlass
    class="boton-vidrio-superficie"
    {material} {appearance} {radius} {refraction} {bezel} {blur} {saturation} {brightness}
    {dispersion} {fallbackBlur} {mode} {interactive} {motion} {tint}
    controlPadre
  >{@render children()}</LiquidGlass>
</button>

<style>
  .boton-vidrio {
    display: inline-grid;
    min-width: 44px;
    min-height: 44px;
    padding: 0;
    border: 0;
    border-radius: 9999px;
    background: transparent;
    color: inherit;
    font: inherit;
  }

  .boton-vidrio :global(.boton-vidrio-superficie) {
    place-items: center;
    padding: var(--lg-button-padding, 0 16px);
  }

  .boton-vidrio:disabled { opacity: .45; }

  .boton-vidrio:focus-visible {
    outline: 2px solid var(--focus-line);
    outline-offset: 4px;
  }
</style>
