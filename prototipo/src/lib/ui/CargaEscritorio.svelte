<script lang="ts">
  import { getContext, type Snippet } from 'svelte';
  import { REINTENTAR_VISTA, vigilarEsqueleto } from '$lib/shell/cargaVistaModelo';
  import FalloVista from '$lib/shell/FalloVista.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { demoraEsqueleto } from './movimiento/cambioVistaModelo';
  import { bucleLineal } from './movimiento';

  let { mensaje, forma = 'filas', desde, children }: {
    mensaje: string; forma?: 'filas' | 'inspector' | 'cifra'; desde?: number;
    /** Silueta propia de la página, en lugar de las barras. */
    children?: Snippet;
  } = $props();
  let visible = $state(false);
  let agotado = $state(false);
  let brillo = $state<HTMLElement>();
  const reintentar = getContext<(() => void) | undefined>(REINTENTAR_VISTA);
  const seccionVisible = getContext<(() => boolean) | undefined>('quimera:seccion-visible');
  $effect(() => {
    if (!visible || !reintentar || seccionVisible?.() === false || forma === 'cifra') return;
    return vigilarEsqueleto(() => { agotado = true; });
  });
  $effect(() => {
    const demora = demoraEsqueleto(desde == null ? 0 : performance.now() - desde);
    if (demora <= 0) { visible = true; return; }
    visible = false;
    const reloj = setTimeout(() => { visible = true; }, demora);
    return () => clearTimeout(reloj);
  });
  $effect(() => {
    if (!brillo || movimientoReducido()) return;
    const pasos = 20;
    const cuadros = Array.from({ length: pasos + 1 }, (_, i) => {
      const t = i / pasos;
      const e = t < .5 ? 2 * t * t : 1 - (-2 * t + 2) ** 2 / 2;
      const x = -110 + 380 * e;
      const escala = .95 + .3 * Math.sin(Math.PI * t);
      const opacidad = .72 * Math.sin(Math.PI * t) ** .7;
      return { offset: t, transform: `translateX(${x.toFixed(1)}%) scaleX(${escala.toFixed(3)})`, opacity: Number(opacidad.toFixed(3)) };
    });
    const ciclo = bucleLineal(brillo, cuadros, 1.75);
    if (!ciclo) return;
    const doc = brillo.ownerDocument;
    const sincronizar = () => { if (doc.hidden) ciclo.pause(); else ciclo.play(); };
    doc.addEventListener('visibilitychange', sincronizar);
    sincronizar();
    return () => { doc.removeEventListener('visibilitychange', sincronizar); ciclo.cancel(); };
  });
</script>

{#if agotado && reintentar}
  <FalloVista mensaje="La carga tardó demasiado." error={`${mensaje} La vista sigue esperando una respuesta.`} {reintentar} />
{:else if visible}
  <span role="status" class="solo-lectores">{mensaje}</span>
  {#if children}<div aria-hidden="true">{@render children()}</div>{:else}<span class="carga {forma}" aria-hidden="true">
    <i></i>{#if forma !== 'cifra'}<i></i><i></i>{/if}
    <b bind:this={brillo}></b>
  </span>{/if}
{/if}

<style>
  .carga { position:relative; display:grid; gap:7px; padding:8px; overflow:hidden; }
  i { display:block; height:29px; border-radius:var(--r-control); background:var(--panel-2); }
  .inspector { padding:14px; }
  .inspector i { width:72%; height:12px; }
  .inspector i:first-child { width:55%; height:17px; }
  i:nth-child(2) { width:85%; }
  .cifra { display:inline-block; vertical-align:middle; width:4ch; padding:0; border-radius:4px; }
  .cifra i { height:10px; }
  b { position:absolute; inset:0 auto 0 0; width:42%; opacity:0; pointer-events:none; background:linear-gradient(90deg,transparent,color-mix(in srgb,var(--carga-brillo) 65%,transparent) 28%,var(--carga-brillo) 50%,color-mix(in srgb,var(--carga-brillo) 65%,transparent) 72%,transparent); }
</style>
