<script lang="ts">
  import { onMount } from 'svelte';
  import { movimientoReducido } from '$lib/estado/accesibilidad.svelte';
  import { cuadrosAscii } from './fondos';
  import { fondo, estadoFondo, iniciarFondo } from './fondos.svelte';
  import { escritorio } from './escritorio.svelte';
  let visible = $state(true);
  let cuadro = $state(0);
  const cuadros = $derived(cuadrosAscii(fondo.ascii));
  const pausado = $derived(!visible || (escritorio.trabajos.every(v => v.minimizada) && escritorio.paneles.every(p => p.minimizada)));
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

<div class="fondo-escritorio" aria-hidden="true" style:background={fondo.tipo === 'color' ? `var(--fondo-par-${fondo.color})` : 'transparent'}>
  {#if fondo.tipo === 'imagen' && estadoFondo.url}
    <img src={movimientoReducido() || pausado ? estadoFondo.quieto : estadoFondo.url} alt="" class:contener={fondo.ajuste === 'contener'} class:centrar={fondo.ajuste === 'centrar'} />
    <div class="velo" style:opacity={fondo.atenuacion / 100}></div>
  {:else if fondo.tipo === 'ascii'}
    <pre>{cuadros[movimientoReducido() ? 0 : cuadro % cuadros.length] ?? ''}</pre>
  {/if}
</div>

<style>
  .fondo-escritorio { position:absolute; inset:0; z-index:-1; overflow:hidden; pointer-events:none; }
  img { width:100%; height:100%; object-fit:cover; } img.contener { object-fit:contain; } img.centrar { object-fit:none; }
  .velo { position:absolute; inset:0; background:var(--bg); }
  :global(:root[data-theme='light']) .velo, :global(:root[data-tema='claro']) .velo { display:none; }
  pre { position:absolute; inset:0; display:grid; place-content:center; margin:0; color:var(--txt); opacity:.6; font:clamp(10px,1.1vw,16px)/1.2 var(--mono); text-align:center; white-space:pre; }
  :global(:root[data-theme='light']) pre { color:var(--bg); }
</style>
