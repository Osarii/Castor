<script>
  import Orbit from '@lucide/svelte/icons/orbit';
  import List from '@lucide/svelte/icons/list';
  import Search from '@lucide/svelte/icons/search';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import Universe from './lib/components/Universe.svelte';
  let vista = $state('universo');
  let buscar = $state(false);
</script>
<svelte:head><title>Weir · Lienzo</title></svelte:head>
<svelte:window onkeydown={e => { if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); vista = 'universo'; buscar = true; } }}/>
<div class="weir-shell">
  <aside class="app-rail" aria-label="Navegación principal">
    <button class="weir-brand" aria-label="Weir, volver al universo" onclick={() => vista='universo'}>w<span>weir</span></button>
    <nav><button aria-label="Lienzo" class:chosen={vista === 'universo'} onclick={() => vista='universo'}><Orbit size={18}/><span>Lienzo</span></button>
    <button aria-label="Mission Control" class:chosen={vista === 'lista'} onclick={() => vista='lista'}><List size={18}/><span>Mission Control</span></button>
    <button aria-label="Buscar proyecto" onclick={() => { vista='universo'; buscar=true; }}><Search size={18}/><span>Buscar</span><kbd>⌘K</kbd></button></nav>
    <div class="rail-bottom"><ShieldCheck size={16}/><span>Fiber decide.<br/>Vos tenés el control.</span></div>
  </aside>
  <main class="app-main">
    {#if vista === 'universo'}<Universe bind:buscar/>{:else}
      {#await import('./lib/components/control/MissionControl.svelte')}<p role="status">Cargando Mission Control…</p>{:then module}<module.default/>{:catch error}<p role="alert">No se pudo abrir Mission Control: {error.message}</p>{/await}
    {/if}
  </main>
</div>
