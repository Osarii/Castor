<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cuadrosAscii } from './fondos';
  import { fondo, estadoFondo, iniciarFondo, seleccionarImagenFondo } from './fondos.svelte';
  import { escritorio } from './escritorio.svelte';
  import ImagenFondo from '$lib/modulos/escritorio/ImagenFondo.svelte';
  import { pantallaFisica } from '$lib/modulos/escritorio/fondoImagenServicio';
  import ReproductorFondoVideo from '$lib/modulos/fondo-video/ReproductorFondoVideo.svelte';
  let pantalla = $state(pantallaFisica());
  let visible = $state(true);
  let cuadro = $state(0);
  const cuadros = $derived(cuadrosAscii(fondo.ascii));
  const pausado = $derived(!visible || (escritorio.trabajos.every(v => v.minimizada) && escritorio.paneles.every(p => p.minimizada)));
  $effect(() => {
    if (estadoFondo.registro) seleccionarImagenFondo(fondo.ajuste, pantalla);
  });
  onMount(() => {
    iniciarFondo();
    const actualizar = () => visible = !document.hidden;
    actualizar();
    document.addEventListener('visibilitychange', actualizar);
    return () => document.removeEventListener('visibilitychange', actualizar);
  });
  $effect(() => {
    if (fondo.tipo !== 'ascii' || cuadros.length < 2 || pausado || movimientoReducido()) return;
    const reloj = setInterval(() => cuadro = (cuadro + 1) % cuadros.length, 350);
    return () => clearInterval(reloj);
  });
</script>

<svelte:window onresize={() => pantalla = pantallaFisica()} />

<div class="fondo-escritorio" aria-hidden="true" style:background={fondo.tipo === 'color' ? `var(--fondo-par-${fondo.color})` : 'transparent'}>
  {#if fondo.tipo === 'imagen' && estadoFondo.url}
    <ImagenFondo url={movimientoReducido() || pausado ? estadoFondo.quieto : estadoFondo.url} ajuste={fondo.ajuste} atenuacion={fondo.atenuacion} />
  {:else if fondo.tipo === 'ascii'}
    <pre>{cuadros[movimientoReducido() ? 0 : cuadro % cuadros.length] ?? ''}</pre>
  {/if}
  <ReproductorFondoVideo />
</div>

<style>
  .fondo-escritorio { position:absolute; inset:0; z-index:-1; overflow:hidden; pointer-events:none; contain:strict; }
  pre { position:absolute; inset:0; display:grid; place-content:center; margin:0; color:var(--txt); opacity:.6; font:clamp(10px,1.1vw,16px)/1.2 var(--mono); text-align:center; white-space:pre; }
  :global(:root[data-theme='light']) pre { color:var(--bg); }
</style>
