<script lang="ts">
  import { onDestroy, onMount, untrack } from 'svelte';
  import Icono from '$lib/ui/Icono.svelte';
  import { internet } from '$lib/shell/estadoInternet.svelte';
  import { direccionInternet } from '$lib/shell/direccionInternet';
  import { escritorio } from '$lib/shell/escritorio.svelte';
  import { sondearVisible } from '$lib/util/sondeo.svelte';
  import { crearNavegador, type PaginaInternet } from './servicio';
  import { seguirVista, type AreaWeb } from './geometria';
  let { visible = true }: { visible?: boolean } = $props();
  const navegador = crearNavegador();
  let entrada = $state(''), error = $state(''), ocupado = $state(false);
  let editando = false, destruido = false, aplicada = 0;
  let pagina = $state<PaginaInternet>({ url: null, tabs: [] });
  let visor: HTMLDivElement;
  let area = $state<AreaWeb | null>(null);
  let ultima = '', versionVista = $state(0);
  const activa = $derived(visible && escritorio.activa === 'navegador');
  function recibir(next: PaginaInternet) {
    if (destruido) return;
    if (JSON.stringify(pagina) !== JSON.stringify(next)) pagina = next;
    if (!editando && next.url) entrada = next.url;
  }
  async function ejecutar(action: string, data: Record<string, unknown> = {}) {
    if (ocupado) return;
    ocupado = true; error = '';
    try {
      recibir(await navegador.enviar(action, data));
      if (['navigate', 'tab_new', 'tab_switch', 'tab_close'].includes(action)) versionVista++;
    }
    catch (e) { if (!destruido) error = String(e instanceof Error ? e.message : e); }
    finally { ocupado = false; }
  }
  function navegar() {
    try { void ejecutar('navigate', { url: direccionInternet(entrada) }); }
    catch (e) { error = String(e instanceof Error ? e.message : e); }
  }
  $effect(() => {
    const revision = internet.revision, consulta = internet.consulta;
    if (consulta && revision !== aplicada && !ocupado) untrack(() => { aplicada = revision; entrada = consulta; navegar(); });
  });
  $effect(() => {
    versionVista;
    const datos = activa && area ? { visible: true, ...area } : { visible: false };
    const clave = JSON.stringify(datos) + versionVista;
    if (!pagina.tabs.length || clave === ultima) return;
    ultima = clave;
    untrack(() => { void navegador.colocar(datos).catch(e => { ultima = ''; if (!destruido) error = String(e); }); });
  });
  onMount(() => {
    const detener = seguirVista(visor, siguiente => area = siguiente);
    const salir = () => { void navegador.cerrar().catch(() => {}); };
    window.addEventListener('pagehide', salir);
    return () => { detener(); window.removeEventListener('pagehide', salir); };
  });
  sondearVisible(async () => {
    if (!pagina.tabs.length || ocupado || destruido) return;
    try { recibir(await navegador.enviar('poll')); }
    catch (e) { if (!destruido) error = String(e); }
  }, 1500, () => activa, false);
  onDestroy(() => { destruido = true; void navegador.cerrar().catch(() => {}); });
</script>

<section class="internet" aria-busy={ocupado} aria-label="Navegador de Internet">
  <nav class="tabs" aria-label="Pestañas del navegador">
    {#each pagina.tabs as tab (tab.id)}
      <div class:activa={tab.active}><button aria-label="Abrir pestaña {tab.title || tab.url}" aria-current={tab.active ? 'page' : undefined} disabled={ocupado} onclick={() => ejecutar('tab_switch', { id: tab.id })}>{tab.title || tab.url}</button><button aria-label="Cerrar pestaña {tab.title || tab.url}" disabled={ocupado} onclick={() => ejecutar('tab_close', { id: tab.id })}>×</button></div>
    {/each}
    <button aria-label="Duplicar pestaña actual" title="Duplicar pestaña actual" disabled={!pagina.url || ocupado || pagina.tabs.length >= 12} onclick={() => { if (pagina.url) void ejecutar('tab_new', { url: pagina.url }); }}><Icono nombre="mas" /></button>
  </nav>
  <form onsubmit={(e) => { e.preventDefault(); navegar(); }}>
    <button type="button" aria-label="Volver en el navegador" disabled={!pagina.url || ocupado} onclick={() => ejecutar('history_back')}><Icono nombre="atras" /></button>
    <button type="button" aria-label="Avanzar en el navegador" disabled={!pagina.url || ocupado} onclick={() => ejecutar('history_forward')}><Icono nombre="sig" /></button>
    <button type="button" aria-label="Recargar página" disabled={!pagina.url || ocupado} onclick={() => ejecutar('reload')}><Icono nombre="girando" /></button>
    <input aria-label="Buscar en Internet o introducir dirección" placeholder="Busca en Internet o escribe una dirección…" bind:value={entrada} onfocus={() => editando = true} onblur={() => editando = false} />
    <button type="submit" disabled={ocupado || !entrada.trim()} aria-label="Buscar o navegar"><Icono nombre="buscar" /></button>
  </form>
  {#if error}<div class="error" role="alert">{error}</div>{/if}
  <div class="pagina" bind:this={visor}>
    {#if pagina.url}
      <button class="entrar" onclick={() => ejecutar('focus')}>Enfocar la página</button>
      {#if !activa}<p>Activa esta ventana para volver a la página.</p>{/if}
    {:else}<div class="inicio"><Icono nombre="globo" /><h1>Explora Internet</h1><p>Busca información o introduce una dirección arriba.</p></div>{/if}
  </div>
</section>

<style>
  .internet { display:flex; flex-direction:column; height:100%; min-height:0; gap:10px; }
  .tabs { display:flex; overflow:auto; gap:5px; min-height:32px; }
  .tabs > div { display:flex; min-width:0; max-width:200px; border:1px solid var(--linea); border-radius:7px; }
  .tabs .activa { background:var(--sel); border-color:var(--focus-line); }
  button { display:flex; align-items:center; justify-content:center; min-width:36px; min-height:36px; padding:6px; border-radius:6px; color:var(--txt2); }
  button:hover:not(:disabled) { background:var(--hover); }
  button:disabled { opacity:.45; cursor:default; }
  .tabs button { font-size:var(--f-sec); overflow:hidden; text-overflow:ellipsis; white-space:nowrap; }
  form { display:flex; align-items:center; gap:4px; }
  input { flex:1; min-width:0; padding:9px; border:1px solid var(--linea2); border-radius:8px; background:var(--campo); color:var(--txt); font-size:var(--f-base); }
  .error { color:var(--rojo); font-size:.75rem; overflow-wrap:anywhere; padding:8px; background:var(--rojof); border-radius:8px; }
  .entrar { margin:auto; }
  .pagina { flex:1; min-height:0; overflow:hidden; }
  .inicio { margin:auto; padding:32px; text-align:center; color:var(--txt2); max-width:440px; }
  .inicio :global(.ic) { width:32px; height:32px; color:var(--pri-t); }
  h1 { color:var(--txt); font-size:1.5rem; }
  p { font-size:.8125rem; line-height:1.6; }
</style>
