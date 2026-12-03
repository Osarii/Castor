<script module lang="ts">
  import type { Appearance, Material, Mode, Motion } from './motor';

  export type GlassOptions = {
    material?: Material;
    appearance?: Appearance;
    refraction?: number;
    radius?: number;
    bezel?: number;
    blur?: number;
    saturation?: number;
    brightness?: number;
    dispersion?: number;
    fallbackBlur?: number;
    mode?: Mode;
    interactive?: boolean;
    motion?: Motion;
    tint?: string;
  };
</script>

<script lang="ts">
  import { onMount, type Snippet } from 'svelte';
  import { tema } from '$lib/estado/tema.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { contour, detectEngine, parseTint, rasterScale, resolveMode, sat, type Engine } from './motor';
  import { displacement, retainFilter, rim } from './mapas';
  import { interact } from './interaccion';

  let {
    children, as = 'span', class: classes, controlPadre = false,
    material = 'clear', appearance, radius = 23, refraction, bezel, blur = 1, saturation = 1.2,
    brightness = 1.05, dispersion = 0, fallbackBlur = 10, mode = 'auto',
    interactive = false, motion = 'full', tint,
  }: GlassOptions & { children: Snippet; as?: 'span' | 'div'; class?: string; controlPadre?: boolean } = $props();

  let node = $state<HTMLElement>();
  let dimensions = $state.raw({ width: 0, height: 0, dpr: 1 });
  let engine = $state<Engine>('webkit');
  let filterId = $state<string>();
  let reducedBySystem = $state(false);
  let solid = $state(false);

  const look = $derived(appearance ?? tema.actual);
  const shape = $derived(dimensions.width && dimensions.height ? contour(dimensions.width, dimensions.height, radius) : undefined);
  const scale = $derived(rasterScale(dimensions.width, dimensions.height, dimensions.dpr));
  const modeInUse = $derived(resolveMode(mode, engine));
  const rimImages = $derived(shape && !solid ? rim(shape, scale, look) : undefined);
  const validTint = $derived(parseTint(tint) ? tint : undefined);
  const lensFilter = $derived(filterId ? `url("#${filterId}") blur(${Math.max(0, blur)}px)` :
    `blur(${Math.max(0, fallbackBlur) / (material === 'regular' ? 2 : 1)}px) saturate(${Math.max(0, saturation)}) brightness(${Math.max(0, brightness)})`);

  onMount(() => {
    engine = detectEngine(navigator);
    const media = matchMedia('(prefers-reduced-motion: reduce)');
    const updateMotion = () => { reducedBySystem = media.matches; };
    const root = document.documentElement;
    const updateSolid = () => { solid = root.hasAttribute('data-solido') || root.classList.contains('solido'); };
    const observer = new MutationObserver(updateSolid);
    observer.observe(root, { attributes: true, attributeFilter: ['class', 'data-solido'] });
    updateMotion();
    updateSolid();
    media.addEventListener('change', updateMotion);
    return () => {
      observer.disconnect();
      media.removeEventListener('change', updateMotion);
    };
  });

  function measure(element: HTMLElement) {
    function update() {
      const width = element.offsetWidth, height = element.offsetHeight, dpr = window.devicePixelRatio;
      if (width !== dimensions.width || height !== dimensions.height || dpr !== dimensions.dpr) {
        dimensions = { width, height, dpr };
      }
    }
    const observer = new ResizeObserver(update);
    observer.observe(element, { box: 'border-box' });
    window.addEventListener('resize', update);
    update();
    return {
      destroy() {
        observer.disconnect();
        window.removeEventListener('resize', update);
      },
    };
  }

  $effect(() => {
    if (!node || !shape || solid || modeInUse !== 'refract') {
      filterId = undefined;
      return;
    }
    const { width, height, radius } = shape;
    const depth = Math.max(0, bezel ?? Math.min(32, width / 2, height / 2));
    const strength = Math.max(0, refraction ?? (node.parentElement?.closest('[data-liquid-glass]') ? 8 : 18));
    const spread = sat(dispersion);
    const chroma = material === 'regular' ? Math.max(0, saturation) : 1;
    const key = [width, height, radius, scale, depth, strength, spread, material, look, chroma].join('|');
    const filter = retainFilter(key, () => ({
      width, height, material, appearance: look, refraction: strength, dispersion: spread, saturation: chroma,
      field: displacement(shape, scale, depth),
    }));
    filterId = filter.id;
    return filter.release;
  });

  $effect(() => {
    if (!node || !interactive || motion === 'none') return;
    const control = (controlPadre ? node.closest('button') : node) ?? node;
    return interact(node, control, reducedBySystem || movimientoReducido() ? 'reduced' : motion);
  });
</script>

