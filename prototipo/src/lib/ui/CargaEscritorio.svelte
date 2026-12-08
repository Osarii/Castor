<script lang="ts">
  import { getContext } from 'svelte';
  import { REINTENTAR_VISTA, vigilarEsqueleto } from '$lib/shell/cargaVistaModelo';
  import FalloVista from '$lib/shell/FalloVista.svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { demoraEsqueleto } from './movimiento/cambioVistaModelo';
  import { bucleLineal } from './movimiento';

  let { mensaje, forma = 'filas', desde }: {
    mensaje: string; forma?: 'filas' | 'inspector' | 'cifra'; desde?: number;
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
    const ciclo = bucleLineal(brillo, [
      { offset: 0, transform: 'translateX(-100%)', opacity: 0 },
      { offset: .2, opacity: .65 }, { offset: .7, opacity: .65 },
      { offset: 1, transform: 'translateX(350%)', opacity: 0 },
    ], 1.6);
    return () => ciclo?.cancel();
  });
</script>

{#if agotado && reintentar}
  <FalloVista mensaje="La carga tardó demasiado." error={`${mensaje} La vista sigue esperando una respuesta.`} {reintentar} />
{:else if visible}
  <span role="status" class="solo-lectores">{mensaje}</span>
  <span class="carga {forma}" aria-hidden="true">
    <i></i>{#if forma !== 'cifra'}<i></i><i></i>{/if}
    <b bind:this={brillo}></b>
  </span>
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
  b { position:absolute; inset:0 auto 0 0; width:30%; opacity:0; pointer-events:none; background:linear-gradient(90deg,transparent,var(--carga-brillo),transparent); }
</style>
