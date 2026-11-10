<script>
  import { onMount } from 'svelte';
  import Orbit from '@lucide/svelte/icons/orbit';
  import Search from '@lucide/svelte/icons/search';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import Settings2 from '@lucide/svelte/icons/settings-2';
  import Universe from './lib/components/Universe.svelte';
  let vista = $state('universo');
  let buscar = $state(false);
  let acceso = $state(false);
  onMount(() => { const mostrar = () => { if (!window.__TAURI_INTERNALS__) acceso = true; }; window.addEventListener('weir:unauthorized', mostrar); return () => window.removeEventListener('weir:unauthorized', mostrar); });
</script>
<svelte:head><title>Weir · Lienzo</title></svelte:head>
<svelte:window onkeydown={e => { if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === 'k') { e.preventDefault(); vista = 'universo'; buscar = true; } }}/>
{#if acceso && !window.__TAURI_INTERNALS__}
  {#await import('./lib/components/Login.svelte')}<p role="status">Preparando acceso…</p>{:then module}<module.default/>{/await}
{:else}
<div class="weir-shell">
  <aside class="app-rail" aria-label="Navegación principal">
    <button class="weir-brand" aria-label="Weir, volver al lienzo" onclick={() => vista='universo'}>w<span>weir</span></button>
    <nav><button aria-label="Lienzo" class:chosen={vista === 'universo'} onclick={() => vista='universo'}><Orbit size={18}/><span>Lienzo</span></button>
    <button aria-label="Buscar proyecto" onclick={() => { vista='universo'; buscar=true; }}><Search size={18}/><span>Buscar</span><kbd>⌘K</kbd></button></nav>
    <div class="rail-bottom"><button class="advanced-entry" aria-label="Abrir Avanzado" class:chosen={vista === 'lista'} onclick={() => vista='lista'}><Settings2 size={18}/><span>Avanzado</span></button><div class="rail-assurance"><ShieldCheck size={16}/><span>Fiber decide.<br/>Vos tenés el control.</span></div></div>
  </aside>
  <main class="app-main">
    {#if vista === 'universo'}<Universe bind:buscar/>{:else}
      {#await import('./lib/components/control/MissionControl.svelte')}<p role="status">Cargando Avanzado…</p>{:then module}<module.default/>{:catch error}<p role="alert">No se pudo abrir Avanzado: {error.message}</p>{/await}
    {/if}
  </main>
</div>

{/if}
