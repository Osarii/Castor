<script lang="ts">
  import { untrack } from 'svelte';
  import { a } from '$lib/ui/movimiento';
  import { navegarFilas } from '$lib/ui/listaEscritorio';
  import { pestanasAjustes } from '$lib/shell/navegacionModelo';
  import { pantallasAjustes, type PestanaAjustes } from '$lib/shell/ajustesMenuModelo';

  let { pestana, pantalla, abrir, cerradas = [] }: { /** Opciones que no muestran sus pantallas porque todavía no se pueden usar. */ cerradas?: readonly PestanaAjustes[]; pestana: PestanaAjustes; pantalla?: string; abrir: (pestana: PestanaAjustes, pantalla?: string) => void } = $props();
  let menu: HTMLElement, guia: HTMLElement;
  let previo: number | undefined;

  function ubicar() {
    const actual = menu.querySelector<HTMLElement>('[aria-current="page"]');
    if (!actual) return;
    const y = actual.offsetTop;
    Object.assign(guia.style, { width: `${actual.offsetWidth}px`, height: `${actual.offsetHeight}px`, left: `${actual.offsetLeft}px` });
    if (previo === undefined || previo === y) guia.style.transform = `translate(0px, ${y}px)`;
    else a(guia, { y }, { dur: .26, curva: 'expo.out' });
    previo = y;
  }
  $effect(() => { void pestana; void pantalla; untrack(ubicar); });
  $effect(() => {
    const medida = new ResizeObserver(() => { previo = undefined; ubicar(); });
    medida.observe(menu);
    return () => medida.disconnect();
  });
</script>

<nav aria-label="Pantallas de Ajustes" bind:this={menu} use:navegarFilas>
  <div class="guia" bind:this={guia} aria-hidden="true"></div>
  {#each pestanasAjustes as opcion (opcion.id)}
    {@const adentro = cerradas.includes(opcion.id) ? undefined : pantallasAjustes[opcion.id]}
    {@const abierta = pestana === opcion.id}
    <button type="button" data-fila class:abierta aria-expanded={adentro ? abierta : undefined} aria-current={abierta && !adentro ? 'page' : undefined}
      onclick={() => { if (!abierta) abrir(opcion.id); }}>{opcion.nombre}</button>
    {#if adentro && abierta}
      <div class="adentro" role="group" aria-label={opcion.nombre}>
        {#each adentro as p (p.id)}
          <button type="button" data-fila aria-current={pantalla === p.id ? 'page' : undefined} onclick={() => { if (pantalla !== p.id) abrir(opcion.id, p.id); }}>{p.nombre}</button>
        {/each}
      </div>
    {/if}
  {/each}
</nav>

<style>
  nav { position:sticky; top:0; align-self:start; display:grid; gap:2px; margin-inline-start:-12px; isolation:isolate; }
  nav::before { content:''; position:absolute; left:-16px; top:4px; bottom:4px; width:7px; opacity:.7; background:repeating-linear-gradient(var(--aj-hilo) 0 1px,transparent 1px 50px) 0 0/7px 100% no-repeat,repeating-linear-gradient(var(--aj-hilo) 0 1px,transparent 1px 10px) 0 0/3px 100% no-repeat; }
  .guia { position:absolute; z-index:-1; top:0; left:0; background:var(--aj-control); clip-path:polygon(0 0,100% 0,calc(100% - 13px) 100%,0 100%); }
  button { display:block; width:100%; min-height:34px; padding:6px 12px; border-radius:0; font:500 15px/1.35 var(--sans); text-align:start; color:var(--txt2); }
  button:hover { color:var(--hoy-titulo); }
  .abierta { font-weight:600; color:var(--hoy-titulo); }
  .adentro { display:grid; gap:1px; padding-bottom:8px; }
  .adentro button { min-height:31px; padding:5px 12px 5px 26px; font-size:14px; }
  [aria-current='page'] { font-weight:600; color:var(--hoy-titulo); }
  button:focus-visible { outline:2px solid var(--hoy-titulo); outline-offset:-2px; }
  :global(:root[data-ventana-inactiva]) [aria-current='page'] { color:var(--txt2); }
  @container (max-width:760px) {
    nav { position:relative; display:flex; flex-wrap:wrap; margin-inline:-12px; }
    nav::before { display:none; }
    button { width:auto; }
    .adentro { order:9; flex-basis:100%; display:flex; flex-wrap:wrap; padding:4px 0 0; }
    .adentro button { padding-inline:12px; }
  }
</style>