<svelte:element this={as}
  bind:this={node}
  use:measure
  class={['liquid-glass', classes]}
  data-liquid-glass
  data-appearance={look}
  data-material={material}
  data-tinted={validTint ? '' : undefined}
  data-refract={filterId ? '' : undefined}
  data-solid={solid ? '' : undefined}
  style:--lg-radius={`${Math.max(0, radius)}px`}
  style:--lg-clip={shape?.polygon}
  style:--lg-backdrop={lensFilter}
  style:--lg-tint={validTint}
>
  <span class="lig-lente" aria-hidden="true"></span>
  <span class="lig-tinte" aria-hidden="true"></span>
  <span class="lig-brillo" aria-hidden="true"></span>
  {#if rimImages}
    <span class="lig-aro" aria-hidden="true" style:inset-block={`-${rimImages.margin}px`}>
      {#each [...rimImages.shades, ...rimImages.highlights] as layer, index}
        <span
          class="lig-trazo"
          class:lig-reflejo={index >= rimImages.shades.length}
          style:left={`${layer.x}px`}
          style:width={`${layer.width}px`}
          style:--lg-mask={`url("${layer.url}")`}
        ></span>
      {/each}
    </span>
  {/if}
  <svelte:element this={as} class="lig-contenido">{@render children()}</svelte:element>
</svelte:element>

<style>
  .liquid-glass {
    position: relative;
    display: inline-grid;
    border-radius: var(--lg-radius);
    box-shadow: 0 2px 8px #0000001a, 0 8px 24px -6px #00000029;
    transform: var(--lg-transform, none);
    --lg-transform: none;
    --lg-glow: 0;
    --lg-glow-x: 50%;
    --lg-glow-y: 50%;
    --lg-glow-size: 65%;
    --lg-clip: none;
    --lg-tint: white;
    --lg-fill: #151c252b;
    --lg-regular-fill: #151c2580;
    --lg-frost-tint: 19%;
  }

  div.liquid-glass { display: grid; }

  .liquid-glass[data-appearance='light'] {
    --lg-fill: #ffffff32;
    --lg-regular-fill: #ffffff82;
    --lg-frost-tint: 15%;
  }

  .lig-lente, .lig-tinte, .lig-brillo, .lig-aro, .lig-trazo {
    position: absolute;
    pointer-events: none;
  }

  .lig-lente, .lig-tinte, .lig-brillo {
    inset: 0;
    border-radius: inherit;
    clip-path: var(--lg-clip, none);
  }

  .lig-lente {
    background: var(--lg-fill);
    -webkit-backdrop-filter: var(--lg-backdrop);
    backdrop-filter: var(--lg-backdrop);
  }

  .liquid-glass[data-material='regular'] > .lig-lente { background: var(--lg-regular-fill); }
  .liquid-glass[data-refract] > .lig-lente { background: transparent; }
  .liquid-glass[data-tinted] > .lig-tinte {
    background: color-mix(in srgb, var(--lg-tint) var(--lg-frost-tint), transparent);
  }

  /* El mismo filtro sirve para todos los tintes. El color multiplica la salida del lente. */
  .liquid-glass[data-refract][data-tinted] > .lig-tinte {
    background: color-mix(in srgb, var(--lg-tint) 15%, white);
    mix-blend-mode: multiply;
  }

  .lig-brillo {
    background: radial-gradient(ellipse var(--lg-glow-size) var(--lg-glow-size) at var(--lg-glow-x) var(--lg-glow-y), #fffc, transparent);
    opacity: var(--lg-glow, 0);
  }

  .lig-aro { inset-inline: 0; }
  .lig-trazo {
    inset-block: 0;
    background: black;
    -webkit-mask: var(--lg-mask) 0 0 / 100% 100%;
    mask: var(--lg-mask) 0 0 / 100% 100%;
  }

  .lig-reflejo { background: color-mix(in srgb, var(--lg-tint, white) 55%, white); }
  /* Vidrio oscuro: sin aro ni destello blancos, solo el cuerpo empañado. */
  .liquid-glass[data-appearance='dark'] > .lig-aro,
  .liquid-glass[data-appearance='dark'] > .lig-brillo { display: none; }
  .lig-contenido { position: relative; display: grid; place-self: stretch; place-items: inherit; min-width: 0; }
  .liquid-glass[data-solid] > .lig-lente { background: var(--panel); -webkit-backdrop-filter: none; backdrop-filter: none; }
  .liquid-glass[data-solid] > .lig-tinte, .liquid-glass[data-solid] > .lig-brillo { display: none; }

  @media (forced-colors: active) {
    .lig-lente { border: 1px solid ButtonText; -webkit-backdrop-filter: none; backdrop-filter: none; }
    .lig-aro, .lig-tinte, .lig-brillo { display: none; }
  }
</style>
